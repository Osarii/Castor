package ollama

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"reflect"
	"strings"
	"sync/atomic"
	"testing"
	"time"
)

func vector() []float32 {
	v := make([]float32, Dimension)
	v[0] = 1
	return v
}

func TestBaseURL(t *testing.T) {
	for _, base := range []string{"", "file:///tmp/ollama", "http://user:password@localhost:11434", "http://localhost:11434/path", "http://localhost:11434/", "http://localhost:11434?query=1", "http://localhost:11434?", "http://localhost:11434#fragment"} {
		if _, err := New(base, DefaultModel, DefaultTimeout); err == nil {
			t.Errorf("accepted invalid base %q", base)
		}
	}
	for _, base := range []string{DefaultBase, "https://ollama.example.invalid", "http://192.168.1.50:11434"} {
		if _, err := New(base, DefaultModel, DefaultTimeout); err != nil {
			t.Errorf("rejected valid base %q: %v", base, err)
		}
	}
	for _, timeout := range []time.Duration{0, -time.Second} {
		if _, err := New(DefaultBase, DefaultModel, timeout); err == nil {
			t.Error("accepted invalid timeout")
		}
	}
}

func TestPrefixesAndPing(t *testing.T) {
	var inputs [][]string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/api/tags" && r.Method == http.MethodGet {
			fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text:latest"}]}`)
			return
		}
		if r.URL.Path != "/api/embed" || r.Method != http.MethodPost {
			t.Errorf("unexpected request: %s %s", r.Method, r.URL.Path)
			http.Error(w, "not implemented", 501)
			return
		}
		var req struct {
			Model    string
			Input    []string
			Truncate bool
		}
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
		}
		if req.Model != DefaultModel || !req.Truncate {
			t.Error("wrong model or missing truncate")
		}
		inputs = append(inputs, req.Input)
		vectors := make([][]float32, len(req.Input))
		for i := range vectors {
			vectors[i] = vector()
		}
		_ = json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
	}))
	defer server.Close()
	client, err := New(server.URL, DefaultModel, DefaultTimeout)
	if err != nil {
		t.Fatal(err)
	}
	if err := client.Ping(context.Background()); err != nil {
		t.Fatal(err)
	}
	text := "  Conexión ] \"rápida\"\n"
	if _, err := client.EmbedDocuments(context.Background(), []string{text, "otro"}); err != nil {
		t.Fatal(err)
	}
	if _, err := client.EmbedQuery(context.Background(), text); err != nil {
		t.Fatal(err)
	}
	want := [][]string{{"search_document: " + text, "search_document: otro"}, {"search_query: " + text}}
	if !reflect.DeepEqual(inputs, want) {
		t.Fatalf("inputs=%q, want %q", inputs, want)
	}
}

func TestRetries(t *testing.T) {
	for _, tc := range []struct {
		name                    string
		status, failures, calls int
		network, wantError      bool
	}{
		{name: "two503", status: 503, failures: 2, calls: 3},
		{name: "four503", status: 503, failures: 10, calls: 4, wantError: true},
		{name: "400", status: 400, failures: 10, calls: 1, wantError: true},
		{name: "network", failures: 2, calls: 3, network: true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var calls atomic.Int32
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				n := int(calls.Add(1))
				if n <= tc.failures {
					if tc.network {
						conn, _, err := w.(http.Hijacker).Hijack()
						if err != nil {
							t.Error(err)
							return
						}
						conn.Close()
					} else {
						http.Error(w, "fixture", tc.status)
					}
					return
				}
				_ = json.NewEncoder(w).Encode(map[string]any{"embeddings": [][]float32{vector()}})
			}))
			defer server.Close()
			client, err := New(server.URL, DefaultModel, time.Second)
			if err != nil {
				t.Fatal(err)
			}
			client.retryDelay = time.Millisecond
			_, err = client.EmbedQuery(context.Background(), "test")
			if (err != nil) != tc.wantError || int(calls.Load()) != tc.calls {
				t.Fatalf("err=%v calls=%d, want error=%v calls=%d", err, calls.Load(), tc.wantError, tc.calls)
			}
		})
	}
}

func TestTimeoutAndCanceledRequest(t *testing.T) {
	var calls atomic.Int32
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		calls.Add(1)
		io.Copy(io.Discard, r.Body)
		<-r.Context().Done()
	}))
	defer server.Close()
	client, err := New(server.URL, DefaultModel, 20*time.Millisecond)
	if err != nil {
		t.Fatal(err)
	}
	client.retryDelay = time.Millisecond
	if _, err := client.EmbedQuery(context.Background(), "test"); err == nil {
		t.Fatal("timeout accepted")
	}
	if calls.Load() != 4 {
		t.Fatalf("timeout attempts=%d", calls.Load())
	}
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if _, err := client.EmbedQuery(ctx, "test"); err == nil {
		t.Fatal("canceled context accepted")
	}
	if calls.Load() != 4 {
		t.Fatal("request sent after cancellation")
	}
}

func TestPingMissingModel(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprint(w, `{"models":[{"name":"another-model:latest"}]}`)
	}))
	defer server.Close()
	client, err := New(server.URL, DefaultModel, time.Second)
	if err != nil {
		t.Fatal(err)
	}
	if err := client.Ping(context.Background()); err == nil || !strings.Contains(err.Error(), "ollama pull nomic-embed-text") {
		t.Fatalf("missing pull guidance: %v", err)
	}
}

func TestEmbeddingCountMismatch(t *testing.T) {
	for _, count := range []int{1, 3} {
		t.Run(fmt.Sprint(count), func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				vectors := make([][]float32, count)
				for i := range vectors {
					vectors[i] = vector()
				}
				_ = json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
			}))
			defer server.Close()
			client, err := New(server.URL, DefaultModel, time.Second)
			if err != nil {
				t.Fatal(err)
			}
			if vectors, err := client.EmbedDocuments(context.Background(), []string{"first", "second"}); err == nil || vectors != nil {
				t.Fatalf("count=%d: vectors returned or missing error: %v", count, err)
			}
		})
	}
}

func TestBGEProfileWithoutPrefixes(t *testing.T) {
	var inputs [][]string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		var req struct {
			Model string
			Input []string
		}
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
		}
		if req.Model != "bge-m3" {
			t.Error("wrong model")
		}
		inputs = append(inputs, req.Input)
		vectors := make([][]float32, len(req.Input))
		for i := range vectors {
			vectors[i] = make([]float32, 1024)
			vectors[i][0] = 1
		}
		json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
	}))
	defer server.Close()
	client, err := New(server.URL, "bge-m3", time.Second)
	if err != nil {
		t.Fatal(err)
	}
	text := "  conexión á ] "
	if _, err := client.EmbedDocuments(context.Background(), []string{text}); err != nil {
		t.Fatal(err)
	}
	v, err := client.EmbedQuery(context.Background(), text)
	if err != nil || len(v) != 1024 {
		t.Fatal(len(v), err)
	}
	if !reflect.DeepEqual(inputs, [][]string{{text}, {text}}) {
		t.Fatalf("unexpected prefixes or text normalization: %q", inputs)
	}
	if _, err := New(server.URL, "unknown", time.Second); err == nil {
		t.Fatal("unknown profile accepted")
	}
}

func TestKeepAlivePayloadAndValidation(t *testing.T) {
	for _, value := range []string{"30m", "1h30m", "0", "-1"} {
		t.Run(value, func(t *testing.T) {
			fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				var req map[string]any
				json.NewDecoder(r.Body).Decode(&req)
				want := any(value)
				if value == "-1" {
					want = float64(-1)
				}
				if req["keep_alive"] != want {
					t.Error("wrong keep_alive")
				}
				json.NewEncoder(w).Encode(map[string]any{"embeddings": [][]float32{vector()}})
			}))
			defer fake.Close()
			client, err := New(fake.URL, DefaultModel, time.Second, value)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := client.EmbedQuery(context.Background(), "warmup"); err != nil {
				t.Fatal(err)
			}
		})
	}
	for _, value := range []string{"", "bad", "30", "forever"} {
		if _, err := New(DefaultBase, DefaultModel, time.Second, value); err == nil {
			t.Fatal("invalid keep_alive accepted")
		}
	}
}
