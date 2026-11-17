package api

import (
	"bytes"
	"context"
	"crypto/sha256"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"testing/fstest"
	"time"
	"unicode/utf8"

	"github.com/santhosh-tekuri/jsonschema/v6"
	"gopkg.in/yaml.v3"
	"orchestor/buscador"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/modelos"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/testfixture"
)

type embedderFunc func(context.Context, string) ([]float32, error)

func (f embedderFunc) EmbedQuery(ctx context.Context, text string) ([]float32, error) {
	return f(ctx, text)
}
func fixedVector() []float32      { v := make([]float32, 768); v[0] = 1; return v }
func discardLogger() *slog.Logger { return slog.New(slog.NewJSONHandler(io.Discard, nil)) }
func fixture(t *testing.T) (*sql.DB, string) {
	t.Helper()
	path := testfixture.Crear(t, 30)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err = d.Exec("DELETE FROM fuentes WHERE fingerprint=(SELECT fingerprint FROM casos WHERE id=6)"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	d, err = localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { d.Close() })
	return d, path
}
func testHandler(t *testing.T, emb search.Embedder, opt Opciones) (http.Handler, *sql.DB) {
	t.Helper()
	d, _ := fixture(t)
	if opt.Logger == nil {
		opt.Logger = discardLogger()
	}
	return Nuevo(search.Nuevo(d, emb, search.Opciones{}), NuevaSalud(d, "http://ollama.invalid", func(context.Context) (bool, bool) { return true, true }), opt), d
}
func request(h http.Handler, method, path, body, contentType string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(method, path, strings.NewReader(body))
	if contentType != "" {
		r.Header.Set("Content-Type", contentType)
	}
	w := httptest.NewRecorder()
	h.ServeHTTP(w, r)
	return w
}

type contract struct {
	doc      map[string]any
	compiler *jsonschema.Compiler
}

func loadContract(t *testing.T) *contract {
	t.Helper()
	raw, err := os.ReadFile("../../api/openapi.yaml")
	if err != nil {
		t.Fatal(err)
	}
	var doc map[string]any
	if err = yaml.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	// Normalize YAML integers to the JSON number representation expected by the validator.
	normalized, err := json.Marshal(doc)
	if err != nil {
		t.Fatal(err)
	}
	if err = json.Unmarshal(normalized, &doc); err != nil {
		t.Fatal(err)
	}
	compiler := jsonschema.NewCompiler()
	if err = compiler.AddResource("https://castor.invalid/openapi.yaml", doc); err != nil {
		t.Fatal(err)
	}
	return &contract{doc, compiler}
}
func (c *contract) validate(t *testing.T, name string, raw []byte) {
	t.Helper()
	schema, err := c.compiler.Compile("https://castor.invalid/openapi.yaml#/components/schemas/" + name)
	if err != nil {
		t.Fatal(err)
	}
	var value any
	if err = json.Unmarshal(raw, &value); err != nil {
		t.Fatalf("non JSON response: %s", raw)
	}
	if err = schema.Validate(value); err != nil {
		t.Fatalf("%s contract: %v\n%s", name, err, raw)
	}
}
func security(t *testing.T, w *httptest.ResponseRecorder) {
	t.Helper()
	for header, value := range map[string]string{"X-Content-Type-Options": "nosniff", "Content-Security-Policy": CSP, "Referrer-Policy": "no-referrer"} {
		if w.Header().Get(header) != value {
			t.Errorf("missing security header %s: %q", header, w.Header().Get(header))
		}
	}
}
func TestSearchResponsesAndValidation(t *testing.T) {
	h, d := testHandler(t, nil, Opciones{})
	contract := loadContract(t)
	for _, tc := range []struct {
		name, method, path, body, media string
		status                          int
	}{
		{"success", "POST", "/search", `{"texto":"E0006","k":1}`, "application/json; charset=utf-8", 200},
		{"empty results", "POST", "/search", `{"texto":"nohaycoincidencia"}`, "application/json", 200},
		{"bad JSON", "POST", "/search", "{", "application/json", 400},
		{"unknown", "POST", "/search", `{"texto":"TS2307","secret":1}`, "application/json", 400},
		{"empty", "POST", "/search", `{"texto":""}`, "application/json", 400},
		{"whitespace", "POST", "/search", `{"texto":"   "}`, "application/json", 400},
		{"long", "POST", "/search", `{"texto":"` + strings.Repeat("á", 2001) + `"}`, "application/json", 400},
		{"extra JSON", "POST", "/search", `{"texto":"x"} {}`, "application/json", 400},
		{"wrong k", "POST", "/search", `{"texto":"x","k":1.5}`, "application/json", 400},
		{"null k", "POST", "/search", `{"texto":"x","k":null}`, "application/json", 400},
		{"string k", "POST", "/search", `{"texto":"x","k":"5"}`, "application/json", 400},
		{"null", "POST", "/search", "null", "application/json", 400},
		{"wrong method", "GET", "/search", "", "", 405},
		{"health method", "POST", "/health", "", "application/json", 405},
		{"unknown path", "GET", "/missing", "", "", 404},
		{"large body", "POST", "/search", strings.Repeat(" ", 16*1024) + `{"texto":"x"}`, "application/json", 413},
		{"missing media", "POST", "/search", `{"texto":"x"}`, "", 415},
		{"wrong media", "POST", "/search", `{"texto":"x"}`, "text/plain", 415},
	} {
		t.Run(tc.name, func(t *testing.T) {
			w := request(h, tc.method, tc.path, tc.body, tc.media)
			security(t, w)
			if w.Code != tc.status {
				t.Fatalf("status=%d want=%d: %s", w.Code, tc.status, w.Body.String())
			}
			schema := "Error"
			if w.Code == 200 {
				schema = "Resultado"
			}
			contract.validate(t, schema, w.Body.Bytes())
			if w.Code == 405 && !strings.Contains(w.Header().Get("Allow"), "OPTIONS") {
				t.Fatal("missing Allow")
			}
			if tc.name == "success" {
				var result search.Resultado
				if err := json.Unmarshal(w.Body.Bytes(), &result); err != nil {
					t.Fatal(err)
				}
				if len(result.Casos) != 1 || result.Casos[0].ID != 6 || result.Casos[0].Soluciones == nil || result.Casos[0].Fuentes == nil {
					t.Fatalf("arrays or result wrong: %s", w.Body.String())
				}
				if result.Orden != "rrf" || result.Casos[0].PuntajeReranker != nil || result.Confianza.Nivel != "baja" {
					t.Fatalf("missing fallback confidence metadata: %+v", result)
				}
			}
		})
	}
	d.Close()
	w := request(h, "POST", "/search", `{"texto":"TS2307"}`, "application/json")
	if w.Code != 503 {
		t.Fatalf("closed DB: %d %s", w.Code, w.Body.String())
	}
	contract.validate(t, "Error", w.Body.Bytes())
	if strings.Contains(w.Body.String(), "sql") || strings.Contains(w.Body.String(), "/Users") {
		t.Fatal("internal DB details leaked")
	}
}

func TestCORSAndStatics(t *testing.T) {
	static, err := fs.Sub(buscador.Archivos, "web/dist")
	if err != nil {
		t.Fatal(err)
	}
	h, _ := testHandler(t, nil, Opciones{Estaticos: static})
	for _, origin := range []string{"http://localhost:5173", "http://127.0.0.1:8080", "http://[::1]:3000", "https://localhost:5173", "http://localhost.evil.com", "http://evil.com", "null", "http://127.0.0.1.nip.io", "http://user@localhost:5173", "http://localhost/path", "http://localhost?x=1", "http://localhost:99999"} {
		t.Run(origin, func(t *testing.T) {
			r := httptest.NewRequest("OPTIONS", "/search", nil)
			r.Header.Set("Origin", origin)
			r.Header.Set("Access-Control-Request-Method", "POST")
			r.Header.Set("Access-Control-Request-Headers", "Content-Type")
			w := httptest.NewRecorder()
			h.ServeHTTP(w, r)
			security(t, w)
			want := origin == "http://localhost:5173" || origin == "http://127.0.0.1:8080" || origin == "http://[::1]:3000"
			if w.Code != 204 || w.Header().Get("Vary") != "Origin" {
				t.Fatalf("preflight failed: %d %v", w.Code, w.Header())
			}
			if want {
				if w.Header().Get("Access-Control-Allow-Origin") != origin || !strings.Contains(w.Header().Get("Access-Control-Allow-Methods"), "POST") || w.Header().Get("Access-Control-Allow-Headers") != "Content-Type" {
					t.Fatalf("allowed preflight headers: %v", w.Header())
				}
			} else {
				for key := range w.Header() {
					if strings.HasPrefix(key, "Access-Control-") {
						t.Fatalf("forbidden origin got CORS headers: %v", w.Header())
					}
				}
			}
			if w.Header().Get("Access-Control-Allow-Credentials") != "" || w.Header().Get("Access-Control-Allow-Origin") == "*" {
				t.Fatal("unsafe CORS")
			}
		})
	}
	for _, tc := range []struct {
		path   string
		status int
	}{{"/", 200}, {"/missing.js", 404}, {"/search", 405}} {
		w := request(h, "GET", tc.path, "", "")
		security(t, w)
		if w.Code != tc.status {
			t.Fatalf("%s: %d %s", tc.path, w.Code, w.Body.String())
		}
		if tc.path == "/" && (!strings.Contains(w.Body.String(), "Castor · Buscador de errores") || !strings.Contains(w.Body.String(), `src="./app.js"`)) {
			t.Fatal("embedded UI missing")
		}
		if tc.status != 200 && !json.Valid(w.Body.Bytes()) {
			t.Fatal("non-JSON routing error")
		}
	}
	priority, _ := testHandler(t, nil, Opciones{Estaticos: fstest.MapFS{"index.html": {Data: []byte("placeholder")}, "search": {Data: []byte("wrong")}, "health": {Data: []byte("wrong")}}})
	if w := request(priority, "GET", "/health", "", ""); w.Code != 200 || !json.Valid(w.Body.Bytes()) {
		t.Fatal("static health took priority")
	}
	if w := request(priority, "GET", "/search", "", ""); w.Code != 405 {
		t.Fatal("static search took priority")
	}
	r := httptest.NewRequest("GET", "/health", nil)
	r.Header.Set("Origin", "http://evil.com")
	w := httptest.NewRecorder()
	h.ServeHTTP(w, r)
	if w.Code != 200 || w.Header().Get("Access-Control-Allow-Origin") != "" {
		t.Fatal("disallowed CORS origin blocked ordinary request")
	}
}

func TestSemaphoreAndTimeout(t *testing.T) {
	t.Run("semaphore", func(t *testing.T) {
		started, release := make(chan struct{}), make(chan struct{})
		var once sync.Once
		emb := embedderFunc(func(ctx context.Context, _ string) ([]float32, error) {
			once.Do(func() { close(started) })
			select {
			case <-release:
				return fixedVector(), nil
			case <-ctx.Done():
				return nil, ctx.Err()
			}
		})
		h, _ := testHandler(t, emb, Opciones{MaxConcurrentes: 1})
		done := make(chan *httptest.ResponseRecorder, 1)
		go func() { done <- request(h, "POST", "/search", `{"texto":"TS2307"}`, "application/json") }()
		<-started
		start := time.Now()
		w := request(h, "POST", "/search", `{"texto":"TS2307"}`, "application/json")
		elapsed := time.Since(start)
		close(release)
		if w.Code != 503 || w.Header().Get("Retry-After") != "1" || elapsed > 250*time.Millisecond {
			t.Fatalf("not immediate overload: %d %v %v", w.Code, elapsed, w.Header())
		}
		loadContract(t).validate(t, "Error", w.Body.Bytes())
		if first := <-done; first.Code != 200 {
			t.Fatalf("active search failed: %s", first.Body.String())
		}
		if retry := request(h, "POST", "/search", `{"texto":"TS2307"}`, "application/json"); retry.Code != 200 {
			t.Fatal("slot not released")
		}
	})
	t.Run("five second cap", func(t *testing.T) {
		emb := embedderFunc(func(ctx context.Context, _ string) ([]float32, error) { <-ctx.Done(); return nil, ctx.Err() })
		h, _ := testHandler(t, emb, Opciones{})
		start := time.Now()
		w := request(h, "POST", "/search", `{"texto":"TS2307"}`, "application/json")
		if elapsed := time.Since(start); elapsed > 5500*time.Millisecond || w.Code != 200 {
			t.Fatalf("timeout: %v status=%d", elapsed, w.Code)
		}
		var result search.Resultado
		if err := json.Unmarshal(w.Body.Bytes(), &result); err != nil {
			t.Fatal(err)
		}
		if state := result.Canales["semantico"]; state.Usado || state.Motivo != "timeout" {
			t.Fatalf("semantic timeout not marked: %+v", state)
		}
		loadContract(t).validate(t, "Resultado", w.Body.Bytes())
	})
}

func TestRequestLogsAndPanic(t *testing.T) {
	var logs bytes.Buffer
	logger := slog.New(slog.NewJSONHandler(&logs, nil))
	h, _ := testHandler(t, nil, Opciones{Logger: logger})
	const sentinel = "TOKEN_CENTINELA_/Users/private/á/secret=ABC123"
	body, _ := json.Marshal(map[string]any{"texto": sentinel})
	w := request(h, "POST", "/search", string(body), "application/json")
	if w.Code != 200 {
		t.Fatal(w.Body.String())
	}
	if strings.Contains(logs.String(), sentinel) || strings.Contains(logs.String(), "TOKEN_CENTINELA") || strings.Contains(logs.String(), "/Users/private") {
		t.Fatalf("query leaked into log")
	}
	var record map[string]any
	if err := json.Unmarshal(bytes.TrimSpace(logs.Bytes()), &record); err != nil {
		t.Fatal(err)
	}
	sum := sha256.Sum256([]byte(sentinel))
	if record["texto_sha256"] != fmt.Sprintf("%x", sum)[:12] || record["texto_largo"] != float64(utf8.RuneCountInString(sentinel)) {
		t.Fatalf("wrong redacted query metadata: %v", record)
	}
	for _, key := range []string{"metodo", "ruta", "estado", "dur_ms", "k", "resultados", "canales_usados", "request_id"} {
		if _, ok := record[key]; !ok {
			t.Errorf("missing log key %s", key)
		}
	}
	if record["request_id"] != w.Header().Get("X-Request-ID") {
		t.Fatal("request id not correlated")
	}
	panicHandler := Nuevo(nil, func(context.Context) Salud { panic("SECRET /internal/path SQL SELECT") }, Opciones{Logger: logger})
	w = request(panicHandler, "GET", "/health", "", "")
	security(t, w)
	if w.Code != 500 || strings.Contains(w.Body.String(), "SECRET") || strings.Contains(logs.String(), "SECRET") {
		t.Fatalf("panic leaked or wrong status: %d %s", w.Code, w.Body.String())
	}
	loadContract(t).validate(t, "Error", w.Body.Bytes())
}

func pingClient(t *testing.T, url string) PingFunc {
	t.Helper()
	client, err := ollama.New(url, ollama.DefaultModel, 2*time.Second)
	if err != nil {
		t.Fatal(err)
	}
	return func(ctx context.Context) (bool, bool) {
		err := client.Ping(ctx)
		return err == nil || errors.Is(err, ollama.ErrModeloNoDescargado), err == nil
	}
}
func TestHealthCacheAndStates(t *testing.T) {
	var calls atomic.Int32
	ollamaServer := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		calls.Add(1)
		fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text:latest"}]}`)
	}))
	defer ollamaServer.Close()
	db, _ := fixture(t)
	checker := &healthChecker{db: db, url: ollamaServer.URL, ping: pingClient(t, ollamaServer.URL)}
	h := Nuevo(nil, checker.check, Opciones{Logger: discardLogger()})
	contract := loadContract(t)
	var wg sync.WaitGroup
	for i := 0; i < 12; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			w := request(h, "GET", "/health", "", "")
			if w.Code != 200 {
				t.Errorf("health status %d", w.Code)
			}
			var state Salud
			if err := json.Unmarshal(w.Body.Bytes(), &state); err != nil || state.Estado != "ok" || state.Base.Cobertura != "30/30" {
				t.Errorf("health: %s %v", w.Body.String(), err)
			}
		}()
	}
	wg.Wait()
	if calls.Load() != 1 {
		t.Fatalf("cache missed concurrently: calls=%d", calls.Load())
	}
	w := request(h, "GET", "/health", "", "")
	contract.validate(t, "Salud", w.Body.Bytes())
	if calls.Load() != 1 {
		t.Fatal("cache did not persist")
	}
	checker.mu.Lock()
	checker.checkedAt = time.Now().Add(-31 * time.Second)
	checker.mu.Unlock()
	request(h, "GET", "/health", "", "")
	if calls.Load() != 2 {
		t.Fatal("expired cache did not refresh")
	}
	for _, tc := range []struct {
		name                  string
		available, downloaded bool
	}{{"caído", false, false}, {"modelo ausente", true, false}} {
		t.Run(tc.name, func(t *testing.T) {
			fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if tc.available {
					fmt.Fprint(w, `{"models":[]}`)
				} else {
					http.Error(w, "fixture unavailable", 400)
				}
			}))
			defer fake.Close()
			if !tc.available {
				fake.Close()
			}
			degraded := Nuevo(nil, NuevaSalud(db, fake.URL, pingClient(t, fake.URL)), Opciones{Logger: discardLogger()})
			w := request(degraded, "GET", "/health", "", "")
			var state Salud
			if err := json.Unmarshal(w.Body.Bytes(), &state); err != nil || w.Code != 200 || state.Estado != "degradado" || state.Ollama.Disponible != tc.available || state.Ollama.ModeloDescargado {
				t.Fatalf("health degrade: %s %v", w.Body.String(), err)
			}
			contract.validate(t, "Salud", w.Body.Bytes())
		})
	}
	db.Close()
	w = request(h, "GET", "/health", "", "")
	if w.Code != 503 || !strings.Contains(w.Body.String(), `"estado":"error"`) {
		t.Fatalf("closed base health: %d %s", w.Code, w.Body.String())
	}
	contract.validate(t, "Salud", w.Body.Bytes())
}

func TestContractExamplesAndGuards(t *testing.T) {
	c := loadContract(t)
	if c.doc["openapi"] != "3.1.0" {
		t.Fatal("wrong OpenAPI version")
	}
	for _, path := range c.doc["paths"].(map[string]any) {
		for _, operation := range path.(map[string]any) {
			op := operation.(map[string]any)
			for _, response := range op["responses"].(map[string]any) {
				content, ok := response.(map[string]any)["content"].(map[string]any)
				if !ok {
					continue
				}
				media := content["application/json"].(map[string]any)
				ref := media["schema"].(map[string]any)["$ref"].(string)
				name := strings.TrimPrefix(ref, "#/components/schemas/")
				if example, ok := media["example"]; ok {
					raw, _ := json.Marshal(example)
					c.validate(t, name, raw)
				}
				if examples, ok := media["examples"].(map[string]any); ok {
					for _, v := range examples {
						raw, _ := json.Marshal(v.(map[string]any)["value"])
						c.validate(t, name, raw)
					}
				}
			}
		}
	}
	h, _ := testHandler(t, nil, Opciones{})
	w := request(h, "POST", "/search", `{"texto":"E0006","k":1}`, "application/json")
	var original map[string]any
	if err := json.Unmarshal(w.Body.Bytes(), &original); err != nil {
		t.Fatal(err)
	}
	schema, err := c.compiler.Compile("https://castor.invalid/openapi.yaml#/components/schemas/Resultado")
	if err != nil {
		t.Fatal(err)
	}
	for _, mutation := range []string{"missing milliseconds", "null cases", "bad channel"} {
		raw, _ := json.Marshal(original)
		var value map[string]any
		json.Unmarshal(raw, &value)
		switch mutation {
		case "missing milliseconds":
			delete(value, "duracion_ms")
		case "null cases":
			value["casos"] = nil
		case "bad channel":
			value["canales"].(map[string]any)["exacto"].(map[string]any)["duracion_ms"] = "bad"
		}
		if schema.Validate(value) == nil {
			t.Errorf("contract accepted %s", mutation)
		}
	}
}

func TestCurlFixtureExamples(t *testing.T) {
	curl, err := exec.LookPath("curl")
	if err != nil {
		t.Skip("curl no instalado")
	}
	db, _ := fixture(t)
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text:latest"}]}`)
	}))
	defer fake.Close()
	healthy := httptest.NewServer(Nuevo(search.Nuevo(db, nil, search.Opciones{}), NuevaSalud(db, fake.URL, pingClient(t, fake.URL)), Opciones{Logger: discardLogger()}))
	defer healthy.Close()
	degradedFake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "fixture unavailable", 400) }))
	defer degradedFake.Close()
	degraded := httptest.NewServer(Nuevo(nil, NuevaSalud(db, degradedFake.URL, pingClient(t, degradedFake.URL)), Opciones{Logger: discardLogger()}))
	defer degraded.Close()
	contract := loadContract(t)
	for _, tc := range []struct{ url, body, schema string }{{healthy.URL + "/search", `{"texto":"E0006","k":1}`, "Resultado"}, {healthy.URL + "/health", "", "Salud"}, {degraded.URL + "/health", "", "Salud"}} {
		args := []string{"-sS", "--max-time", "10"}
		if tc.body != "" {
			args = append(args, "-H", "Content-Type: application/json", "-d", tc.body)
		}
		args = append(args, tc.url)
		command := exec.Command(curl, args...)
		output, err := command.CombinedOutput()
		if err != nil {
			t.Fatalf("curl: %v %s", err, output)
		}
		contract.validate(t, tc.schema, output)
		if tc.body != "" {
			t.Logf("curl -sS --max-time 10 -H 'Content-Type: application/json' -d '%s' '%s'\n%s", tc.body, tc.url, output)
		} else {
			t.Logf("curl -sS --max-time 10 '%s'\n%s", tc.url, output)
		}
	}
}

func TestRerankerResponseContract(t *testing.T) {
	d, _ := fixture(t)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		var req struct{ Documents []string }
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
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
	var logs bytes.Buffer
	logger := slog.New(slog.NewJSONHandler(&logs, nil))
	handler := Nuevo(search.Nuevo(d, nil, search.Opciones{Reranker: client, RerankTopN: 3}), nil, Opciones{Logger: logger})
	response := request(handler, "POST", "/search", `{"texto":"general","k":5}`, "application/json")
	if response.Code != 200 {
		t.Fatal(response.Code, response.Body.String())
	}
	loadContract(t).validate(t, "Resultado", response.Body.Bytes())
	var found search.Resultado
	if err := json.Unmarshal(response.Body.Bytes(), &found); err != nil || !found.Canales["reranker"].Usado {
		t.Fatal(found, err)
	}
	if found.Orden != "reranker" || found.Confianza.Nivel != "baja" || found.Confianza.Margen == nil || found.Casos[0].PuntajeReranker == nil || *found.Casos[0].PuntajeReranker != -98 {
		t.Fatalf("reranker metadata missing or wrong: %+v", found)
	}
	for i, c := range found.Casos {
		rank := 0
		if i < 3 {
			rank = i + 1
		}
		if c.Rangos["reranker"] != rank {
			t.Fatal(c)
		}
		if (i < 3) != (c.PuntajeReranker != nil) {
			t.Fatalf("unexpected reranker score on case %d: %+v", i, c)
		}
	}
	var record struct {
		Canales []string `json:"canales_usados"`
	}
	if err := json.Unmarshal(logs.Bytes(), &record); err != nil {
		t.Fatal(err)
	}
	present := false
	for _, c := range record.Canales {
		present = present || c == "reranker"
	}
	if !present {
		t.Fatal("reranker missing from request log", record)
	}
}

func TestRerankerHealthSharedCacheAndSelectedProfile(t *testing.T) {
	db, path := fixture(t)
	writer, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	vector := "[1," + strings.Repeat("0,", 1022) + "0]"
	for id := 1; id <= 3; id++ {
		if _, err := writer.Exec("INSERT INTO casos_vec_bge_m3(rowid,embedding) VALUES(?,?)", id, vector); err != nil {
			t.Fatal(err)
		}
		if _, err := writer.Exec("INSERT INTO embeddings_meta VALUES(?,'bge-m3','fixture',1024,'2026-11-04T00:00:00Z')", id); err != nil {
			t.Fatal(err)
		}
	}
	writer.Close()
	var calls, pings atomic.Int32
	var available atomic.Bool
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		calls.Add(1)
		if !available.Load() {
			http.Error(w, "SECRET unavailable", 500)
			return
		}
		fmt.Fprint(w, `{"results":[{"index":0,"relevance_score":0}]}`)
	}))
	defer fake.Close()
	client, err := rerank.New(fake.URL, time.Second)
	if err != nil {
		t.Fatal(err)
	}
	perfil, _ := modelos.Obtener("bge-m3")
	checker := &healthChecker{db: db, url: "http://ollama.invalid", perfil: perfil, ping: func(context.Context) (bool, bool) { pings.Add(1); return true, true }, rerankerURL: fake.URL, pingReranker: client.Ping}
	h := Nuevo(nil, checker.check, Opciones{Logger: discardLogger()})
	responses := make(chan *httptest.ResponseRecorder, 12)
	var group sync.WaitGroup
	for i := 0; i < 12; i++ {
		group.Add(1)
		go func() { defer group.Done(); responses <- request(h, "GET", "/health", "", "") }()
	}
	group.Wait()
	close(responses)
	contract := loadContract(t)
	for response := range responses {
		contract.validate(t, "Salud", response.Body.Bytes())
		var state Salud
		if err := json.Unmarshal(response.Body.Bytes(), &state); err != nil || response.Code != 200 || state.Estado != "degradado" || state.Reranker == nil || state.Reranker.Disponible || state.Reranker.URL != fake.URL || state.Base.Modelo != "bge-m3" || state.Base.Vectores != 3 || state.Base.Cobertura != "3/30" {
			t.Fatal(state, err)
		}
	}
	if calls.Load() != 1 || pings.Load() != 1 {
		t.Fatal("cache missed", calls.Load(), pings.Load())
	}
	available.Store(true)
	if state := checker.check(context.Background()); state.Estado != "degradado" || calls.Load() != 1 {
		t.Fatal("cache not retained", state)
	}
	checker.mu.Lock()
	checker.checkedAt = time.Now().Add(-31 * time.Second)
	checker.mu.Unlock()
	state := checker.check(context.Background())
	if state.Estado != "ok" || state.Reranker == nil || !state.Reranker.Disponible || calls.Load() != 2 || pings.Load() != 2 {
		t.Fatal(state, calls.Load(), pings.Load())
	}
	state.Reranker.URL = "mutated"
	if checker.check(context.Background()).Reranker.URL != fake.URL {
		t.Fatal("cached object leaked mutable pointer")
	}
	fake.Close()
	checker.mu.Lock()
	checker.checkedAt = time.Now().Add(-31 * time.Second)
	checker.mu.Unlock()
	state = checker.check(context.Background())
	if state.Estado != "degradado" || state.Reranker.Disponible {
		t.Fatal("closed reranker not degraded", state)
	}
}
