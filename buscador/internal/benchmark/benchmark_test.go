package benchmark

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	"github.com/santhosh-tekuri/jsonschema/v6"
	"math"
	"net/http"
	"net/http/httptest"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/testfixture"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"
)

func TestKnownMetricsAndAlternatives(t *testing.T) {
	m := medir([]int{1, 2, 4, 10, 0})
	if m.Hit1 != .2 || m.Hit3 != .4 || m.Hit5 != .6 || math.Abs(m.MRR10-.37) > 1e-12 {
		t.Fatal(m)
	}
	if percentil([]float64{5, 1, 4, 2, 3}, .5) != 3 || percentil([]float64{5, 1, 4, 2, 3}, .95) != 5 {
		t.Fatal("bad nearest-rank percentiles")
	}
	cases := make([]search.Caso, 12)
	for i := range cases {
		cases[i] = search.Caso{Fingerprint: fmt.Sprint(i), Rangos: map[string]int{"exacto": 0, "lexico": i + 1, "semantico": 0}}
	}
	q := Consulta{Esperado: "7", Alternativos: []string{"1"}}
	d := detalle(q, cases)
	if d.Rango != 2 || len(d.Top) != 5 {
		t.Fatal(d)
	}
	q.Esperado = "11"
	q.Alternativos = nil
	if d := detalle(q, cases); d.Rango != 0 {
		t.Fatal(d)
	}
}

func TestSoloLexicoRunsWithoutEmbeddingService(t *testing.T) {
	path, queries := fixture(t)
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	configs, err := Configuraciones("stop_and")
	if err != nil {
		t.Fatal(err)
	}
	report, err := Run(context.Background(), db, queries, Opciones{K: 5, Repeticiones: 1, Configs: configs, SoloLexico: true})
	if err != nil || report.Configuraciones[0].Estado != "ok" || report.Configuraciones[0].Metricas == nil {
		t.Fatalf("offline lexical benchmark failed: %+v %v", report.Configuraciones, err)
	}
}
func TestConfigurations(t *testing.T) {
	configs, err := Configuraciones("todas")
	if err != nil || len(configs) != 10 {
		t.Fatal(configs, err)
	}
	if configs[0].Nombre != "base" || configs[0].Opciones.StopWords || configs[0].Opciones.LexicoAndPrimero || configs[0].Opciones.LexicoSoluciones != nil {
		t.Fatal("base options changed")
	}
	if configs[3].Opciones.LexicoSoluciones == nil || *configs[3].Opciones.LexicoSoluciones || configs[4].Opciones.Pesos["semantico"] != 1 || configs[5].Opciones.Pesos["semantico"] != 2 || configs[7].Opciones.Modelo != "bge-m3" || !configs[9].Rerank {
		t.Fatal("wrong presets")
	}
	lexical, err := Configuraciones("lex_norm,lex_pesos,lex_prefijos,lex_sinonimos,lex_v2")
	if err != nil || len(lexical) != 5 || !lexical[4].Opciones.LexicoNormalizar || !lexical[4].Opciones.LexicoPesos || !lexical[4].Opciones.LexicoPrefijos || !lexical[4].Opciones.LexicoSinonimos {
		t.Fatal("wrong lexical experiment presets", lexical, err)
	}
	for _, s := range []string{"", "unknown", "base,base"} {
		if _, err := Configuraciones(s); err == nil {
			t.Fatal(s)
		}
	}
}

func TestPastedQueriesAreDeterministicAndMutated(t *testing.T) {
	path := testfixture.Crear(t, 70)
	db, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	for i := 1; i <= 70; i++ {
		if _, err := db.Exec("UPDATE casos SET example_sanitized=?, embedding_text=? WHERE id=?", fmt.Sprintf("panic at /app/src/file%d.go:12:4 'user_%d' 0xabc123", i, i), fmt.Sprintf("panic at /app/src/file%d.go:12:4 'user_%d' 0xabc123", i, i), i); err != nil {
			t.Fatal(err)
		}
	}
	db.Close()
	db, err = localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	a, err := ConsultasPegadas(db, 42, 60)
	if err != nil {
		t.Fatal(err)
	}
	b, err := ConsultasPegadas(db, 42, 60)
	if err != nil || len(a) != 60 || fmt.Sprint(a) != fmt.Sprint(b) {
		t.Fatalf("generator is not reproducible: %d %v", len(a), err)
	}
	for _, q := range a {
		if q.Texto == "" || strings.Contains(q.Texto, "'user_") || strings.Contains(q.Texto, ":12:4") || strings.Contains(q.Texto, "0xabc123") || !strings.Contains(q.Texto, "b10_user_") {
			t.Fatalf("example was not changed: %q", q.Texto)
		}
	}
	var buf bytes.Buffer
	if err := EscribirConsultas(&buf, a); err != nil {
		t.Fatal(err)
	}
	file := filepath.Join(t.TempDir(), "pegadas.yaml")
	if err := os.WriteFile(file, buf.Bytes(), 0600); err != nil {
		t.Fatal(err)
	}
	got, err := LeerConsultas(file)
	if err != nil || len(got) != 60 {
		t.Fatalf("generated YAML doesn't load: %d %v", len(got), err)
	}
}
func fakeOllama(t *testing.T) (*httptest.Server, *atomic.Int32, *[]string, *sync.Mutex) {
	t.Helper()
	count := new(atomic.Int32)
	models := new([]string)
	mu := new(sync.Mutex)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/api/tags" {
			fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text"},{"name":"bge-m3"}]}`)
			return
		}
		if r.URL.Path != "/api/embed" || r.Method != "POST" {
			t.Error(r.URL.Path)
			http.Error(w, "unknown", 501)
			return
		}
		var input struct {
			Model string
			Input []string
		}
		if err := json.NewDecoder(r.Body).Decode(&input); err != nil {
			t.Error(err)
			return
		}
		count.Add(1)
		mu.Lock()
		*models = append(*models, input.Model)
		mu.Unlock()
		dim := 768
		if input.Model == "bge-m3" {
			dim = 1024
		}
		embeddings := make([][]float32, len(input.Input))
		for i := range embeddings {
			embeddings[i] = make([]float32, dim)
			embeddings[i][0] = 1
		}
		json.NewEncoder(w).Encode(map[string]any{"embeddings": embeddings})
	}))
	t.Cleanup(server.Close)
	return server, count, models, mu
}
func fakeReranker(t *testing.T, failAt ...int) *httptest.Server {
	var pings atomic.Int32
	t.Helper()
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != "POST" || r.URL.Path != "/v1/rerank" {
			t.Error("bad rerank request")
		}
		var req struct {
			Query     string
			Documents []string
		}
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
		}
		if req.Query == "availability" && len(failAt) > 0 && int(pings.Add(1)) >= failAt[0] {
			http.Error(w, "unavailable", 503)
			return
		}
		results := make([]map[string]any, len(req.Documents))
		for i := range results {
			results[i] = map[string]any{"index": i, "relevance_score": float64(i) - 100}
		}
		json.NewEncoder(w).Encode(map[string]any{"results": results})
	}))
	t.Cleanup(server.Close)
	return server
}
func fixture(t *testing.T) (string, []Consulta) {
	t.Helper()
	path := testfixture.Crear(t, 30)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	for id := 1; id <= 30; id++ {
		v := make([]float32, 1024)
		v[1] = 1
		if id == 5 {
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
	queries := []Consulta{{N: 1, Texto: "TS2307", Idioma: "en", Tipo: "codigo", Esperado: fmt.Sprintf("%064x", 1)}, {N: 2, Texto: "conexion", Idioma: "es", Tipo: "sintoma", Esperado: fmt.Sprintf("%064x", 3)}, {N: 3, Texto: "galaxia", Idioma: "es", Tipo: "sintoma", Esperado: fmt.Sprintf("%064x", 5)}, {N: 4, Texto: "quasar", Idioma: "en", Tipo: "sintoma", Esperado: "not-found", Alternativos: []string{fmt.Sprintf("%064x", 4)}}, {N: 5, Texto: "general", Idioma: "es", Tipo: "sintoma", Esperado: "absent"}}
	return path, queries
}

func validateShape(t *testing.T, data []byte) {
	t.Helper()
	raw, err := os.ReadFile("../../benchmark/resultados.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	var schema, instance any
	if err := json.Unmarshal(raw, &schema); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(data, &instance); err != nil {
		t.Fatal(err)
	}
	compiler := jsonschema.NewCompiler()
	if err := compiler.AddResource("https://castor.invalid/resultados", schema); err != nil {
		t.Fatal(err)
	}
	compiled, err := compiler.Compile("https://castor.invalid/resultados")
	if err != nil {
		t.Fatal(err)
	}
	if err := compiled.Validate(instance); err != nil {
		t.Fatalf("invalid report shape: %v", err)
	}
	var root map[string]any
	json.Unmarshal(data, &root)
	if _, err := time.Parse(time.RFC3339Nano, root["generado_utc"].(string)); err != nil {
		t.Fatal(err)
	}
	root["unknown"] = true
	if compiled.Validate(root) == nil {
		t.Fatal("contract accepts extra keys")
	}
	delete(root, "unknown")
	configs := root["configuraciones"].([]any)
	for _, item := range configs {
		c := item.(map[string]any)
		if c["estado"] == "omitida" {
			c["metricas"] = map[string]any{"hit1": 0.5}
			if compiled.Validate(root) == nil {
				t.Fatal("skipped metrics must be null")
			}
			break
		}
	}
}
func TestFixtureReportAndJSONContract(t *testing.T) {
	path, queries := fixture(t)
	before, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	embedder, calls, models, mu := fakeOllama(t)
	ranker := fakeReranker(t, 2)
	configs, _ := Configuraciones("todas")
	report, err := Run(context.Background(), db, queries, Opciones{Ollama: embedder.URL, Reranker: ranker.URL, K: 5, Repeticiones: 2, Configs: configs})
	if err != nil {
		t.Fatal(err)
	}
	if len(report.Configuraciones) != 10 || report.Base.Casos != 30 || report.Base.Esquema != 3 || report.ConsultasTotal != 5 {
		t.Fatal(report)
	}
	for i, c := range report.Configuraciones {
		if i == 9 {
			if c.Estado != "omitida" || c.Metricas != nil || c.Motivo == "" || len(c.PorIdioma) != 0 || len(c.PorTipo) != 0 || len(c.Consultas) != 0 {
				t.Fatal(c)
			}
		} else if c.Estado != "ok" || c.Metricas == nil || len(c.Consultas) != 5 {
			t.Fatal(c)
		}
	}
	reranked := report.Configuraciones[8]
	for _, q := range reranked.Consultas {
		for _, c := range q.Top {
			if _, ok := c.Rangos["reranker"]; !ok {
				t.Fatal("missing reranker rank")
			}
		}
	}
	if calls.Load() != 90 {
		t.Fatal("unexpected embed requests", calls.Load())
	}
	mu.Lock()
	sequence := append([]string(nil), (*models)...)
	mu.Unlock()
	// Ten sequential queries per configuration: no interleaving of the two profiles.
	wantModels := []string{"nomic-embed-text", "nomic-embed-text", "nomic-embed-text", "nomic-embed-text", "nomic-embed-text", "nomic-embed-text", "bge-m3", "bge-m3", "nomic-embed-text"}
	for i, model := range sequence {
		if model != wantModels[i/10] {
			t.Fatal("configs interleaved", sequence)
		}
	}
	dir := t.TempDir()
	if err := report.Escribir(dir); err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(filepath.Join(dir, "resultados.json"))
	if err != nil {
		t.Fatal(err)
	}
	validateShape(t, data)
	md, err := os.ReadFile(filepath.Join(dir, "REPORTE.md"))
	if err != nil || !bytes.Contains(md, []byte("Cinco peores consultas")) || !bytes.Contains(md, []byte("p95 ms")) || !bytes.Contains(md, []byte("omitida")) {
		t.Fatal(string(md), err)
	}
	after, err := os.ReadFile(path)
	if err != nil || !bytes.Equal(before, after) {
		t.Fatal("benchmark changed database")
	}
	if os.Getenv("CASTOR_GUARDAR_EJEMPLO") == "1" {
		if err := report.Escribir("../../benchmark/ejemplo"); err != nil {
			t.Fatal(err)
		}
	}
}
func TestUnavailableServicesAreSkipped(t *testing.T) {
	path, queries := fixture(t)
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	down := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "unavailable", 400) }))
	defer down.Close()
	configs, _ := Configuraciones("base,stop_and_rerank")
	report, err := Run(context.Background(), db, queries, Opciones{Ollama: down.URL, Reranker: down.URL, K: 5, Repeticiones: 1, Configs: configs})
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range report.Configuraciones {
		if c.Estado != "omitida" || c.Metricas != nil || len(c.Consultas) > 0 || !strings.Contains(c.Motivo, "Ollama") {
			t.Fatal(c)
		}
	}
	embedder, _, _, _ := fakeOllama(t)
	report, err = Run(context.Background(), db, queries, Opciones{Ollama: embedder.URL, Reranker: down.URL, K: 5, Repeticiones: 1, Configs: configs})
	if err != nil {
		t.Fatal(err)
	}
	if report.Configuraciones[0].Estado != "ok" || report.Configuraciones[1].Estado != "omitida" || !strings.Contains(report.Configuraciones[1].Motivo, "reranker") {
		t.Fatal(report)
	}
}
func TestReadQueriesAndCLI(t *testing.T) {
	realQueries, err := LeerConsultas("../../benchmark/consultas-v1.yaml")
	if err != nil || len(realQueries) != 30 {
		t.Fatal(len(realQueries), err)
	}
	path, queries := fixture(t)
	dir := t.TempDir()
	queryPath := filepath.Join(dir, "queries.yaml")
	text := fmt.Sprintf("consultas:\n  - n: 1\n    consulta: TS2307\n    idioma: en\n    tipo: codigo\n    esperado: '%s'\n    alternativos: []\n", queries[0].Esperado)
	if err := os.WriteFile(queryPath, []byte(text), 0600); err != nil {
		t.Fatal(err)
	}
	parsed, err := LeerConsultas(queryPath)
	if err != nil || parsed[0].Esperado != queries[0].Esperado {
		t.Fatal(parsed, err)
	}
	binary := filepath.Join(dir, "benchmark")
	build := exec.Command("go", "build", "-tags", "sqlite_fts5", "-o", binary, "../../cmd/benchmark")
	build.Env = append(os.Environ(), "CGO_ENABLED=1")
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatal(err, string(output))
	}
	embedder, _, _, _ := fakeOllama(t)
	command := exec.Command(binary, "-db", path, "-consultas", queryPath, "-ollama", embedder.URL, "-configs", "base", "-salida", dir, "-repeticiones", "1")
	if output, err := command.CombinedOutput(); err != nil {
		t.Fatal(err, string(output))
	}
	data, err := os.ReadFile(filepath.Join(dir, "resultados.json"))
	if err != nil {
		t.Fatal(err)
	}
	validateShape(t, data)
	var report Reporte
	if err := json.Unmarshal(data, &report); err != nil || report.Configuraciones[0].Consultas[0].Rango != 1 {
		t.Fatal(report, err)
	}
	text += fmt.Sprintf("  - n: 2\n    consulta: conexion\n    idioma: es\n    tipo: log\n    esperado: '%s'\n    origen: fixture\n    revisar: true\n    nota: pendiente\n", queries[1].Esperado)
	if err := os.WriteFile(queryPath, []byte(text), 0600); err != nil {
		t.Fatal(err)
	}
	for _, include := range []bool{false, true} {
		args := []string{"-db", path, "-consultas", queryPath, "-ollama", embedder.URL, "-configs", "base", "-salida", dir, "-repeticiones", "1"}
		if include {
			args = append(args, "-incluir-revisar")
		}
		command := exec.Command(binary, args...)
		if output, err := command.CombinedOutput(); err != nil {
			t.Fatal(err, string(output))
		}
		data, err := os.ReadFile(filepath.Join(dir, "resultados.json"))
		if err != nil {
			t.Fatal(err)
		}
		var r Reporte
		if err := json.Unmarshal(data, &r); err != nil {
			t.Fatal(err)
		}
		want := 1
		if include {
			want = 2
		}
		if r.ConsultasTotal != want {
			t.Fatal(r)
		}
	}
	bad := []byte("consultas: []")
	os.WriteFile(queryPath, bad, 0600)
	if _, err := LeerConsultas(queryPath); err == nil {
		t.Fatal("empty accepted")
	}
}
func TestMidSearchFailureSkipsWholeConfiguration(t *testing.T) {
	path, queries := fixture(t)
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/api/tags" {
			fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text"}]}`)
		} else {
			fmt.Fprint(w, `{"embeddings":[]}`)
		}
	}))
	defer server.Close()
	configs, _ := Configuraciones("base")
	r, err := Run(context.Background(), db, queries, Opciones{Ollama: server.URL, K: 5, Repeticiones: 1, Configs: configs})
	if err != nil || r.Configuraciones[0].Estado != "omitida" || r.Configuraciones[0].Metricas != nil || len(r.Configuraciones[0].Consultas) != 0 {
		t.Fatal(r, err)
	}
}

func TestVersionTwoMetadataReviewFilterAndLogType(t *testing.T) {
	all, err := LeerConsultas("../../benchmark/consultas-v2.yaml")
	if err != nil || len(all) != 93 {
		t.Fatal(len(all), err)
	}
	reviewed, logs, noted, origins := 0, 0, 0, 0
	for _, q := range all {
		if q.Revisar {
			reviewed++
		}
		if q.Tipo == "log" {
			logs++
		}
		if q.Nota != "" {
			noted++
		}
		if q.Origen != "" {
			origins++
		}
	}
	if reviewed == 0 || logs == 0 || noted == 0 || origins == 0 {
		t.Fatal("metadata lost", reviewed, logs, noted, origins)
	}
	path, queries := fixture(t)
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	server, _, _, _ := fakeOllama(t)
	queries[0].Revisar = true
	queries[0].Origen = "auditor"
	queries[0].Nota = "revisar"
	queries[1].Tipo = "log"
	configs, _ := Configuraciones("base")
	opt := Opciones{Ollama: server.URL, K: 5, Repeticiones: 1, Configs: configs}
	for _, include := range []bool{false, true} {
		opt.IncluirRevisar = include
		r, err := Run(context.Background(), db, queries, opt)
		if err != nil {
			t.Fatal(err)
		}
		want := 4
		if include {
			want = 5
		}
		if r.ConsultasTotal != want || len(r.Configuraciones[0].Consultas) != want || r.Configuraciones[0].PorTipo["log"].N != 1 {
			t.Fatal(r)
		}
		data, _ := json.Marshal(r)
		validateShape(t, data)
	}
}
