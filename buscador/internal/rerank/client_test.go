package rerank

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

func TestURLs(t *testing.T) {
	for _, u := range []string{"", "file:///tmp/a", "http://u:p@localhost", "http://localhost/other", "http://localhost/v1/rerank?x=1", "http://localhost#x", "http://localhost?", "http://localhost#"} {
		if _, err := New(u, time.Second); err == nil {
			t.Error("bad URL accepted", u)
		}
	}
	for _, u := range []string{DefaultURL, "https://rerank.invalid", "http://127.0.0.1:11435"} {
		if _, err := New(u, time.Second); err != nil {
			t.Error(err)
		}
	}
	if _, err := New(DefaultURL, 0); err == nil {
		t.Fatal("timeout accepted")
	}
}
func TestScoresAndPayload(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != "POST" || r.URL.Path != "/v1/rerank" || r.Header.Get("Content-Type") != "application/json" {
			t.Error("wrong request")
		}
		var input struct {
			Query     string
			Documents []string
		}
		if err := json.NewDecoder(r.Body).Decode(&input); err != nil {
			t.Error(err)
		}
		if input.Query != "consulta" || !reflect.DeepEqual(input.Documents, []string{"uno", "dos"}) {
			t.Error(input)
		}
		fmt.Fprint(w, `{"results":[{"index":1,"relevance_score":-2},{"index":0,"relevance_score":-10}]}`)
	}))
	defer server.Close()
	c, err := New(server.URL, time.Second)
	if err != nil {
		t.Fatal(err)
	}
	scores, err := c.Rerank(context.Background(), "consulta", []string{"uno", "dos"})
	if err != nil || !reflect.DeepEqual(scores, []float64{-10, -2}) {
		t.Fatal(scores, err)
	}
}
func TestMalformedAndNoRetries(t *testing.T) {
	for _, body := range []string{`{}`, `{"results":[]}`, `{"results":[{"index":0,"relevance_score":null}]}`, `{"results":[{"relevance_score":1}]}`, `{"results":[{"index":9,"relevance_score":1}]}`, `{"results":[{"index":0,"relevance_score":NaN}]}`, `{"results":[{"index":0,"relevance_score":1e400}]}`, `{"results":[{"index":0,"relevance_score":1},{"index":0,"relevance_score":2}]}`} {
		t.Run(body, func(t *testing.T) {
			var calls atomic.Int32
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { calls.Add(1); fmt.Fprint(w, body) }))
			defer server.Close()
			c, _ := New(server.URL, time.Second)
			docs := []string{"one"}
			if strings.Count(body, "relevance_score") == 2 {
				docs = append(docs, "two")
			}
			if _, err := c.Rerank(context.Background(), "x", docs); err == nil || calls.Load() != 1 {
				t.Fatal(err, calls.Load())
			}
		})
	}
	for _, code := range []int{400, 503} {
		var calls atomic.Int32
		server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { calls.Add(1); http.Error(w, "secret", code) }))
		c, _ := New(server.URL, time.Second)
		_, err := c.Rerank(context.Background(), "q", []string{"a"})
		server.Close()
		if err == nil || calls.Load() != 1 || strings.Contains(err.Error(), "secret") {
			t.Fatal(err, calls.Load())
		}
	}
}
func TestRedirectAndTimeout(t *testing.T) {
	var leaked atomic.Int32
	target := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { leaked.Add(1) }))
	defer target.Close()
	redirect := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, target.URL, 307) }))
	defer redirect.Close()
	c, _ := New(redirect.URL, time.Second)
	if _, err := c.Rerank(context.Background(), "sensitive", []string{"doc"}); err == nil || leaked.Load() != 0 {
		t.Fatal("redirect followed", err)
	}
	slow := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { io.Copy(io.Discard, r.Body); <-r.Context().Done() }))
	defer slow.Close()
	c, _ = New(slow.URL, 20*time.Millisecond)
	start := time.Now()
	if _, err := c.Rerank(context.Background(), "x", []string{"a"}); err == nil || time.Since(start) > time.Second {
		t.Fatal("timeout failed", err)
	}
}
