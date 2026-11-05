package rerank

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"net"
	"net/http"
	"net/url"
	"strings"
	"time"
)

const DefaultURL = "http://127.0.0.1:11435/v1/rerank"
const DefaultTimeout = 3 * time.Second

// Se expone sólo la clasificación; nunca el cuerpo potencialmente sensible.
var ErrDemasiadoLargo = errors.New("reranker: entrada demasiado larga")

type Client struct {
	endpoint string
	http     *http.Client
}

func New(endpoint string, timeout time.Duration) (*Client, error) {
	u, err := url.Parse(endpoint)
	if err != nil || u == nil || (u.Scheme != "http" && u.Scheme != "https") || u.Hostname() == "" || u.User != nil || u.RawQuery != "" || u.ForceQuery || u.Fragment != "" || strings.Contains(endpoint, "#") || u.RawPath != "" || (u.Path != "" && u.Path != "/v1/rerank") || timeout <= 0 {
		return nil, fmt.Errorf("URL o timeout del reranker inválidos; use http(s)://host[:puerto]/v1/rerank sin credenciales ni query")
	}
	if u.Path == "" {
		u.Path = "/v1/rerank"
	}
	return &Client{endpoint: u.String(), http: &http.Client{Timeout: timeout, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}}, nil
}
func (c *Client) Rerank(ctx context.Context, query string, docs []string) ([]float64, error) {
	if len(docs) == 0 {
		return []float64{}, nil
	}
	payload, err := json.Marshal(map[string]any{"query": query, "documents": docs})
	if err != nil {
		return nil, fmt.Errorf("reranker: preparar solicitud")
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.endpoint, bytes.NewReader(payload))
	if err != nil {
		return nil, fmt.Errorf("reranker: preparar solicitud")
	}
	req.Header.Set("Content-Type", "application/json")
	resp, err := c.http.Do(req)
	if err != nil {
		if ctx.Err() != nil {
			return nil, ctx.Err()
		}
		var timeout net.Error
		if errors.As(err, &timeout) && timeout.Timeout() {
			return nil, context.DeadlineExceeded
		}
		return nil, fmt.Errorf("reranker: error de red")
	}
	defer resp.Body.Close()
	data, err := io.ReadAll(io.LimitReader(resp.Body, 4*1024*1024+1))
	if err != nil || len(data) > 4*1024*1024 {
		return nil, fmt.Errorf("reranker: respuesta inválida")
	}
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		if resp.StatusCode == 500 && strings.Contains(strings.ToLower(string(data)), "too large") {
			return nil, ErrDemasiadoLargo
		}
		return nil, fmt.Errorf("reranker: HTTP %d", resp.StatusCode)
	}
	var out struct {
		Results []struct {
			Index *int     `json:"index"`
			Score *float64 `json:"relevance_score"`
		} `json:"results"`
	}
	if json.Unmarshal(data, &out) != nil || len(out.Results) != len(docs) {
		return nil, fmt.Errorf("reranker: respuesta inválida")
	}
	scores := make([]float64, len(docs))
	seen := make([]bool, len(docs))
	for _, r := range out.Results {
		if r.Index == nil || r.Score == nil || *r.Index < 0 || *r.Index >= len(docs) || seen[*r.Index] || math.IsNaN(*r.Score) || math.IsInf(*r.Score, 0) {
			return nil, fmt.Errorf("reranker: índices o puntajes inválidos")
		}
		seen[*r.Index] = true
		scores[*r.Index] = *r.Score
	}
	return scores, nil
}
func (c *Client) Ping(ctx context.Context) error {
	_, err := c.Rerank(ctx, "availability", []string{"availability"})
	return err
}
