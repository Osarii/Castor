package api

import (
	"context"
	"database/sql"
	"fmt"
	localdb "orchestor/buscador/internal/db"
	"sync"
	"time"
)

const Version = "0.4.0"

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
type Salud struct {
	Estado  string      `json:"estado"`
	Version string      `json:"version"`
	Base    BaseSalud   `json:"base"`
	Ollama  OllamaSalud `json:"ollama"`
}
type SaludFunc func(context.Context) Salud
type PingFunc func(context.Context) (disponible, modeloDescargado bool)
type healthChecker struct {
	db        *sql.DB
	url       string
	ping      PingFunc
	mu        sync.Mutex
	checkedAt time.Time
	cached    OllamaSalud
}

func NuevaSalud(db *sql.DB, url string, ping PingFunc) SaludFunc {
	h := &healthChecker{db: db, url: url, ping: ping}
	return h.check
}
func (h *healthChecker) check(ctx context.Context) Salud {
	out := Salud{Estado: "error", Version: Version, Base: BaseSalud{Esquema: localdb.SchemaVersion, Cobertura: "0/0"}}
	dbCtx, cancel := context.WithTimeout(ctx, 2*time.Second)
	defer cancel()
	var base BaseSalud
	var models int
	if h.db != nil {
		err := h.db.QueryRowContext(dbCtx, `SELECT
   (SELECT version FROM esquema_version LIMIT 1),(SELECT count(*) FROM casos),
   (SELECT count(*) FROM casos_vec),(SELECT count(DISTINCT modelo) FROM embeddings_meta),
   (SELECT COALESCE(min(modelo),'') FROM embeddings_meta)`).Scan(&base.Esquema, &base.Casos, &base.Vectores, &models, &base.Modelo)
		if err == nil {
			if models > 1 {
				base.Modelo = "mixto"
			}
			base.Cobertura = fmt.Sprintf("%d/%d", base.Vectores, base.Casos)
			out.Base = base
			out.Estado = "degradado"
		}
	}
	out.Ollama = h.ollama(ctx)
	if out.Estado != "error" && out.Ollama.Disponible && out.Ollama.ModeloDescargado {
		out.Estado = "ok"
	}
	return out
}
func (h *healthChecker) ollama(ctx context.Context) OllamaSalud {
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
		h.checkedAt = time.Now()
	}
	out := h.cached
	out.VerificadoHaceS = time.Since(h.checkedAt).Seconds()
	return out
}
