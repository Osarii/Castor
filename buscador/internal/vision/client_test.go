package vision

import (
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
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

func TestExtractionPayloadAndNormalization(t *testing.T) {
	for _, tc := range []struct {
		name, text, want, keep string
		sin                    bool
	}{
		{"error", "npm ERR! ERESOLVE", "npm ERR! ERESOLVE", "30m", false},
		{"sin error", "SIN_ERROR", "", "-1", true},
		{"empty", " ", "", "1h", true},
		{"fences", "```text\nerror conexión\n```", "error conexión", "30m", false},
		{"fenced empty", "```\nSIN_ERROR\n```", "", "30m", true},
		{"long", strings.Repeat("á", 2100), strings.Repeat("á", 2000), "30m", false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			image := []byte("PRIVATE_IMAGE_BYTES")
			fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.Method != "POST" || r.URL.Path != "/api/chat" || r.Header.Get("Content-Type") != "application/json" {
					t.Error("wrong request")
				}
				var req struct {
					Model         string
					Stream, Think bool
					Keep          any `json:"keep_alive"`
					Options       struct {
						Temperature float64
						Predict     int `json:"num_predict"`
					}
					Messages []struct {
						Role, Content string
						Images        []string
					}
				}
				payload, err := io.ReadAll(r.Body)
				if err != nil {
					t.Error(err)
				}
				if err := json.Unmarshal(payload, &req); err != nil {
					t.Error(err)
				}
				var raw map[string]json.RawMessage
				json.Unmarshal(payload, &raw)
				for _, key := range []string{"think", "stream", "keep_alive", "model", "options", "messages"} {
					if _, ok := raw[key]; !ok {
						t.Error("missing payload field", key)
					}
				}
				if req.Model != DefaultModel || req.Stream || req.Think || req.Options.Temperature != 0 || req.Options.Predict != 1500 || len(req.Messages) != 1 || req.Messages[0].Role != "user" || req.Messages[0].Content != Prompt || !reflect.DeepEqual(req.Messages[0].Images, []string{base64.StdEncoding.EncodeToString(image)}) {
					t.Error("payload violates extraction contract")
				}
				if tc.keep == "-1" {
					if req.Keep != float64(-1) {
						t.Error("wrong keep_alive")
					}
				} else if req.Keep != tc.keep {
					t.Error("wrong keep_alive")
				}
				json.NewEncoder(w).Encode(map[string]any{"message": map[string]string{"content": tc.text}})
			}))
			defer fake.Close()
			client, err := New(fake.URL, DefaultModel, time.Second, tc.keep)
			if err != nil {
				t.Fatal(err)
			}
			result, err := client.Extraer(context.Background(), image)
			if err != nil || result.Texto != tc.want || result.SinError != tc.sin || result.Modelo != DefaultModel || result.DuracionMS < 0 {
				t.Fatal("wrong extraction", err)
			}
		})
	}
}
func TestPingErrorsTimeoutAndRedirect(t *testing.T) {
	for _, available := range []bool{true, false} {
		fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			if r.URL.Path != "/api/tags" || r.Method != "GET" {
				t.Error("wrong Ping")
			}
			model := "other"
			if available {
				model = DefaultModel
			}
			json.NewEncoder(w).Encode(map[string]any{"models": []any{map[string]string{"name": model}}})
		}))
		client, _ := New(fake.URL, DefaultModel, time.Second)
		err := client.Ping(context.Background())
		fake.Close()
		if (err == nil) != available {
			t.Fatal(err)
		}
	}
	for _, body := range []string{`{}`, `{"message":{"content":null}}`, `{"error":"SECRET token"}`, `not JSON`} {
		fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { fmt.Fprint(w, body) }))
		client, _ := New(fake.URL, DefaultModel, time.Second)
		_, err := client.Extraer(context.Background(), []byte("image"))
		fake.Close()
		if err == nil || strings.Contains(err.Error(), "SECRET") {
			t.Fatal(err)
		}
	}
	slow := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { io.Copy(io.Discard, r.Body); <-r.Context().Done() }))
	defer slow.Close()
	client, _ := New(slow.URL, DefaultModel, 20*time.Millisecond)
	if _, err := client.Extraer(context.Background(), []byte("image")); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatal(err)
	}
	var leaked atomic.Int32
	target := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { leaked.Add(1) }))
	defer target.Close()
	redirect := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, target.URL, 307) }))
	defer redirect.Close()
	client, _ = New(redirect.URL, DefaultModel, time.Second)
	if _, err := client.Extraer(context.Background(), []byte("image")); err == nil || leaked.Load() != 0 {
		t.Fatal("image redirect was followed")
	}
	for _, base := range []string{"", "file:///tmp", "http://u:p@localhost", "http://localhost/path", "http://localhost?x=1"} {
		if _, err := New(base, DefaultModel, time.Second); err == nil {
			t.Fatal("invalid base accepted")
		}
	}
}
