package api

import (
	"context"
	"encoding/json"
	"math"
	"net/http"
	"net/http/httptest"
	"testing"
	"time"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/testfixture"
)

func TestSearchHTTPHayCasoYSimilitud(t *testing.T) {
	path := testfixture.Crear(t, 10)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	for id := 1; id <= 10; id++ {
		v := make([]float32, 1024)
		if id == 1 {
			v[0] = 1.0
		} else {
			v[1] = 1.0
		}
		blob, _ := vec.SerializeFloat32(v)
		if _, err := d.Exec("INSERT INTO casos_vec_bge_m3(rowid,embedding) VALUES(?,?)", id, blob); err != nil {
			t.Fatal(err)
		}
		if _, err := d.Exec("INSERT INTO embeddings_meta VALUES(?,'bge-m3','fixture',1024,'2026-11-04T00:00:00Z')", id); err != nil {
			t.Fatal(err)
		}
	}
	d.Close()

	dbLectura, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { dbLectura.Close() })

	rerankSrv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		var req struct{ Documents []string }
		_ = json.NewDecoder(r.Body).Decode(&req)
		results := make([]map[string]any, len(req.Documents))
		for i := range results {
			results[i] = map[string]any{"index": i, "relevance_score": 5.0 - float64(i)}
		}
		_ = json.NewEncoder(w).Encode(map[string]any{"results": results})
	}))
	defer rerankSrv.Close()

	rankerClient, err := rerank.New(rerankSrv.URL, time.Second)
	if err != nil {
		t.Fatal(err)
	}

	vectorConCoseno := func(cosTarget float64) []float32 {
		v := make([]float32, 1024)
		v[0] = float32(cosTarget)
		v[2] = float32(math.Sqrt(1.0 - cosTarget*cosTarget))
		return v
	}

	for _, conReranker := range []bool{false, true} {
		for _, tc := range []struct {
			nombre   string
			coseno   float64
			wantCaso bool
		}{
			{"debajo_0.62", 0.61, false},
			{"en_0.62", 0.62001, true},
			{"encima_0.62", 0.80, true},
		} {
			emb := embedderFunc(func(context.Context, string) ([]float32, error) {
				return vectorConCoseno(tc.coseno), nil
			})
			optSearch := search.Opciones{Modelo: "bge-m3"}
			if conReranker {
				optSearch.Reranker = rankerClient
			}
			h := Nuevo(search.Nuevo(dbLectura, emb, optSearch), nil, Opciones{Logger: discardLogger()})
			w := request(h, "POST", "/search", `{"texto":"E0001","k":3}`, "application/json")
			if w.Code != http.StatusOK {
				t.Fatalf("status=%d body=%s", w.Code, w.Body.String())
			}
			var res search.Resultado
			if err := json.Unmarshal(w.Body.Bytes(), &res); err != nil {
				t.Fatal(err)
			}
			if res.HayCaso != tc.wantCaso {
				t.Fatalf("conReranker=%v %s: HayCaso=%v want=%v (top1=%v)", conReranker, tc.nombre, res.HayCaso, tc.wantCaso, *res.SimilitudTop1)
			}
			if len(res.Casos) == 0 || res.Casos[0].Similitud == nil {
				t.Fatalf("se esperaba similitud en el caso principal: %+v", res.Casos)
			}
		}
	}

	// Ollama apagado / sin embeddings -> similitud = null, hay_caso = false, motivo en confianza
	hSinEmb := Nuevo(search.Nuevo(dbLectura, nil, search.Opciones{Modelo: "bge-m3"}), nil, Opciones{Logger: discardLogger()})
	wOff := request(hSinEmb, "POST", "/search", `{"texto":"E0001","k":2}`, "application/json")
	if wOff.Code != http.StatusOK {
		t.Fatalf("status=%d body=%s", wOff.Code, wOff.Body.String())
	}
	var resOff search.Resultado
	if err := json.Unmarshal(wOff.Body.Bytes(), &resOff); err != nil {
		t.Fatal(err)
	}
	if resOff.HayCaso || resOff.SimilitudTop1 != nil || resOff.Confianza.Motivo == "" {
		t.Fatalf("respuesta inesperada sin embeddings: %+v", resOff)
	}
	for _, c := range resOff.Casos {
		if c.Similitud != nil {
			t.Fatalf("similitud debía ser nil cuando Ollama está apagado: %+v", c)
		}
	}
}
