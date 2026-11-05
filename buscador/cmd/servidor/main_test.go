package main

import (
	"bytes"
	"context"
	"encoding/json"
	"io"
	"log/slog"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"orchestor/buscador/internal/testfixture"
)

func TestConfiguration(t *testing.T) {
	for _, name := range []string{"CASTOR_DB", "CASTOR_OLLAMA", "CASTOR_ESCUCHAR", "CASTOR_RERANKER"} {
		t.Setenv(name, "")
	}
	defaults, err := configuration(nil)
	if err != nil || defaults.Listen != "127.0.0.1:8080" || defaults.DB != "castor-busqueda.db" || defaults.Ollama != "http://127.0.0.1:11434" || defaults.MaxConcurrentes != 16 || defaults.Modelo != "bge-m3" || defaults.Reranker != "" {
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
	t.Setenv("CASTOR_DB", "environment.db")
	t.Setenv("CASTOR_OLLAMA", "http://127.0.0.1:11435")
	t.Setenv("CASTOR_ESCUCHAR", "127.0.0.1:9000")
	env, err := configuration(nil)
	if err != nil || env.Listen != "127.0.0.1:9000" || env.DB != "environment.db" || env.Ollama != "http://127.0.0.1:11435" {
		t.Fatalf("env: %+v %v", env, err)
	}
	flags, err := configuration([]string{"-db", "flag.db", "-ollama", "http://127.0.0.1:12345", "-escuchar", "[::1]:7000", "-sin-semantica", "-max-concurrentes", "2"})
	if err != nil || flags.DB != "flag.db" || flags.Ollama != "http://127.0.0.1:12345" || flags.Listen != "[::1]:7000" || !flags.SinSemantica || flags.MaxConcurrentes != 2 {
		t.Fatalf("flags: %+v %v", flags, err)
	}
	for _, args := range [][]string{{"-escuchar", "0.0.0.0:8080"}, {"-escuchar", "192.168.1.145:8080"}, {"-escuchar", "evil.com:80"}, {"-escuchar", "127.0.0.1:bad"}, {"-escuchar", "127.0.0.1:65536"}, {"-max-concurrentes", "0"}, {"unexpected"}} {
		if _, err := configuration(args); err == nil {
			t.Errorf("accepted unsafe configuration: %v", args)
		}
	}
	server := httpServer(defaults.Listen, http.NotFoundHandler())
	if server.Addr != "127.0.0.1:8080" || server.ReadHeaderTimeout != 5*time.Second || server.ReadTimeout != 10*time.Second || server.WriteTimeout != 15*time.Second || server.IdleTimeout != 60*time.Second {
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
	server := httpServer(fixture.Listener.Addr().String(), handler)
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
	cfg := config{Modelo: "bge-m3", DB: testfixture.Crear(t, 30), Ollama: fake.URL, Listen: "127.0.0.1:0", SinSemantica: true, MaxConcurrentes: 16}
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
	cfg := config{DB: testfixture.Crear(t, 30), Ollama: ollama.URL, Modelo: "bge-m3", Reranker: ranker.URL, Listen: "127.0.0.1:0", MaxConcurrentes: 16}
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
	defer cancel()
	logs := &startupLog{cancel: cancel}
	if err := run(ctx, cfg, slog.New(slog.NewJSONHandler(logs, nil))); err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSpace(logs.String()), "\n")
	var configured struct {
		Modelo, Reranker string
		StopWords        bool `json:"stopwords"`
		And              bool `json:"lexico_and_primero"`
	}
	if err := json.Unmarshal([]byte(lines[0]), &configured); err != nil || configured.Modelo != "bge-m3" || configured.Reranker != ranker.URL || !configured.StopWords || !configured.And {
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
	if err := json.Unmarshal([]byte(lines[1]), &record); err != nil || record.Salud.Estado != "degradado" || record.Salud.Reranker.URL != ranker.URL || record.Salud.Reranker.Disponible {
		t.Fatal(record, err)
	}
}
