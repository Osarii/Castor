package search

import (
	"context"
	"fmt"
	"math"
	"sort"
)

type coincidenciaMemoria struct {
	index int
	score float64
}

// OrdenarMemoria uses the server's current embedding profile. Documents are
// transient and this method does not add them to the shared error corpus.
func (m *Motor) OrdenarMemoria(ctx context.Context, query string, texts []string, agrupar bool) ([]int, error) {
	documentos, ok := m.emb.(interface {
		EmbedDocuments(context.Context, []string) ([][]float32, error)
	})
	if !ok {
		return nil, fmt.Errorf("embeddings de documentos no disponibles")
	}
	vector, err := m.emb.EmbedQuery(ctx, query)
	if err != nil {
		return nil, err
	}
	vectors, err := documentos.EmbedDocuments(ctx, texts)
	if err != nil || len(vectors) != len(texts) {
		return nil, fmt.Errorf("embeddings de memoria incompletos")
	}
	result := make([]coincidenciaMemoria, 0, len(texts))
	for i, doc := range vectors {
		score, ok := cosenoMemoria(vector, doc)
		if !ok {
			return nil, fmt.Errorf("vector de memoria inválido")
		}
		result = append(result, coincidenciaMemoria{index: i, score: score})
	}
	sort.SliceStable(result, func(i, j int) bool { return result[i].score > result[j].score })
	if agrupar {
		orden := make([]int, 0, len(result))
		for len(result) > 0 {
			// Start with the file most related to the objective, then choose
			// the closest remaining path to the last selected file.
			elegido := result[0].index
			orden = append(orden, elegido)
			result = result[1:]
			for i := range result {
				score, ok := cosenoMemoria(vectors[elegido], vectors[result[i].index])
				if !ok {
					return nil, fmt.Errorf("vector de archivo inválido")
				}
				result[i].score = score
			}
			sort.SliceStable(result, func(i, j int) bool { return result[i].score > result[j].score })
		}
		return orden, nil
	}
	orden := make([]int, len(result))
	for i, match := range result {
		orden[i] = match.index
	}
	return orden, nil
}

func cosenoMemoria(a, b []float32) (float64, bool) {
	if len(a) == 0 || len(a) != len(b) {
		return 0, false
	}
	var dot, normA, normB float64
	for i, x := range a {
		u, v := float64(x), float64(b[i])
		dot += u * v
		normA += u * u
		normB += v * v
	}
	score := dot / math.Sqrt(normA*normB)
	return score, !math.IsNaN(score) && !math.IsInf(score, 0)
}
