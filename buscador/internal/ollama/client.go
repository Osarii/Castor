package ollama

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"net/http"
	"net/url"
	"orchestor/buscador/internal/modelos"
	"strings"
	"time"
)

const (
	DefaultBase    = "http://127.0.0.1:11434"
	DefaultModel   = "nomic-embed-text"
	DefaultTimeout = 60 * time.Second
	Dimension      = 768
)

var ErrModeloNoDescargado = errors.New("modelo no descargado")

type Client struct {
	base, model string
	perfil      modelos.Perfil
	http        *http.Client
	retryDelay  time.Duration
}

func New(base, model string, timeout time.Duration) (*Client, error) {
	u, err := url.Parse(base)
	if err != nil || u == nil || (u.Scheme != "http" && u.Scheme != "https") || u.Hostname() == "" ||
		u.User != nil || u.Path != "" || u.RawPath != "" || u.RawQuery != "" || u.ForceQuery || u.Fragment != "" || strings.Contains(base, "#") {
		return nil, fmt.Errorf("URL de Ollama inválida: use http:// o https:// con host, sin credenciales, ruta ni query")
	}
	if strings.TrimSpace(model) == "" || timeout <= 0 {
		return nil, fmt.Errorf("modelo y timeout de Ollama deben ser válidos")
	}
	perfil, ok := modelos.Obtener(model)
	if !ok {
		return nil, fmt.Errorf("perfil de embeddings desconocido")
	}
	return &Client{base: base, model: model, perfil: perfil, retryDelay: 250 * time.Millisecond,
		http: &http.Client{Timeout: timeout, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}}, nil
}

func (c *Client) Model() string { return c.model }

func (c *Client) Ping(ctx context.Context) error {
	body, err := c.request(ctx, http.MethodGet, "/api/tags", nil)
	if err != nil {
		return err
	}
	var result struct {
		Models []struct {
			Name string `json:"name"`
		} `json:"models"`
	}
	if json.Unmarshal(body, &result) != nil {
		return fmt.Errorf("Ollama: respuesta de modelos inválida")
	}
	for _, model := range result.Models {
		if model.Name == c.model || model.Name == c.model+":latest" {
			return nil
		}
	}
	return fmt.Errorf("%w; corra `ollama pull %s`", ErrModeloNoDescargado, c.model)
}

func (c *Client) EmbedDocuments(ctx context.Context, texts []string) ([][]float32, error) {
	input := make([]string, len(texts))
	for i, text := range texts {
		input[i] = c.perfil.PrefijoDocumento + text
	}
	return c.embed(ctx, input)
}

func (c *Client) EmbedQuery(ctx context.Context, text string) ([]float32, error) {
	vectors, err := c.embed(ctx, []string{c.perfil.PrefijoConsulta + text})
	if err != nil {
		return nil, err
	}
	return vectors[0], nil
}

func (c *Client) embed(ctx context.Context, input []string) ([][]float32, error) {
	if len(input) == 0 {
		return [][]float32{}, nil
	}
	payload, err := json.Marshal(map[string]any{"model": c.model, "input": input, "truncate": true})
	if err != nil {
		return nil, fmt.Errorf("Ollama: preparar lote")
	}
	body, err := c.request(ctx, http.MethodPost, "/api/embed", payload)
	if err != nil {
		return nil, err
	}
	// Pointers distinguish JSON null from a numeric zero.
	var result struct {
		Embeddings [][]*float32 `json:"embeddings"`
	}
	if json.Unmarshal(body, &result) != nil {
		return nil, fmt.Errorf("Ollama: respuesta de embeddings inválida")
	}
	if len(result.Embeddings) != len(input) {
		return nil, fmt.Errorf("Ollama: cantidad de vectores distinta a la cantidad de textos")
	}
	vectors := make([][]float32, len(input))
	for i, vector := range result.Embeddings {
		if len(vector) != c.perfil.Dimension {
			return nil, fmt.Errorf("Ollama: dimensión del vector distinta de %d", c.perfil.Dimension)
		}
		vectors[i] = make([]float32, c.perfil.Dimension)
		nonzero := false
		for j, number := range vector {
			if number == nil || math.IsNaN(float64(*number)) || math.IsInf(float64(*number), 0) {
				return nil, fmt.Errorf("Ollama: vector con valor no numérico o no finito")
			}
			vectors[i][j] = *number
			nonzero = nonzero || *number != 0
		}
		if !nonzero {
			return nil, fmt.Errorf("Ollama: vector de ceros")
		}
	}
	return vectors, nil
}

func (c *Client) request(ctx context.Context, method, path string, payload []byte) ([]byte, error) {
	var last error
	for attempt := 0; attempt <= 3; attempt++ {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		req, err := http.NewRequestWithContext(ctx, method, c.base+path, bytes.NewReader(payload))
		if err != nil {
			return nil, fmt.Errorf("Ollama: preparar solicitud")
		}
		if payload != nil {
			req.Header.Set("Content-Type", "application/json")
		}
		resp, err := c.http.Do(req)
		if err != nil {
			last = fmt.Errorf("Ollama: error de red")
		} else {
			body, readErr := io.ReadAll(resp.Body)
			resp.Body.Close()
			switch {
			case resp.StatusCode >= 500 && resp.StatusCode <= 599:
				last = fmt.Errorf("Ollama: HTTP %d", resp.StatusCode)
			case resp.StatusCode < 200 || resp.StatusCode >= 300:
				return nil, fmt.Errorf("Ollama: HTTP %d", resp.StatusCode)
			case readErr != nil:
				last = fmt.Errorf("Ollama: error al leer respuesta")
			default:
				return body, nil
			}
		}
		if attempt == 3 {
			break
		}
		timer := time.NewTimer(c.retryDelay << attempt)
		select {
		case <-ctx.Done():
			timer.Stop()
			return nil, ctx.Err()
		case <-timer.C:
		}
	}
	return nil, last
}
