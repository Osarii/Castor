package search

import (
	"context"
	"database/sql"
	"errors"
	"math"
	"os"
	"sort"
	"strings"
	"time"
	"unicode/utf8"
)

var ErrConsultaInvalida = errors.New("consulta inválida: debe tener entre 1 y 2000 caracteres")
var ErrBaseDatos = errors.New("los tres canales fallaron por errores de base de datos")

type Consulta struct {
	Texto string
	K     int
}
type Resultado struct {
	Casos []Caso `json:"casos"`
	// Verdadero cuando el mejor puntaje del reranker queda bajo el umbral: la interfaz debe decir «no encontramos».
	SinCoincidencia bool                   `json:"sin_coincidencia"`
	Canales         map[string]EstadoCanal `json:"canales"`
	Duracion        time.Duration          `json:"duracion"`
	Orden           string                 `json:"orden"`
	Confianza       Confianza              `json:"confianza"`
	SimilitudTop1   *float64               `json:"similitud_top1"`
	// HayCaso: la similitud coseno del mejor caso semántico alcanza CASTOR_SIMILITUD_MIN (criterio de f2).
	// SinCoincidencia (umbral del reranker) se conserva aparte: son dos señales distintas.
	HayCaso bool `json:"hay_caso"`

	// puntajesReranker guarda los puntajes que el reranker asignó a los
	// primeros casos (en el orden final de rerank), para que el ajuste por
	// votos pueda aplicarse sobre ellos. No se serializa.
	puntajesReranker []float64
}
type Caso struct {
	ID              int64          `json:"id"`
	Fingerprint     string         `json:"fingerprint"`
	Tool            string         `json:"tool"`
	ErrorClass      string         `json:"error_class"`
	ErrorCode       string         `json:"error_code"`
	Mensaje         string         `json:"mensaje"`
	Ejemplo         string         `json:"ejemplo"`
	Score           float64        `json:"score"`
	Similitud       *float64       `json:"similitud"`
	PuntajeReranker *float64       `json:"puntaje_reranker"`
	Rangos          map[string]int `json:"rangos"`
	Soluciones      []Solucion     `json:"soluciones"`
	Fuentes         []Fuente       `json:"fuentes"`
}
type Solucion struct {
	RID               int64  `json:"rid"`
	ID                string `json:"id"`
	Fingerprint       string `json:"fingerprint"`
	Summary           string `json:"summary"`
	Modules           string `json:"modules"`
	RunID             string `json:"run_id"`
	Confirmations     int    `json:"confirmations"`
	Failures          int    `json:"failures"`
	Origin            string `json:"origin"`
	LocallyReviewed   bool   `json:"locally_reviewed"`
	VerifiedByRuntime bool   `json:"verified_by_runtime"`
	CreatedAt         string `json:"created_at"`
	UpdatedAt         string `json:"updated_at"`
}
type Fuente struct {
	ID          string `json:"id"`
	Fingerprint string `json:"fingerprint"`
	URL         string `json:"url"`
	Title       string `json:"title"`
	Excerpt     string `json:"excerpt"`
	SourceType  string `json:"source_type"`
	RetrievedAt string `json:"retrieved_at"`
	Verified    bool   `json:"verified"`
}
type EstadoCanal struct {
	Usado      bool          `json:"usado"`
	Resultados int           `json:"resultados"`
	Motivo     string        `json:"motivo"`
	Duracion   time.Duration `json:"duracion"`
}
type Embedder interface {
	EmbedQuery(context.Context, string) ([]float32, error)
}
type Reranker interface {
	Rerank(context.Context, string, []string) ([]float64, error)
}
type Opciones struct {
	StopWords          bool
	LexicoAndPrimero   bool
	LexicoNormalizar   bool
	LexicoPrefijos     bool
	LexicoPesos        bool
	LexicoSinonimos    bool
	LexicoExpansionAnd bool
	// nil conserva la búsqueda en soluciones; false permite medir sin ella.
	LexicoSoluciones *bool
	Reranker         Reranker
	RerankTopN       int
	RerankMaxRunas   int
	RerankTimeout    time.Duration
	// nil desactiva el umbral. Calibrado en 2026-11-11 con 30 consultas con respuesta y 24 sin ella.
	UmbralReranker     *float64
	Pesos              map[string]float64
	RRFK               float64
	Timeout            time.Duration
	CandidatosPorCanal int
	Modelo             string
	// Ajuste por votos (B11). Votos es el proveedor (nil: sin ajuste);
	// VotosActivar lo prende (debe salir apagado por defecto) y VotosAlfa
	// acota cuánto pueden mover los votos un puntaje RRF.
	Votos        VotosRanking
	VotosActivar bool
	VotosAlfa    float64
}
type salidaCanal struct {
	casos         []Caso
	estado        EstadoCanal
	dbError       bool
	similitudTop1 *float64
}
type canal func(context.Context, *sql.Conn, string) (salidaCanal, error)
type Motor struct {
	db      *sql.DB
	emb     Embedder
	opt     Opciones
	pesos   [3]float64
	canales [3]canal
}

var nombres = [3]string{"exacto", "lexico", "semantico"}

func Nuevo(db *sql.DB, emb Embedder, opt Opciones) *Motor {
	if opt.RRFK <= 0 || math.IsNaN(opt.RRFK) || math.IsInf(opt.RRFK, 0) {
		opt.RRFK = 60
	}
	if opt.Timeout <= 0 {
		opt.Timeout = 5 * time.Second
	}
	if opt.CandidatosPorCanal <= 0 {
		opt.CandidatosPorCanal = 50
	}
	if opt.Modelo == "" {
		opt.Modelo = "nomic-embed-text"
		if model, ok := emb.(interface{ Model() string }); ok {
			opt.Modelo = model.Model()
		}
	}
	if opt.RerankMaxRunas <= 0 {
		opt.RerankMaxRunas = 700
	}
	if opt.RerankTopN <= 0 {
		opt.RerankTopN = 30
	}
	if opt.RerankTimeout <= 0 {
		opt.RerankTimeout = 3 * time.Second
	}
	if opt.LexicoSoluciones != nil {
		value := *opt.LexicoSoluciones
		opt.LexicoSoluciones = &value
	}
	if math.IsNaN(opt.VotosAlfa) || math.IsInf(opt.VotosAlfa, 0) || opt.VotosAlfa < 0 || opt.VotosAlfa > AlfaMaximo {
		opt.VotosAlfa = AlfaPorDefecto
	}
	if !opt.VotosActivar {
		opt.Votos = nil
	}
	m := &Motor{db: db, emb: emb, opt: opt, pesos: [3]float64{10, 2, 1}}
	for i, name := range nombres {
		if weight, ok := opt.Pesos[name]; ok && weight >= 0 && !math.IsNaN(weight) && !math.IsInf(weight, 0) {
			m.pesos[i] = weight
		}
	}
	m.opt.Pesos = nil
	m.canales = [3]canal{m.exacto, m.lexico, m.semantico}
	return m
}

func (m *Motor) Buscar(parent context.Context, c Consulta) (result Resultado, err error) {
	start := time.Now()
	defer func() { result.Duracion = time.Since(start) }()
	result.Casos = []Caso{}
	result.Canales = make(map[string]EstadoCanal, 3)
	if strings.TrimSpace(c.Texto) == "" || utf8.RuneCountInString(c.Texto) > 2000 {
		return result, ErrConsultaInvalida
	}
	if os.Getenv("CASTOR_NORMALIZAR_CONSULTA") == "1" || strings.EqualFold(os.Getenv("CASTOR_NORMALIZAR_CONSULTA"), "true") {
		// Si la normalización dejara la consulta vacía (p. ej. solo una ruta
		// o una URL file://), se conserva el texto original.
		if normalizado := normalizarTextoBusqueda(c.Texto); normalizado != "" {
			c.Texto = normalizado
		}
	}
	if c.K == 0 {
		c.K = 5
	}
	if c.K < 1 {
		c.K = 1
	}
	if c.K > 20 {
		c.K = 20
	}
	ctx, cancel := context.WithTimeout(parent, m.opt.Timeout)
	defer cancel()
	type mensaje struct {
		indice int
		salida salidaCanal
	}
	done := make(chan mensaje, 3)
	for i, run := range m.canales {
		go func(i int, run canal) {
			begin := time.Now()
			out := salidaCanal{}
			conn, dbErr := m.db.Conn(ctx)
			if dbErr == nil {
				out, dbErr = run(ctx, conn, c.Texto)
				conn.Close()
			}
			if ctx.Err() != nil {
				out = salidaCanal{estado: EstadoCanal{Motivo: "timeout"}}
			} else if dbErr != nil {
				out = salidaCanal{estado: EstadoCanal{Motivo: "error de base de datos"}, dbError: true}
			}
			out.estado.Duracion = time.Since(begin)
			out.estado.Resultados = len(out.casos)
			done <- mensaje{i, out}
		}(i, run)
	}
	var outputs [3]salidaCanal
	var finished [3]bool
	receive := func(msg mensaje) { outputs[msg.indice] = msg.salida; finished[msg.indice] = true }
	for count := 0; count < 3; count++ {
		select {
		case msg := <-done:
			receive(msg)
		case <-ctx.Done():
			// Keep channels already completed even if the deadline wins the select.
			for draining := true; draining; {
				select {
				case msg := <-done:
					receive(msg)
				default:
					draining = false
				}
			}
			for i := range outputs {
				if !finished[i] {
					outputs[i].estado = EstadoCanal{Motivo: "timeout", Duracion: time.Since(start)}
				}
			}
			count = 3
		}
	}
	failures := 0
	for i, out := range outputs {
		result.Canales[nombres[i]] = out.estado
		if nombres[i] == "semantico" {
			result.SimilitudTop1 = out.similitudTop1
		}
		if out.dbError {
			failures++
		}
	}
	if failures == 3 {
		return result, ErrBaseDatos
	}
	pool := c.K
	if m.opt.Reranker != nil && pool < m.opt.RerankTopN {
		pool = m.opt.RerankTopN
	}
	result.Casos = m.fusionar(outputs, pool)
	if len(result.Casos) > 0 {
		if loadErr := m.relaciones(ctx, result.Casos); loadErr != nil {
			motivo := "datos relacionados incompletos: error de base de datos"
			if ctx.Err() != nil {
				motivo = "datos relacionados incompletos: timeout"
			}
			for name, state := range result.Canales {
				if state.Usado {
					if state.Motivo != "" {
						state.Motivo += "; "
					}
					state.Motivo += motivo
					result.Canales[name] = state
				}
			}
		}
	}
	if m.opt.Reranker != nil {
		m.rerank(ctx, c.Texto, &result)
	}
	// El ajuste por votos va después del reranker y se aplica UNA sola vez
	// por búsqueda: si el reranker corrió, ajusta el puntaje del reranker
	// (si se ajustara solo el RRF previo, el reranker reimpondría su propio
	// orden y los votos no cambiarían nada); si no corrió (apagado, falla o
	// timeout), ajusta el puntaje RRF. Si la base de votos no está
	// disponible, queda el orden del canal ganador intacto.
	ordenPorVotos := false
	if m.opt.VotosActivar && m.opt.Votos != nil {
		antes := make([]int64, len(result.Casos))
		for i := range result.Casos {
			antes[i] = result.Casos[i].ID
		}
		m.ajustarPorVotos(ctx, &result)
		for i := range result.Casos {
			if result.Casos[i].ID != antes[i] {
				ordenPorVotos = true
				break
			}
		}
	}
	if len(result.Casos) > c.K {
		result.Casos = result.Casos[:c.K]
	}
	result.Orden = "rrf"
	if result.Canales["reranker"].Usado {
		result.Orden = "reranker"
	}
	if ordenPorVotos {
		result.Orden = "votos"
	}
	result.Confianza = calcularConfianza(result)
	result.HayCaso = calcularHayCaso(result.SimilitudTop1)
	return result, nil
}

func (m *Motor) fusionar(outputs [3]salidaCanal, k int) []Caso {
	docs := make(map[int64]*Caso)
	for i, output := range outputs {
		if !output.estado.Usado {
			continue
		}
		for position, candidate := range output.casos {
			doc := docs[candidate.ID]
			if doc == nil {
				copy := candidate
				copy.Score = 0
				copy.Rangos = map[string]int{"exacto": 0, "lexico": 0, "semantico": 0}
				copy.Soluciones, copy.Fuentes = []Solucion{}, []Fuente{}
				doc = &copy
				docs[candidate.ID] = doc
			}
			if candidate.Similitud != nil {
				sim := *candidate.Similitud
				doc.Similitud = &sim
			}
			if doc.Rangos[nombres[i]] != 0 {
				continue
			}
			rank := position + 1
			doc.Rangos[nombres[i]] = rank
			doc.Score += m.pesos[i] / (m.opt.RRFK + float64(rank))
		}
	}
	cases := make([]Caso, 0, len(docs))
	for _, doc := range docs {
		cases = append(cases, *doc)
	}
	sort.Slice(cases, func(i, j int) bool {
		if cases[i].Score != cases[j].Score {
			return cases[i].Score > cases[j].Score
		}
		return cases[i].ID < cases[j].ID
	})
	if len(cases) > k {
		cases = cases[:k]
	}
	return cases
}
