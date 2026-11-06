package api

import (
	"context"
	"database/sql"
	"fmt"
	"sync"
	"time"

	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/modelos"
)

const Version = "dev"

type BaseSalud struct {
	Esquema   int    `json:"esquema"`
	Casos     int    `json:"casos"`
	Vectores  int    `json:"vectores"`
	Cobertura string `json:"cobertura"`
	Modelo    string `json:"modelo"`
}
type OllamaSalud struct {
	URL              string  `json:"url"`
	Disponible       bool    `json:"disponible"`
	ModeloDescargado bool    `json:"modelo_descargado"`
	LatenciaMS       float64 `json:"latencia_ms"`
	VerificadoHaceS  float64 `json:"verificado_hace_s"`
}
type RerankerSalud struct {
	URL        string  `json:"url"`
	Disponible bool    `json:"disponible"`
	LatenciaMS float64 `json:"latencia_ms"`
}
type VisionSalud struct {
	URL        string `json:"url"`
	Modelo     string `json:"modelo"`
	Disponible bool   `json:"disponible"`
}
type OpcionesSalud struct {
	Version                 string
	VisionURL, VisionModelo string
	PingVision              func(context.Context) error
	Modelo                  string
	RerankerURL             string
	PingReranker            func(context.Context) error
}
type FeedbackSalud struct {
	Disponible bool `json:"disponible"`
	// Ranking dice si el ajuste de orden por votos está activo y con la base
	// accesible; si la base de votos falla, la búsqueda sigue sin el ajuste.
	Ranking bool `json:"ranking"`
}
type Salud struct {
	Feedback FeedbackSalud  `json:"feedback"`
	Vision   *VisionSalud   `json:"vision,omitempty"`
	Reranker *RerankerSalud `json:"reranker,omitempty"`
	Estado   string         `json:"estado"`
	Version  string         `json:"version"`
	Base     BaseSalud      `json:"base"`
	Ollama   OllamaSalud    `json:"ollama"`
}
type SaludFunc func(context.Context) Salud
type PingFunc func(context.Context) (disponible, modeloDescargado bool)
type healthChecker struct {
	db                      *sql.DB
	url                     string
	ping                    PingFunc
	mu                      sync.Mutex
	checkedAt               time.Time
	cached                  OllamaSalud
	perfil                  modelos.Perfil
	rerankerURL             string
	pingReranker            func(context.Context) error
	cachedReranker          *RerankerSalud
	version                 string
	visionURL, visionModelo string
	pingVision              func(context.Context) error
	cachedVision            *VisionSalud
}

func NuevaSalud(db *sql.DB, url string, ping PingFunc, opciones ...OpcionesSalud) SaludFunc {
	opt := OpcionesSalud{Modelo: "nomic-embed-text"}
	if len(opciones) > 0 {
		opt = opciones[0]
		if opt.Modelo == "" {
			opt.Modelo = "nomic-embed-text"
		}
	}
	if opt.Version == "" {
		opt.Version = Version
	}
	perfil, _ := modelos.Obtener(opt.Modelo)
	h := &healthChecker{db: db, url: url, ping: ping, perfil: perfil, rerankerURL: opt.RerankerURL, pingReranker: opt.PingReranker, version: opt.Version, visionURL: opt.VisionURL, visionModelo: opt.VisionModelo, pingVision: opt.PingVision}
	return h.check
}
func (h *healthChecker) check(ctx context.Context) Salud {
	version := h.version
	if version == "" {
		version = Version
	}
	out := Salud{Estado: "error", Version: version, Base: BaseSalud{Esquema: localdb.SchemaVersion, Cobertura: "0/0"}}
	dbCtx, cancel := context.WithTimeout(ctx, 2*time.Second)
	defer cancel()
	var base BaseSalud
	var models int
	perfil := h.perfil
	if perfil.Tabla == "" {
		perfil, _ = modelos.Obtener("nomic-embed-text")
	}
	if h.db != nil {
		err := h.db.QueryRowContext(dbCtx, `SELECT
   (SELECT version FROM esquema_version LIMIT 1),(SELECT count(*) FROM casos),
   (SELECT count(*) FROM `+perfil.Tabla+`),(SELECT count(DISTINCT modelo) FROM embeddings_meta WHERE dimension=?),
   (SELECT COALESCE(min(modelo),'') FROM embeddings_meta WHERE dimension=?)`, perfil.Dimension, perfil.Dimension).Scan(&base.Esquema, &base.Casos, &base.Vectores, &models, &base.Modelo)
		if err == nil {
			if models == 0 {
				base.Modelo = perfil.Nombre
			}
			if models > 1 {
				base.Modelo = "mixto"
			}
			base.Cobertura = fmt.Sprintf("%d/%d", base.Vectores, base.Casos)
			out.Base = base
			out.Estado = "degradado"
		}
	}
	out.Ollama, out.Reranker, out.Vision = h.services(ctx)
	if out.Estado != "error" && out.Ollama.Disponible && out.Ollama.ModeloDescargado && (out.Reranker == nil || out.Reranker.Disponible) {
		out.Estado = "ok"
	}
	return out
}
func (h *healthChecker) services(ctx context.Context) (OllamaSalud, *RerankerSalud, *VisionSalud) {
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.checkedAt.IsZero() || time.Since(h.checkedAt) >= 30*time.Second {
		state := OllamaSalud{URL: h.url}
		start := time.Now()
		if h.ping != nil {
			pingCtx, cancel := context.WithTimeout(ctx, 2*time.Second)
			state.Disponible, state.ModeloDescargado = h.ping(pingCtx)
			cancel()
		}
		state.LatenciaMS = float64(time.Since(start)) / float64(time.Millisecond)
		h.cached = state
		if h.rerankerURL != "" {
			state := RerankerSalud{URL: h.rerankerURL}
			start := time.Now()
			if h.pingReranker != nil {
				pingCtx, cancel := context.WithTimeout(ctx, 2*time.Second)
				state.Disponible = h.pingReranker(pingCtx) == nil
				cancel()
			}
			state.LatenciaMS = float64(time.Since(start)) / float64(time.Millisecond)
			h.cachedReranker = &state
		}
		if h.visionModelo != "" {
			state := VisionSalud{URL: h.visionURL, Modelo: h.visionModelo}
			if h.pingVision != nil {
				pingCtx, cancel := context.WithTimeout(ctx, 2*time.Second)
				state.Disponible = h.pingVision(pingCtx) == nil
				cancel()
			}
			h.cachedVision = &state
		}
		h.checkedAt = time.Now()
	}
	out := h.cached
	out.VerificadoHaceS = time.Since(h.checkedAt).Seconds()
	var reranker *RerankerSalud
	var vision *VisionSalud
	if h.cachedReranker != nil {
		copy := *h.cachedReranker
		reranker = &copy
	}
	if h.cachedVision != nil {
		copy := *h.cachedVision
		vision = &copy
	}
	return out, reranker, vision
}
