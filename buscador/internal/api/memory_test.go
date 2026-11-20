package api

import (
	"context"
	"encoding/json"
	"net/http"
	"testing"
)

type memoriaEmbedder struct{}

func (memoriaEmbedder) EmbedQuery(context.Context, string) ([]float32, error) {
	return []float32{1, 0}, nil
}

func (memoriaEmbedder) EmbedDocuments(_ context.Context, docs []string) ([][]float32, error) {
	vectors := make([][]float32, len(docs))
	for i, doc := range docs {
		switch doc {
		case "relevante":
			vectors[i] = []float32{2, 0}
		case "semilla":
			vectors[i] = []float32{0.9, 0.435}
		case "afin":
			vectors[i] = []float32{0.65, 0.75}
		case "opuesto":
			vectors[i] = []float32{0.8, -0.6}
		default:
			vectors[i] = []float32{0, 1}
		}
	}
	return vectors, nil
}

func TestMemoriaOrdenaDocumentosSinAgregarCasos(t *testing.T) {
	h, _ := testHandler(t, memoriaEmbedder{}, Opciones{})
	resp := request(h, http.MethodPost, "/memoria/ordenar", `{"consulta":"arreglo","documentos":["otro","relevante","empate"]}`, "application/json")
	var body struct{ Orden []int }
	if resp.Code != http.StatusOK || json.Unmarshal(resp.Body.Bytes(), &body) != nil ||
		len(body.Orden) != 3 || body.Orden[0] != 1 || body.Orden[1] != 0 || body.Orden[2] != 2 {
		t.Fatalf("orden inesperado: %d %s", resp.Code, resp.Body)
	}
	resp = request(h, http.MethodPost, "/memoria/ordenar", `{"consulta":"arreglo","agrupar":true,"documentos":["semilla","opuesto","afin"]}`, "application/json")
	if resp.Code != http.StatusOK || json.Unmarshal(resp.Body.Bytes(), &body) != nil ||
		len(body.Orden) != 3 || body.Orden[0] != 0 || body.Orden[1] != 2 || body.Orden[2] != 1 {
		t.Fatalf("agrupación inesperada: %d %s", resp.Code, resp.Body)
	}
	resp = request(h, http.MethodPost, "/memoria/ordenar", `{"consulta":"arreglo","documentos":[]}`, "application/json")
	if resp.Code != http.StatusBadRequest {
		t.Fatalf("lote vacío: %d", resp.Code)
	}
}
