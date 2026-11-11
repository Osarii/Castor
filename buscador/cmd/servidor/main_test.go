package main

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"log/slog"
	"net"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"orchestor/buscador/internal/cuentas"
	"orchestor/buscador/internal/testfixture"
	"orchestor/buscador/internal/vision"
)

func TestConfiguration(t *testing.T) {
	for _, name := range []string{"CASTOR_VISION_TIMEOUT", "CASTOR_VISION_NUM_CTX", "CASTOR_VOTOS_DB", "CASTOR_DB", "CASTOR_OLLAMA", "CASTOR_ESCUCHAR", "CASTOR_RERANKER", "CASTOR_VISION_MODELO", "CASTOR_OLLAMA_KEEP_ALIVE", "CASTOR_CUENTAS_DB", "CASTOR_AUTH"} {
		t.Setenv(name, "")
	}
	t.Setenv("CASTOR_VISION_MODELO", "qwen2.5vl:7b")
	t.Setenv("CASTOR_OLLAMA_KEEP_ALIVE", "30m")
	defaults, err := configuration(nil)
	if err != nil || defaults.Listen != "127.0.0.1:8080" || defaults.DB != "castor-busqueda.db" || defaults.Ollama != "http://127.0.0.1:11434" || defaults.MaxConcurrentes != 16 || defaults.Modelo != "bge-m3" || defaults.Reranker != "" || defaults.VotosDB != "" || defaults.CuentasDB != "castor-cuentas.db" || defaults.Auth != "on" {
		t.Fatalf("defaults: %+v %v", defaults, err)
	}
	opt := defaults.opcionesBusqueda()
	if opt.Modelo != "bge-m3" || !opt.StopWords || !opt.LexicoAndPrimero || opt.Reranker != nil || opt.RerankTopN != 30 || opt.RerankMaxRunas != 700 || opt.RerankTimeout != 3*time.Second {
		t.Fatal(opt)
	}
	t.Setenv("CASTOR_RERANKER", "http://127.0.0.1:11435/v1/rerank")
	configured, err := configuration(nil)
	if err != nil || configured.Reranker != "http://127.0.0.1:11435/v1/rerank" {
		t.Fatal(configured, err)
	}
	disabled, err := configuration([]string{"-reranker", "", "-modelo", "nomic-embed-text"})
	if err != nil || disabled.Reranker != "" || disabled.Modelo != "nomic-embed-text" {
		t.Fatal(disabled, err)
	}
	t.Setenv("CASTOR_VOTOS_DB", "local-votos.db")
	t.Setenv("CASTOR_DB", "environment.db")
	t.Setenv("CASTOR_OLLAMA", "http://127.0.0.1:11435")
	t.Setenv("CASTOR_ESCUCHAR", "127.0.0.1:9000")
	env, err := configuration(nil)
	if err != nil || env.Listen != "127.0.0.1:9000" || env.DB != "environment.db" || env.VotosDB != "local-votos.db" || env.Ollama != "http://127.0.0.1:11435" {
		t.Fatalf("env: %+v %v", env, err)
	}
	flags, err := configuration([]string{"-db", "flag.db", "-ollama", "http://127.0.0.1:12345", "-escuchar", "[::1]:7000", "-sin-semantica", "-max-concurrentes", "2"})
	if err != nil || flags.DB != "flag.db" || flags.Ollama != "http://127.0.0.1:12345" || flags.Listen != "[::1]:7000" || !flags.SinSemantica || flags.MaxConcurrentes != 2 {
		t.Fatalf("flags: %+v %v", flags, err)
	}
	for _, args := range [][]string{{"-escuchar", "0.0.0.0:8080", "-auth", "off"}, {"-escuchar", "192.168.1.145:8080", "-auth", "off"}, {"-escuchar", "evil.com:80"}, {"-escuchar", "127.0.0.1:bad"}, {"-escuchar", "127.0.0.1:65536"}, {"-max-concurrentes", "0"}, {"unexpected"}} {
		if _, err := configuration(args); err == nil {
			t.Errorf("accepted unsafe configuration: %v", args)
		}
	}
	tailscale, err := configuration([]string{"-escuchar", "100.64.0.20:8080"})
	if err != nil || tailscale.Listen != "100.64.0.20:8080" {
		t.Fatalf("tailscale listen rejected: %+v %v", tailscale, err)
	}
	server := httpServer(defaults.Listen, http.NotFoundHandler(), defaults.VisionTimeout)
	if server.Addr != "127.0.0.1:8080" || server.ReadHeaderTimeout != 5*time.Second || server.ReadTimeout != 10*time.Second || server.WriteTimeout != 90*time.Second || server.IdleTimeout != 60*time.Second {
		t.Fatalf("server timeouts: %+v", server)
	}
}
func TestGracefulShutdown(t *testing.T) {
	started, release := make(chan struct{}), make(chan struct{})
	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		close(started)
		<-release
		io.WriteString(w, "completed")
	})
	fixture := httptest.NewUnstartedServer(handler)
	defer fixture.Close()
	server := httpServer(fixture.Listener.Addr().String(), handler, vision.DefaultTimeout)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	done := make(chan error, 1)
	go func() { done <- serve(ctx, server, fixture.Listener) }()
	response := make(chan string, 1)
	go func() {
		client := &http.Client{Timeout: 3 * time.Second}
		resp, err := client.Get("http://" + fixture.Listener.Addr().String())
		if err != nil {
			response <- err.Error()
			return
		}
		defer resp.Body.Close()
		body, _ := io.ReadAll(resp.Body)
		response <- string(body)
	}()
	select {
	case <-started:
	case <-time.After(2 * time.Second):
		t.Fatal("request did not start")
	}
	cancel()
	select {
	case err := <-done:
		close(release)
		t.Fatalf("shutdown discarded active request: %v", err)
	case <-time.After(50 * time.Millisecond):
	}
	close(release)
	if got := <-response; got != "completed" {
		t.Fatalf("in-flight response lost: %s", got)
	}
	select {
	case err := <-done:
		if err != nil {
			t.Fatal(err)
		}
	case <-time.After(2 * time.Second):
		t.Fatal("graceful shutdown did not finish")
	}
	conn, err := net.DialTimeout("tcp", fixture.Listener.Addr().String(), 100*time.Millisecond)
	if err == nil {
		conn.Close()
		t.Fatal("listener accepted after shutdown")
	}
}

type startupLog struct {
	bytes.Buffer
	cancel context.CancelFunc
}

func (w *startupLog) Write(data []byte) (int, error) {
	n, err := w.Buffer.Write(data)
	var entry struct{ Msg string }
	if json.Unmarshal(data, &entry) == nil && entry.Msg == "salud inicial" {
		w.cancel()
	}
	return n, err
}
func TestRunLogsEffectiveConfigurationAndHealth(t *testing.T) {
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.WriteString(w, `{"models":[{"name":"bge-m3:latest"}]}`)
	}))
	defer fake.Close()
	cfg := config{KeepAlive: "30m", Modelo: "bge-m3", DB: testfixture.Crear(t, 30), Ollama: fake.URL, Listen: "127.0.0.1:0", SinSemantica: true, MaxConcurrentes: 16}
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	logs := &startupLog{cancel: cancel}
	if err := run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))); err != nil {
		t.Fatal(err)
	}
	var records []map[string]any
	for _, line := range strings.Split(strings.TrimSpace(logs.String()), "\n") {
		var value map[string]any
		if err := json.Unmarshal([]byte(line), &value); err != nil {
			t.Fatal(err)
		}
		records = append(records, value)
	}
	if len(records) != 2 || records[0]["msg"] != "configuración efectiva" || !strings.HasPrefix(records[0]["escuchar"].(string), "127.0.0.1:") || records[1]["msg"] != "salud inicial" || records[1]["salud"].(map[string]any)["estado"] != "ok" {
		t.Fatalf("startup logging: %s", logs.String())
	}
}

func TestRunConfiguredRerankerDownStartsDegraded(t *testing.T) {
	ollama := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { io.WriteString(w, `{"models":[{"name":"bge-m3"}]}`) }))
	defer ollama.Close()
	ranker := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "unavailable", 500) }))
	defer ranker.Close()
	cfg := config{KeepAlive: "30m", DB: testfixture.Crear(t, 30), Ollama: ollama.URL, Modelo: "bge-m3", Reranker: ranker.URL, Listen: "127.0.0.1:0", MaxConcurrentes: 16}
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	logs := &startupLog{cancel: cancel}
	if err := run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))); err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSpace(logs.String()), "\n")
	byMessage := map[string][]byte{}
	for _, line := range lines {
		var record struct{ Msg string }
		json.Unmarshal([]byte(line), &record)
		byMessage[record.Msg] = []byte(line)
	}
	var configured struct {
		Modelo, Reranker string
		StopWords        bool `json:"stopwords"`
		And              bool `json:"lexico_and_primero"`
	}
	if err := json.Unmarshal(byMessage["configuración efectiva"], &configured); err != nil || configured.Modelo != "bge-m3" || configured.Reranker != ranker.URL || !configured.StopWords || !configured.And {
		t.Fatal(configured, err)
	}
	var record struct {
		Salud struct {
			Estado   string
			Reranker struct {
				URL        string
				Disponible bool
			}
		}
	}
	if err := json.Unmarshal(byMessage["salud inicial"], &record); err != nil || record.Salud.Estado != "degradado" || record.Salud.Reranker.URL != ranker.URL || record.Salud.Reranker.Disponible {
		t.Fatal(record, err)
	}
}

type eventLog struct{ events chan map[string]any }

func (w *eventLog) Write(data []byte) (int, error) {
	var record map[string]any
	if err := json.Unmarshal(data, &record); err != nil {
		return 0, err
	}
	w.events <- record
	return len(data), nil
}
func TestWarmupDoesNotBlockAndFailureKeepsServerAlive(t *testing.T) {
	started, release := make(chan struct{}, 1), make(chan struct{})
	var chats atomic.Int32
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/api/tags":
			io.WriteString(w, `{"models":[{"name":"bge-m3"},{"name":"qwen2.5vl:7b"}]}`)
		case "/api/embed":
			var input struct {
				Input []string
				Keep  any `json:"keep_alive"`
			}
			if err := json.NewDecoder(r.Body).Decode(&input); err != nil {
				t.Error(err)
			}
			if len(input.Input) != 1 || input.Input[0] != "warmup" || input.Keep != "30m" {
				t.Error("bad warmup payload")
			}
			started <- struct{}{}
			select {
			case <-release:
			case <-r.Context().Done():
				return
			}
			http.Error(w, "SECRET failure", 400)
		case "/api/chat":
			chats.Add(1)
			http.Error(w, "vision must not warm up", 500)
		default:
			http.Error(w, "unexpected", 501)
		}
	}))
	defer fake.Close()
	ranker := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "failed", 500) }))
	defer ranker.Close()
	t.Setenv("CASTOR_VISION_MODELO", "qwen2.5vl:7b")
	t.Setenv("CASTOR_OLLAMA_KEEP_ALIVE", "30m")
	t.Setenv("CASTOR_RERANKER", ranker.URL)
	cfg, err := configuration([]string{"-db", testfixture.Crear(t, 30), "-ollama", fake.URL, "-escuchar", "127.0.0.1:0"})
	if err != nil {
		t.Fatal(err)
	}
	prior := version
	version = "fixture-version"
	defer func() { version = prior }()
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	logs := &eventLog{events: make(chan map[string]any, 100)}
	done := make(chan error, 1)
	go func() { done <- run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))) }()
	var address string
	select {
	case record := <-logs.events:
		address = record["escuchar"].(string)
	case <-ctx.Done():
		t.Fatal("no listener")
	}
	select {
	case <-started:
	case <-ctx.Done():
		t.Fatal("warmup not started")
	}
	client := &http.Client{Timeout: time.Second}
	resp, err := client.Get("http://" + address + "/health")
	if err != nil {
		t.Fatal("warmup blocked HTTP", err)
	}
	var health struct {
		Version, Estado string
		Vision          *struct{ Disponible bool }
	}
	json.NewDecoder(resp.Body).Decode(&health)
	resp.Body.Close()
	if resp.StatusCode != 200 || health.Version != "fixture-version" || health.Vision == nil || !health.Vision.Disponible {
		t.Fatal(health)
	}
	close(release)
	failed := map[string]bool{}
	for len(failed) < 2 {
		select {
		case record := <-logs.events:
			if record["msg"] == "calentamiento" && record["estado"] == "falló" {
				failed[record["canal"].(string)] = true
			}
		case <-ctx.Done():
			t.Fatal("warmup failure not logged")
		}
	}
	resp, err = client.Get("http://" + address + "/health")
	if err != nil {
		t.Fatal("failed warmup stopped server", err)
	}
	resp.Body.Close()
	cancel()
	if err := <-done; err != nil {
		t.Fatal(err)
	}
	if chats.Load() != 0 {
		t.Fatal("vision model warmed up")
	}
}
func TestLinkedVersion(t *testing.T) {
	binary := filepath.Join(t.TempDir(), "servidor")
	command := exec.Command("go", "build", "-tags", "sqlite_fts5", "-ldflags", "-X main.version=version-inyectada", "-o", binary, ".")
	command.Env = append(os.Environ(), "CGO_ENABLED=1")
	if out, err := command.CombinedOutput(); err != nil {
		t.Fatal(err, string(out))
	}
	command = exec.Command(binary, "--version")
	command.Env = append(os.Environ(), "CASTOR_OLLAMA_KEEP_ALIVE=invalid", "CASTOR_DB=/no-base-real.db")
	out, err := command.CombinedOutput()
	if err != nil || strings.TrimSpace(string(out)) != "version-inyectada" {
		t.Fatal(err, string(out))
	}
	command = exec.Command(binary)
	command.Env = append(os.Environ(), "CASTOR_VISION_TIMEOUT=invalid", "CASTOR_DB="+filepath.Join(t.TempDir(), "no-creada.db"))
	out, err = command.CombinedOutput()
	if err == nil || !strings.Contains(string(out), "CASTOR_VISION_TIMEOUT debe ser una duración positiva") {
		t.Fatal("invalid timeout did not fail at startup", err, string(out))
	}
}
func TestVisionAndKeepAliveFlags(t *testing.T) {
	t.Setenv("CASTOR_OLLAMA_KEEP_ALIVE", "30m")
	t.Setenv("CASTOR_VISION_MODELO", "qwen2.5vl:7b")
	c, err := configuration(nil)
	if err != nil || c.KeepAlive != "30m" || c.VisionModelo != "qwen2.5vl:7b" {
		t.Fatal(c, err)
	}
	t.Setenv("CASTOR_VISION_MODELO", "")
	t.Setenv("CASTOR_OLLAMA_KEEP_ALIVE", "-1")
	c, err = configuration(nil)
	if err != nil || c.KeepAlive != "-1" || c.VisionModelo != "" {
		t.Fatal(c, err)
	}
	c, err = configuration([]string{"-vision-modelo", "custom:7b", "-ollama-keep-alive", "2h"})
	if err != nil || c.VisionModelo != "custom:7b" || c.KeepAlive != "2h" {
		t.Fatal(c, err)
	}
	if _, err := configuration([]string{"-ollama-keep-alive", "invalid"}); err == nil {
		t.Fatal("bad keep alive accepted")
	}
}

func TestRunFeedbackDatabase(t *testing.T) {
	for _, kind := range []string{"enabled", "invalid", "search database"} {
		t.Run(kind, func(t *testing.T) {
			fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { io.WriteString(w, `{"models":[{"name":"bge-m3"}]}`) }))
			defer fake.Close()
			searchPath := testfixture.Crear(t, 30)
			before, err := os.ReadFile(searchPath)
			if err != nil {
				t.Fatal(err)
			}
			votes := filepath.Join(t.TempDir(), "votos.db")
			if kind == "invalid" {
				votes = filepath.Join(t.TempDir(), "missing", "votos.db")
			}
			if kind == "search database" {
				votes = searchPath
			}
			cfg := config{VotosDB: votes, KeepAlive: "30m", DB: searchPath, Modelo: "bge-m3", Ollama: fake.URL, Listen: "127.0.0.1:0", SinSemantica: true, MaxConcurrentes: 16}
			ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
			defer cancel()
			logs := &eventLog{events: make(chan map[string]any, 100)}
			done := make(chan error, 1)
			go func() { done <- run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))) }()
			defer func() {
				cancel()
				if err := <-done; err != nil {
					t.Error(err)
				}
			}()
			address := ""
			for address == "" {
				select {
				case record := <-logs.events:
					if record["msg"] == "configuración efectiva" {
						address = record["escuchar"].(string)
					}
				case <-ctx.Done():
					t.Fatal("no listener")
				}
			}
			client := &http.Client{Timeout: time.Second}
			resp, err := client.Get("http://" + address + "/health")
			if err != nil {
				t.Fatal(err)
			}
			var health struct{ Feedback struct{ Disponible bool } }
			err = json.NewDecoder(resp.Body).Decode(&health)
			resp.Body.Close()
			if err != nil || health.Feedback.Disponible != (kind == "enabled") {
				t.Fatal(health, err)
			}
			data := fmt.Sprintf(`{"solucion_id":"s1","fingerprint":"%064x","funciono":true}`, 1)
			resp, err = client.Post("http://"+address+"/feedback", "application/json", strings.NewReader(data))
			if err != nil {
				t.Fatal(err)
			}
			resp.Body.Close()
			want := 503
			if kind == "enabled" {
				want = 200
			}
			if resp.StatusCode != want {
				t.Fatal(resp.StatusCode)
			}
			after, err := os.ReadFile(searchPath)
			if err != nil || !bytes.Equal(before, after) {
				t.Fatal("search database changed", err)
			}
		})
	}
}

func TestVisionEnvironmentConfiguration(t *testing.T) {
	t.Setenv("CASTOR_VISION_TIMEOUT", "")
	t.Setenv("CASTOR_VISION_NUM_CTX", "")
	cfg, err := configuration(nil)
	if err != nil || cfg.VisionTimeout != 75*time.Second {
		t.Fatal(cfg, err)
	}
	t.Setenv("CASTOR_VISION_TIMEOUT", "90s")
	t.Setenv("CASTOR_VISION_NUM_CTX", "2048")
	cfg, err = configuration(nil)
	if err != nil || cfg.VisionTimeout != 90*time.Second {
		t.Fatal(cfg, err)
	}
	if httpServer("", nil, cfg.VisionTimeout).WriteTimeout != 105*time.Second {
		t.Fatal("HTTP truncates vision timeout")
	}
	for _, bad := range []string{"bad", "0s", "-1s"} {
		t.Setenv("CASTOR_VISION_TIMEOUT", bad)
		if _, err = configuration(nil); err == nil || !strings.Contains(err.Error(), "CASTOR_VISION_TIMEOUT") {
			t.Fatal("unclear invalid duration error", err)
		}
	}
	t.Setenv("CASTOR_VISION_TIMEOUT", "75s")
	t.Setenv("CASTOR_VISION_NUM_CTX", "bad")
	if _, err = configuration(nil); err == nil || !strings.Contains(err.Error(), "CASTOR_VISION_NUM_CTX") {
		t.Fatal(err)
	}
}

func TestServidorAutenticacion(t *testing.T) {
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.WriteString(w, `{"models":[{"name":"bge-m3"}]}`)
	}))
	defer fake.Close()

	cuentasPath := filepath.Join(t.TempDir(), "cuentas.db")
	almacen, err := cuentas.Abrir(cuentasPath, nil)
	if err != nil {
		t.Fatal(err)
	}
	tokenPlano, hash, _ := cuentas.GenerarToken()
	u, err := almacen.CrearUsuario(context.Background(), "tester1", cuentas.RolProbador, hash)
	if err != nil {
		t.Fatal(err)
	}
	_ = u
	almacen.Close()

	searchPath := testfixture.Crear(t, 30)
	cfg := config{
		CuentasDB:       cuentasPath,
		Auth:            "on",
		KeepAlive:       "30m",
		DB:              searchPath,
		Modelo:          "bge-m3",
		Ollama:          fake.URL,
		Listen:          "127.0.0.1:0",
		SinSemantica:    true,
		MaxConcurrentes: 16,
	}

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	logs := &eventLog{events: make(chan map[string]any, 100)}
	done := make(chan error, 1)
	go func() { done <- run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))) }()
	defer func() {
		cancel()
		_ = <-done
	}()

	address := ""
	for address == "" {
		select {
		case record := <-logs.events:
			if record["msg"] == "configuración efectiva" {
				address = record["escuchar"].(string)
			}
		case <-ctx.Done():
			t.Fatal("no listener")
		}
	}

	client := &http.Client{Timeout: 2 * time.Second}

	// 1. /health sin autenticación
	resp, err := client.Get("http://" + address + "/health")
	if err != nil {
		t.Fatal(err)
	}
	if resp.StatusCode != 200 {
		t.Fatalf("/health esperado 200, obtenido %d", resp.StatusCode)
	}
	var healthMap map[string]any
	json.NewDecoder(resp.Body).Decode(&healthMap)
	resp.Body.Close()
	// Comprobar que /health no contiene datos sensibles de usuarios ni tokens
	if _, ok := healthMap["token"]; ok {
		t.Fatal("/health expone token")
	}
	if _, ok := healthMap["usuarios"]; ok {
		t.Fatal("/health expone usuarios")
	}

	// 2. /search sin token -> 401
	payload := `{"texto":"test query"}`
	resp, err = client.Post("http://"+address+"/search", "application/json", strings.NewReader(payload))
	if err != nil {
		t.Fatal(err)
	}
	resp.Body.Close()
	if resp.StatusCode != 401 {
		t.Fatalf("esperado 401 sin token, obtenido %d", resp.StatusCode)
	}

	// 3. /search con token inválido -> 401
	req, _ := http.NewRequest("POST", "http://"+address+"/search", strings.NewReader(payload))
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", "Bearer token-invalido-12345")
	resp, err = client.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	resp.Body.Close()
	if resp.StatusCode != 401 {
		t.Fatalf("esperado 401 con token inválido, obtenido %d", resp.StatusCode)
	}

	// 4. /search con token válido -> 200
	req, _ = http.NewRequest("POST", "http://"+address+"/search", strings.NewReader(payload))
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", "Bearer "+tokenPlano)
	req.Header.Set("X-Weir-Prueba", "suite-smoke-pc")
	resp, err = client.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	resp.Body.Close()
	if resp.StatusCode != 200 {
		t.Fatalf("esperado 200 con token válido, obtenido %d", resp.StatusCode)
	}

	// 5. Revocar usuario y probar -> 403
	almacen, err = cuentas.Abrir(cuentasPath, nil)
	if err != nil {
		t.Fatal(err)
	}
	if err := almacen.RevocarUsuario(context.Background(), "tester1"); err != nil {
		t.Fatal(err)
	}
	almacen.Close()

	req, _ = http.NewRequest("POST", "http://"+address+"/search", strings.NewReader(payload))
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", "Bearer "+tokenPlano)
	resp, err = client.Do(req)
	if err != nil {
		t.Fatal(err)
	}
	resp.Body.Close()
	if resp.StatusCode != 403 {
		t.Fatalf("esperado 403 con usuario revocado, obtenido %d", resp.StatusCode)
	}

	// 6. Verificar que el registro con latencia, usuario y X-Weir-Prueba fue guardado
	almacen, err = cuentas.Abrir(cuentasPath, nil)
	if err != nil {
		t.Fatal(err)
	}
	defer almacen.Close()
	almacen.Flush()

	regs, err := almacen.ListarRegistros(context.Background(), cuentas.FiltroRegistros{Usuario: "tester1"})
	if err != nil || len(regs) == 0 {
		t.Fatalf("no se encontraron registros guardados: %v (len=%d)", err, len(regs))
	}

	encontradoSmoke := false
	for _, r := range regs {
		if r.Prueba == "suite-smoke-pc" {
			encontradoSmoke = true
			if r.Usuario != "tester1" || r.Estado != 200 || r.LatenciaMS <= 0 || r.Endpoint != "/search" {
				t.Fatalf("metadatos de registro incorrectos: %+v", r)
			}
		}
	}
	if !encontradoSmoke {
		t.Fatal("no se encontró registro con suite-smoke-pc")
	}
}

func TestServidorModoCompatibilidad(t *testing.T) {
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.WriteString(w, `{"models":[{"name":"bge-m3"}]}`)
	}))
	defer fake.Close()

	cuentasPath := filepath.Join(t.TempDir(), "cuentas-vacia.db")
	searchPath := testfixture.Crear(t, 30)

	cfg := config{
		CuentasDB:       cuentasPath,
		Auth:            "off",
		KeepAlive:       "30m",
		DB:              searchPath,
		Modelo:          "bge-m3",
		Ollama:          fake.URL,
		Listen:          "127.0.0.1:0",
		SinSemantica:    true,
		MaxConcurrentes: 16,
	}

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	logs := &eventLog{events: make(chan map[string]any, 100)}
	done := make(chan error, 1)
	go func() { done <- run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))) }()
	defer func() {
		cancel()
		_ = <-done
	}()

	address := ""
	for address == "" {
		select {
		case record := <-logs.events:
			if record["msg"] == "configuración efectiva" {
				address = record["escuchar"].(string)
			}
		case <-ctx.Done():
			t.Fatal("no listener")
		}
	}

	client := &http.Client{Timeout: 2 * time.Second}
	payload := `{"texto":"test compat"}`
	resp, err := client.Post("http://"+address+"/search", "application/json", strings.NewReader(payload))
	if err != nil {
		t.Fatal(err)
	}
	resp.Body.Close()
	if resp.StatusCode != 200 {
		t.Fatalf("modo compatibilidad debía devolver 200 sin auth, obtenido %d", resp.StatusCode)
	}
}

func TestServidorExigeCuentasFueraLoopback(t *testing.T) {
	cuentasPath := filepath.Join(t.TempDir(), "cuentas-vacia.db")
	searchPath := testfixture.Crear(t, 30)

	cfg := config{
		CuentasDB:       cuentasPath,
		Auth:            "on",
		KeepAlive:       "30m",
		DB:              searchPath,
		Modelo:          "bge-m3",
		Ollama:          "http://127.0.0.1:11434",
		Listen:          "100.64.0.10:8080",
		SinSemantica:    true,
		MaxConcurrentes: 16,
	}

	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Second)
	defer cancel()
	logger := slog.New(slog.NewJSONHandler(io.Discard, nil))
	err := run(ctx, cfg, logger)
	if err == nil || !strings.Contains(err.Error(), "se requiere al menos una cuenta de usuario activa para escuchar fuera de loopback") {
		t.Fatalf("se esperaba error de cuentas requeridas en tailscale, obtenido: %v", err)
	}
}

func TestMain(m *testing.M) {
	// La configuración del operador nunca debe dirigir pruebas a sus bases ni modelos.
	for _, name := range []string{"CASTOR_VOTOS_DB", "CASTOR_VISION_TIMEOUT", "CASTOR_VISION_NUM_CTX", "CASTOR_CUENTAS_DB", "CASTOR_AUTH"} {
		os.Unsetenv(name)
	}
	os.Exit(m.Run())
}
