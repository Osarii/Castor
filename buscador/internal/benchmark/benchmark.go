package benchmark

import (
	"context"
	"database/sql"
	"fmt"
	"math"
	"os"
	"sort"
	"strings"
	"time"

	"gopkg.in/yaml.v3"

	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/modelos"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
)

type Consulta struct {
	N            int      `yaml:"n"`
	Texto        string   `yaml:"consulta"`
	Idioma       string   `yaml:"idioma"`
	Tipo         string   `yaml:"tipo"`
	Esperado     string   `yaml:"esperado"`
	Alternativos []string `yaml:"alternativos"`
	ErrorCode    string   `yaml:"error_code"`
	IDV2         int      `yaml:"id_v2"`
	Origen       string   `yaml:"origen"`
	Revisar      bool     `yaml:"revisar"`
	Nota         string   `yaml:"nota"`
}
type Aciertos struct {
	Hit1  float64 `json:"hit1"`
	Hit3  float64 `json:"hit3"`
	Hit5  float64 `json:"hit5"`
	MRR10 float64 `json:"mrr10"`
}
type Metricas struct {
	Aciertos
	P50MS float64 `json:"p50_ms"`
	P95MS float64 `json:"p95_ms"`
}
type Grupo struct {
	Aciertos
	N int `json:"n"`
}
type Top struct {
	Fingerprint string         `json:"fingerprint"`
	ErrorCode   string         `json:"error_code"`
	Tool        string         `json:"tool"`
	Rangos      map[string]int `json:"rangos"`
}
type Detalle struct {
	N        int    `json:"n"`
	Consulta string `json:"consulta"`
	Idioma   string `json:"idioma"`
	Tipo     string `json:"tipo"`
	Esperado string `json:"esperado"`
	Rango    int    `json:"rango"`
	Top      []Top  `json:"top"`
}
type ResultadoConfig struct {
	Nombre      string           `json:"nombre"`
	Descripcion string           `json:"descripcion"`
	Estado      string           `json:"estado"`
	Motivo      string           `json:"motivo"`
	Metricas    *Metricas        `json:"metricas"`
	PorIdioma   map[string]Grupo `json:"por_idioma"`
	PorTipo     map[string]Grupo `json:"por_tipo"`
	Consultas   []Detalle        `json:"consultas"`
}
type Base struct {
	Casos   int `json:"casos"`
	Esquema int `json:"esquema"`
}
type Reporte struct {
	GeneradoUTC     string            `json:"generado_utc"`
	Base            Base              `json:"base"`
	ConsultasTotal  int               `json:"consultas_total"`
	K               int               `json:"k"`
	Configuraciones []ResultadoConfig `json:"configuraciones"`
}
type Opciones struct {
	Ollama, Reranker string
	KeepAlive        string
	K, Repeticiones  int
	Configs          []Config
	IncluirRevisar   bool
	SoloLexico       bool
}

func LeerConsultas(path string) ([]Consulta, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	var data struct {
		Consultas []Consulta `yaml:"consultas"`
	}
	decoder := yaml.NewDecoder(file)
	decoder.KnownFields(true)
	if err := decoder.Decode(&data); err != nil {
		return nil, fmt.Errorf("consultas YAML inválidas: %w", err)
	}
	if len(data.Consultas) == 0 {
		return nil, fmt.Errorf("no hay consultas")
	}
	seen := map[int]bool{}
	for _, q := range data.Consultas {
		if q.N < 1 || seen[q.N] || q.Texto == "" || q.Esperado == "" || (q.Idioma != "es" && q.Idioma != "en") || strings.TrimSpace(q.Tipo) == "" {
			return nil, fmt.Errorf("consulta etiquetada inválida: %d", q.N)
		}
		seen[q.N] = true
	}
	return data.Consultas, nil
}
func Run(ctx context.Context, db *sql.DB, queries []Consulta, opt Opciones) (Reporte, error) {
	selected := make([]Consulta, 0, len(queries))
	for _, q := range queries {
		if !q.Revisar || opt.IncluirRevisar {
			selected = append(selected, q)
		}
	}
	queries = selected
	out := Reporte{GeneradoUTC: time.Now().UTC().Format(time.RFC3339Nano), Base: Base{Esquema: localdb.SchemaVersion}, ConsultasTotal: len(queries), K: opt.K, Configuraciones: []ResultadoConfig{}}
	if opt.K < 1 || opt.K > 20 || opt.Repeticiones < 1 || len(queries) == 0 || len(opt.Configs) == 0 {
		return out, fmt.Errorf("k debe estar entre 1 y 20; repeticiones, consultas y configuraciones deben ser positivas")
	}
	if err := db.QueryRowContext(ctx, "SELECT count(*) FROM casos").Scan(&out.Base.Casos); err != nil {
		return out, err
	}
	for _, config := range opt.Configs {
		if ctx.Err() != nil {
			return out, ctx.Err()
		}
		result := ResultadoConfig{Nombre: config.Nombre, Descripcion: config.Descripcion, Estado: "omitida", PorIdioma: map[string]Grupo{}, PorTipo: map[string]Grupo{}, Consultas: []Detalle{}}
		keepAlive := opt.KeepAlive
		if keepAlive == "" {
			keepAlive = ollama.DefaultKeepAlive
		}
		var client search.Embedder
		if !opt.SoloLexico {
			ollamaClient, err := ollama.New(opt.Ollama, config.Opciones.Modelo, 3*time.Second, keepAlive)
			if err != nil {
				return out, err
			}
			ping, cancel := context.WithTimeout(ctx, 2*time.Second)
			err = ollamaClient.Ping(ping)
			cancel()
			if err != nil {
				result.Motivo = "Ollama no disponible o modelo no descargado: " + err.Error()
				out.Configuraciones = append(out.Configuraciones, result)
				continue
			}
			client = ollamaClient
			perfil, ok := modelos.Obtener(config.Opciones.Modelo)
			if !ok {
				return out, fmt.Errorf("perfil desconocido")
			}
			var vectors int
			if err := db.QueryRowContext(ctx, "SELECT count(*) FROM "+perfil.Tabla).Scan(&vectors); err != nil {
				return out, err
			}
			if vectors == 0 {
				result.Motivo = "sin vectores para " + perfil.Nombre
				out.Configuraciones = append(out.Configuraciones, result)
				continue
			}
		}
		options := config.Opciones
		if config.Rerank && !opt.SoloLexico {
			ranker, err := rerank.New(opt.Reranker, rerank.DefaultTimeout)
			if err != nil {
				return out, err
			}
			ping, cancel := context.WithTimeout(ctx, 2*time.Second)
			err = ranker.Ping(ping)
			cancel()
			if err != nil {
				result.Motivo = "reranker no disponible: " + err.Error()
				out.Configuraciones = append(out.Configuraciones, result)
				continue
			}
			options.Reranker = ranker
		}
		motor := search.Nuevo(db, client, options)
		latencies := []float64{}
		details := []Detalle{}
		for _, q := range queries {
			for repeat := 0; repeat < opt.Repeticiones; repeat++ {
				start := time.Now()
				found, err := motor.Buscar(ctx, search.Consulta{Texto: q.Texto, K: max(10, opt.K)})
				elapsed := float64(time.Since(start)) / float64(time.Millisecond)
				if err != nil {
					return out, err
				}
				state := found.Canales["semantico"]
				if !opt.SoloLexico && !state.Usado {
					result.Motivo = "semántica no disponible: " + state.Motivo
					break
				}
				if config.Rerank && !opt.SoloLexico && !found.Canales["reranker"].Usado {
					result.Motivo = "reranker no disponible: " + found.Canales["reranker"].Motivo
					break
				}
				latencies = append(latencies, elapsed)
				if repeat == 0 {
					details = append(details, detalle(q, found.Casos))
				}
			}
			if result.Motivo != "" {
				break
			}
		}
		if result.Motivo == "" {
			result.Estado = "ok"
			result.Consultas = details
			ranks := []int{}
			langs, types := map[string][]int{}, map[string][]int{}
			for _, d := range details {
				ranks = append(ranks, d.Rango)
				langs[d.Idioma] = append(langs[d.Idioma], d.Rango)
				types[d.Tipo] = append(types[d.Tipo], d.Rango)
			}
			result.Metricas = &Metricas{Aciertos: medir(ranks), P50MS: percentil(latencies, .50), P95MS: percentil(latencies, .95)}
			for name, values := range langs {
				result.PorIdioma[name] = Grupo{medir(values), len(values)}
			}
			for name, values := range types {
				result.PorTipo[name] = Grupo{medir(values), len(values)}
			}
		}
		out.Configuraciones = append(out.Configuraciones, result)
	}
	return out, nil
}
func detalle(q Consulta, cases []search.Caso) Detalle {
	d := Detalle{N: q.N, Consulta: q.Texto, Idioma: q.Idioma, Tipo: q.Tipo, Esperado: q.Esperado, Top: []Top{}}
	accepted := map[string]bool{q.Esperado: true}
	for _, fp := range q.Alternativos {
		accepted[fp] = true
	}
	for i, c := range cases {
		if i < 10 && d.Rango == 0 && accepted[c.Fingerprint] {
			d.Rango = i + 1
		}
		if i < 5 {
			d.Top = append(d.Top, Top{c.Fingerprint, c.ErrorCode, c.Tool, c.Rangos})
		}
	}
	return d
}
func medir(ranks []int) Aciertos {
	out := Aciertos{}
	for _, rank := range ranks {
		if rank > 0 && rank <= 10 {
			out.MRR10 += 1 / float64(rank)
			if rank <= 5 {
				out.Hit5++
			}
			if rank <= 3 {
				out.Hit3++
			}
			if rank == 1 {
				out.Hit1++
			}
		}
	}
	n := float64(len(ranks))
	if n > 0 {
		out.Hit1 /= n
		out.Hit3 /= n
		out.Hit5 /= n
		out.MRR10 /= n
	}
	return out
}
func percentil(values []float64, p float64) float64 {
	if len(values) == 0 {
		return 0
	}
	sorted := append([]float64(nil), values...)
	sort.Float64s(sorted)
	return sorted[int(math.Ceil(p*float64(len(sorted))))-1]
}
