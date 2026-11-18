package search

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	"math"
	"net/http"
	"net/http/httptest"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/testfixture"
	"os"
	"reflect"
	"strings"
	"sync"
	"testing"
	"time"
)

type rankerFunc func(context.Context, string, []string) ([]float64, error)

func (f rankerFunc) Rerank(ctx context.Context, q string, d []string) ([]float64, error) {
	return f(ctx, q, d)
}
func TestDefaultRankingLegacy(t *testing.T) {
	data, err := os.ReadFile("testdata/ranking-66d4e97.json")
	if err != nil {
		t.Fatal(err)
	}
	type ranking struct {
		ID     int64          `json:"id"`
		Score  float64        `json:"score"`
		Rangos map[string]int `json:"rangos"`
	}
	var expected map[string][]ranking
	if err := json.Unmarshal(data, &expected); err != nil {
		t.Fatal(err)
	}
	m := Nuevo(reader(t, testfixture.Crear(t, 30)), embedderFunc(queryVector), Opciones{})
	for text, want := range expected {
		result, err := m.Buscar(context.Background(), Consulta{Texto: text, K: 20})
		if err != nil {
			t.Fatal(err)
		}
		got := []ranking{}
		for _, c := range result.Casos {
			got = append(got, ranking{c.ID, c.Score, c.Rangos})
		}
		if !reflect.DeepEqual(got, want) {
			t.Errorf("default ranking changed for %q: got=%+v want=%+v", text, got, want)
		}
	}
}
func TestStopWords(t *testing.T) {
	if got := sinStopWords("La base de datos no conecta"); got != "base datos conecta" {
		t.Fatalf("got %q", got)
	}
	for _, q := range []string{"la de no the not", "a i y"} {
		if got := sinStopWords(q); got != q {
			t.Fatalf("must fall back to original: %q", got)
		}
	}
	if got := sinStopWords("THE database is not connecting"); got != "database connecting" {
		t.Fatal(got)
	}
}
func TestAndFirstBeatsORAndDisablesSolutions(t *testing.T) {
	path := testfixture.Crear(t, 30)
	update(t, path, "UPDATE casos SET message_normalized='beta',embedding_text='',example_sanitized=''", "UPDATE soluciones SET summary_sanitized='general'")
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("UPDATE casos SET message_normalized=? WHERE id=1", strings.Repeat("alpha ", 20)); err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("UPDATE casos SET message_normalized=? WHERE id=2", "alpha beta "+strings.Repeat("noise ", 1000)); err != nil {
		t.Fatal(err)
	}
	d.Close()
	db := reader(t, path)
	raw, err := Nuevo(db, nil, Opciones{}).Buscar(context.Background(), Consulta{Texto: "alpha beta", K: 20})
	if err != nil || len(raw.Casos) == 0 || raw.Casos[0].ID != 1 {
		t.Fatalf("fixture does not expose OR problem: %+v %v", raw.Casos, err)
	}
	improved, err := Nuevo(db, nil, Opciones{LexicoAndPrimero: true}).Buscar(context.Background(), Consulta{Texto: "alpha beta", K: 20})
	if err != nil || improved.Casos[0].ID != 2 {
		t.Fatalf("AND did not win: %+v %v", improved.Casos, err)
	}
	seen := map[int64]bool{}
	for _, c := range improved.Casos {
		if seen[c.ID] {
			t.Fatal("duplicate")
		}
		seen[c.ID] = true
	}
	update(t, path, "UPDATE soluciones SET summary_sanitized='alpha beta' WHERE rid=3")
	improved, err = Nuevo(db, nil, Opciones{LexicoAndPrimero: true}).Buscar(context.Background(), Consulta{Texto: "alpha beta", K: 20})
	if err != nil || find(improved.Casos, 3) == nil || find(improved.Casos, 3).Rangos["lexico"] > 2 {
		t.Fatalf("solutions AND pass not preferred: %+v %v", improved, err)
	}
	off := false
	disabled, err := Nuevo(db, nil, Opciones{LexicoSoluciones: &off}).Buscar(context.Background(), Consulta{Texto: "quasar"})
	if err != nil || len(disabled.Casos) != 0 {
		t.Fatal("solutions not disabled", disabled, err)
	}
	// This term exists solely in a solution, and is absent with solutions disabled.
	update(t, path, "UPDATE soluciones SET summary_sanitized='quasar' WHERE rid=3")
	enabled, err := Nuevo(db, nil, Opciones{}).Buscar(context.Background(), Consulta{Texto: "quasar"})
	if err != nil || find(enabled.Casos, 3) == nil {
		t.Fatal(enabled, err)
	}
	disabled, err = Nuevo(db, nil, Opciones{LexicoSoluciones: &off}).Buscar(context.Background(), Consulta{Texto: "quasar"})
	if err != nil || len(disabled.Casos) != 0 {
		t.Fatal(disabled, err)
	}
}
func TestConnectionRegression(t *testing.T) {
	path := testfixture.Crear(t, 2)
	update(t, path, "UPDATE casos SET message_normalized='unrelated error',embedding_text='',example_sanitized=''", "UPDATE soluciones SET summary_sanitized='unrelated fix'", "UPDATE casos SET tool='perl',message_normalized='base de base de base de' WHERE id=1", "UPDATE casos SET tool='postgresql' WHERE id=2", "UPDATE soluciones SET summary_sanitized='caso base de terminación' WHERE rid=1")
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	// A long connection document loses OR BM25 to the short, irrelevant base-de match.
	for _, statement := range []string{"UPDATE casos SET message_normalized=? WHERE id=2", "UPDATE soluciones SET summary_sanitized=? WHERE rid=2"} {
		if _, err := d.Exec(statement, "base datos conecta conexión "+strings.Repeat("noise ", 1000)); err != nil {
			t.Fatal(err)
		}
	}
	v := make([]float32, 768)
	v[0] = 1
	blob, _ := vec.SerializeFloat32(v)
	if _, err := d.Exec("UPDATE casos_vec SET embedding=? WHERE rowid=2", blob); err != nil {
		t.Fatal(err)
	}
	d.Close()
	db := reader(t, path)
	raw, err := Nuevo(db, embedderFunc(queryVector), Opciones{}).Buscar(context.Background(), Consulta{Texto: "La base de datos no conecta"})
	if err != nil || len(raw.Casos) == 0 || raw.Casos[0].ID != 1 || find(raw.Casos, 2).Rangos["semantico"] != 1 {
		t.Fatal("fixture must expose base-de noise despite semantic #1", raw, err)
	}
	r, err := Nuevo(db, embedderFunc(queryVector), Opciones{StopWords: true, LexicoAndPrimero: true}).Buscar(context.Background(), Consulta{Texto: "La base de datos no conecta"})
	if err != nil || len(r.Casos) == 0 || r.Casos[0].ID != 2 {
		t.Fatalf("Perl noise wins: %+v %v", r, err)
	}
}
func TestBGEProfileSearchAndWrongDimension(t *testing.T) {
	path := testfixture.Crear(t, 30)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	for id := 1; id <= 30; id++ {
		v := make([]float32, 1024)
		v[1] = 1
		if id == 9 {
			v[1] = 0
			v[0] = 1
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
	emb := embedderFunc(func(context.Context, string) ([]float32, error) { v := make([]float32, 1024); v[0] = 1; return v, nil })
	r, err := Nuevo(reader(t, path), emb, Opciones{Modelo: "bge-m3"}).Buscar(context.Background(), Consulta{Texto: "galaxia", K: 1})
	if err != nil || r.Casos[0].ID != 9 || r.Canales["semantico"].Motivo != "" {
		t.Fatalf("wrong vector table: %+v %v", r, err)
	}
	r, err = Nuevo(reader(t, path), embedderFunc(queryVector), Opciones{Modelo: "bge-m3"}).Buscar(context.Background(), Consulta{Texto: "conexion"})
	if err != nil || r.Canales["semantico"].Motivo != "vector de consulta inválido" {
		t.Fatal(r, err)
	}
	r, err = Nuevo(reader(t, path), emb, Opciones{Modelo: "casos; DROP TABLE casos"}).Buscar(context.Background(), Consulta{Texto: "conexion"})
	if err != nil || r.Canales["semantico"].Motivo != "perfil de embeddings desconocido" {
		t.Fatal(r, err)
	}
}
func TestRerankOrderTailAndDocuments(t *testing.T) {
	path := testfixture.Crear(t, 30)
	update(t, path, "UPDATE casos SET message_normalized='general' WHERE id=1")
	db := reader(t, path)
	query := Consulta{Texto: "general", K: 20}
	base, err := Nuevo(db, nil, Opciones{}).Buscar(context.Background(), query)
	if err != nil {
		t.Fatal(err)
	}
	ranker := rankerFunc(func(_ context.Context, q string, docs []string) ([]float64, error) {
		if q != "general" || len(docs) != 3 || !strings.Contains(docs[0], base.Casos[0].Tool+" "+base.Casos[0].ErrorCode) || !strings.Contains(docs[0], base.Casos[0].Soluciones[0].Summary) {
			t.Error("wrong documents", docs)
		}
		return []float64{-3, -2, -1}, nil
	})
	got, err := Nuevo(db, nil, Opciones{Reranker: ranker, RerankTopN: 3}).Buscar(context.Background(), query)
	if err != nil || !got.Canales["reranker"].Usado || got.Canales["reranker"].Resultados != 3 {
		t.Fatal(got, err)
	}
	for i, c := range got.Casos {
		want := base.Casos[i].ID
		rank := 0
		if i < 3 {
			want = base.Casos[2-i].ID
			rank = i + 1
		}
		if c.ID != want || c.Rangos["reranker"] != rank {
			t.Fatalf("position %d: %+v want id=%d rank=%d", i, c, want, rank)
		}
	}
	update(t, path, fmt.Sprintf("UPDATE casos SET message_normalized='%s' WHERE id=1", strings.Repeat("á", 1600)))
	got, err = Nuevo(db, nil, Opciones{Reranker: rankerFunc(func(_ context.Context, _ string, docs []string) ([]float64, error) {
		if len([]rune(docs[0])) != 700 || !strings.Contains(docs[0], "á") {
			t.Error("document not rune-truncated", len([]rune(docs[0])))
		}
		return []float64{1}, nil
	}), RerankTopN: 1}).Buscar(context.Background(), Consulta{Texto: "TS2307", K: 1})
	if err != nil || !got.Canales["reranker"].Usado {
		t.Fatal(got, err)
	}
}
func TestRerankDegradation(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 30))
	base, err := Nuevo(db, nil, Opciones{}).Buscar(context.Background(), Consulta{Texto: "general", K: 20})
	if err != nil {
		t.Fatal(err)
	}
	for _, kind := range []string{"error", "timeout", "invalid", "NaN"} {
		t.Run(kind, func(t *testing.T) {
			finished := make(chan struct{})
			ranker := rankerFunc(func(ctx context.Context, _ string, d []string) ([]float64, error) {
				defer close(finished)
				switch kind {
				case "error":
					return nil, errors.New("secret server text")
				case "timeout":
					<-ctx.Done()
					return nil, ctx.Err()
				case "NaN":
					s := make([]float64, len(d))
					s[0] = math.NaN()
					return s, nil
				default:
					return nil, nil
				}
			})
			r, err := Nuevo(db, nil, Opciones{Reranker: ranker, RerankTopN: 3, RerankTimeout: 20 * time.Millisecond}).Buscar(context.Background(), Consulta{Texto: "general", K: 20})
			<-finished
			if err != nil || r.Canales["reranker"].Usado || r.Canales["reranker"].Motivo == "" {
				t.Fatal(r, err)
			}
			if kind == "timeout" && r.Canales["reranker"].Motivo != "timeout" {
				t.Fatal(r.Canales)
			}
			for i, c := range r.Casos {
				if c.ID != base.Casos[i].ID || c.Rangos["reranker"] != 0 {
					t.Fatal("fusion fallback changed", r.Casos)
				}
			}
		})
	}
}

func TestDefaultRerankThirtyAndUncooperativeTimeout(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 40))
	called := 0
	m := Nuevo(db, nil, Opciones{Reranker: rankerFunc(func(_ context.Context, _ string, docs []string) ([]float64, error) {
		called = len(docs)
		scores := make([]float64, len(docs))
		for i := range scores {
			scores[i] = float64(i)
		}
		return scores, nil
	})})
	r, err := m.Buscar(context.Background(), Consulta{Texto: "general", K: 5})
	if err != nil || called != 30 || len(r.Casos) != 5 || r.Canales["reranker"].Resultados != 30 {
		t.Fatal(called, r, err)
	}
	done := make(chan struct{})
	m = Nuevo(db, nil, Opciones{RerankTimeout: 20 * time.Millisecond, Reranker: rankerFunc(func(context.Context, string, []string) ([]float64, error) {
		defer close(done)
		time.Sleep(250 * time.Millisecond)
		return nil, nil
	})})
	start := time.Now()
	r, err = m.Buscar(context.Background(), Consulta{Texto: "general"})
	elapsed := time.Since(start)
	<-done
	if err != nil || elapsed > 200*time.Millisecond || r.Canales["reranker"].Motivo != "timeout" {
		t.Fatal(r, elapsed, err)
	}
}

func TestRerankTooLargeRetriesOnceWithHalfRunes(t *testing.T) {
	for _, tc := range []struct {
		name                              string
		max, threshold, status, wantCalls int
		ok                                bool
		body                              string
	}{
		{"half succeeds", 0, 400, 500, 2, true, "SECRET input too large"},
		{"half still too large", 0, 200, 500, 2, false, "SECRET input too large"},
		{"custom max", 1000, 600, 500, 2, true, "SECRET input too large"},
		{"ordinary 500", 0, 200, 500, 1, false, "SECRET internal error"},
		{"400 too large", 0, 200, 400, 1, false, "SECRET input too large"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := testfixture.Crear(t, 30)
			update(t, path, "UPDATE casos SET message_normalized='"+strings.Repeat("á", 1600)+"' WHERE id=1")
			db := reader(t, path)
			query := Consulta{Texto: "TS2307", K: 5}
			base, err := Nuevo(db, nil, Opciones{}).Buscar(context.Background(), query)
			if err != nil {
				t.Fatal(err)
			}
			var mu sync.Mutex
			lengths := [][]int{}
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				var req struct {
					Query     string
					Documents []string
				}
				if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
					t.Error(err)
				}
				if req.Query != "TS2307" {
					t.Error("query was truncated")
				}
				sizes := []int{}
				large := false
				for _, doc := range req.Documents {
					size := len([]rune(doc))
					sizes = append(sizes, size)
					large = large || size > tc.threshold
				}
				mu.Lock()
				lengths = append(lengths, sizes)
				mu.Unlock()
				if large {
					http.Error(w, tc.body, tc.status)
					return
				}
				results := make([]map[string]any, len(req.Documents))
				for i := range results {
					results[i] = map[string]any{"index": i, "relevance_score": float64(i) - 100}
				}
				json.NewEncoder(w).Encode(map[string]any{"results": results})
			}))
			defer server.Close()
			client, err := rerank.New(server.URL, time.Second)
			if err != nil {
				t.Fatal(err)
			}
			r, err := Nuevo(db, nil, Opciones{Reranker: client, RerankTopN: 3, RerankMaxRunas: tc.max}).Buscar(context.Background(), query)
			if err != nil || r.Canales["reranker"].Usado != tc.ok || strings.Contains(r.Canales["reranker"].Motivo, "SECRET") {
				t.Fatal(r, err)
			}
			mu.Lock()
			defer mu.Unlock()
			if len(lengths) != tc.wantCalls {
				t.Fatal(lengths)
			}
			limit := tc.max
			if limit == 0 {
				limit = 700
			}
			if lengths[0][0] != limit {
				t.Fatal("wrong max runes", lengths)
			}
			if tc.wantCalls == 2 {
				if lengths[1][0] != limit/2 {
					t.Fatal("wrong half", lengths)
				}
				for _, size := range lengths[1] {
					if size > limit/2 {
						t.Fatal("untruncated document", lengths)
					}
				}
			}
			if !tc.ok {
				for i, c := range r.Casos {
					if c.ID != base.Casos[i].ID || c.Rangos["reranker"] != 0 {
						t.Fatal("fallback order changed")
					}
				}
			}
		})
	}
}
func TestRerankRetrySharesDeadline(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 30))
	calls := 0
	var first time.Time
	ranker := rankerFunc(func(ctx context.Context, _ string, _ []string) ([]float64, error) {
		calls++
		deadline, _ := ctx.Deadline()
		if calls == 1 {
			first = deadline
			return nil, rerank.ErrDemasiadoLargo
		}
		if !deadline.Equal(first) {
			t.Error("retry renewed timeout")
		}
		return nil, fmt.Errorf("second failure")
	})
	r, err := Nuevo(db, nil, Opciones{Reranker: ranker, RerankTimeout: 100 * time.Millisecond}).Buscar(context.Background(), Consulta{Texto: "general"})
	if err != nil || calls != 2 || r.Canales["reranker"].Usado {
		t.Fatal(r, err, calls)
	}
}

func TestSearchNormalizationAndConfidence(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 30))
	t.Setenv("CASTOR_NORMALIZAR_CONSULTA", "1")
	var gotQuery string
	ranker := rankerFunc(func(_ context.Context, query string, docs []string) ([]float64, error) {
		gotQuery = query
		return []float64{5, 2, 1}, nil
	})
	result, err := Nuevo(db, nil, Opciones{Reranker: ranker, RerankTopN: 3}).Buscar(context.Background(), Consulta{Texto: "general file:///repo/src/schema.js:12:5", K: 3})
	if err != nil || gotQuery != "general" || result.Casos[0].PuntajeReranker == nil || *result.Casos[0].PuntajeReranker != 5 || result.Orden != "reranker" || result.Confianza.Nivel != "alta" || result.Confianza.Margen == nil || *result.Confianza.Margen != 3 {
		t.Fatalf("normalization/reranker/confidence mismatch: query=%q result=%+v err=%v", gotQuery, result, err)
	}
	if got := normalizarTextoBusqueda("Error in ./src/schema.js:12:5 and /repo/a.ts"); strings.Contains(got, "schema.js") || strings.Contains(got, "/repo") || strings.Contains(got, "12:5") {
		t.Fatalf("paths and source locations remain: %q", got)
	}
	if got := normalizarTextoBusqueda("fetch https://example.com:8080/api"); !strings.Contains(got, "https://example.com:8080/api") {
		t.Fatalf("non-file URL changed: %q", got)
	}
	if got := calcularConfianza(Resultado{}); got.Nivel != "ninguna" {
		t.Fatalf("empty result confidence: %+v", got)
	}
}
