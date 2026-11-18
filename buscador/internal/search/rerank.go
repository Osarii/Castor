package search

import (
	"context"
	"errors"
	"math"
	"sort"
	"strings"
	"time"

	"orchestor/buscador/internal/rerank"
)

func (m *Motor) rerank(ctx context.Context, text string, result *Resultado) {
	start := time.Now()
	state := EstadoCanal{}
	defer func() { state.Duracion = time.Since(start); result.Canales["reranker"] = state }()
	result.puntajesReranker = nil
	for i := range result.Casos {
		result.Casos[i].Rangos["reranker"] = 0
	}
	n := min(len(result.Casos), m.opt.RerankTopN)
	if n == 0 {
		state.Motivo = "sin candidatos"
		return
	}
	docs := make([]string, n)
	for i, c := range result.Casos[:n] {
		summary := ""
		if len(c.Soluciones) > 0 {
			summary = c.Soluciones[0].Summary
		}
		runes := []rune(strings.Join([]string{c.Tool, c.ErrorCode, c.Mensaje, summary}, " "))
		if len(runes) > m.opt.RerankMaxRunas {
			runes = runes[:m.opt.RerankMaxRunas]
		}
		docs[i] = string(runes)
	}
	timed, cancel := context.WithTimeout(ctx, m.opt.RerankTimeout)
	defer cancel()
	type response struct {
		scores []float64
		err    error
	}
	done := make(chan response, 1)
	go func() {
		scores, err := m.opt.Reranker.Rerank(timed, text, docs)
		if errors.Is(err, rerank.ErrDemasiadoLargo) && timed.Err() == nil {
			short := make([]string, len(docs))
			limit := max(1, m.opt.RerankMaxRunas/2)
			for i, doc := range docs {
				runes := []rune(doc)
				short[i] = string(runes[:min(limit, len(runes))])
			}
			scores, err = m.opt.Reranker.Rerank(timed, text, short)
		}
		done <- response{scores, err}
	}()
	var scores []float64
	select {
	case <-timed.Done():
		state.Motivo = "timeout"
		return
	case out := <-done:
		if out.err != nil {
			state.Motivo = "error del reranker"
			if errors.Is(out.err, context.DeadlineExceeded) || timed.Err() != nil {
				state.Motivo = "timeout"
			}
			return
		}
		scores = out.scores
	}
	if timed.Err() != nil {
		state.Motivo = "timeout"
		return
	}
	if len(scores) != n {
		state.Motivo = "respuesta del reranker inválida"
		return
	}
	for _, s := range scores {
		if math.IsNaN(s) || math.IsInf(s, 0) {
			state.Motivo = "respuesta del reranker inválida"
			return
		}
	}
	type scored struct {
		doc   Caso
		score float64
	}
	ranked := make([]scored, n)
	for i := range ranked {
		ranked[i] = scored{result.Casos[i], scores[i]}
	}
	sort.SliceStable(ranked, func(i, j int) bool { return ranked[i].score > ranked[j].score })
	result.puntajesReranker = make([]float64, n)
	for i := range ranked {
		result.Casos[i] = ranked[i].doc
		result.Casos[i].Rangos["reranker"] = i + 1
		result.puntajesReranker[i] = ranked[i].score
		score := ranked[i].score
		result.Casos[i].PuntajeReranker = &score
	}
	if m.opt.UmbralReranker != nil && ranked[0].score < *m.opt.UmbralReranker {
		result.SinCoincidencia = true
	}
	state.Usado = true
	state.Resultados = n
}
