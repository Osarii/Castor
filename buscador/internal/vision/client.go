package vision

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"orchestor/buscador/internal/ollama"
	"regexp"
	"strings"
	"time"
)

const DefaultModel = "qwen2.5vl:7b"
const DefaultTimeout = 30 * time.Second
const Prompt = "Extract ONLY the error text visible in this screenshot (error codes and error messages), as plain text, one error per line, without explanations. Omit shell prompts and decorative UI text. If there is no error, answer exactly: SIN_ERROR"

var ErrNoDisponible = errors.New("visión no disponible")

type Resultado struct {
	Texto      string  `json:"texto"`
	SinError   bool    `json:"sin_error"`
	Modelo     string  `json:"modelo"`
	DuracionMS float64 `json:"duracion_ms"`
}
type Client struct {
	base, model string
	keepAlive   any
	http        *http.Client
}

func New(base, model string, timeout time.Duration, keepAlive ...string) (*Client, error) {
	if err := ollama.ValidarBase(base); err != nil {
		return nil, err
	}
	if strings.TrimSpace(model) == "" || timeout <= 0 {
		return nil, fmt.Errorf("modelo y timeout de visión deben ser válidos")
	}
	value := ollama.DefaultKeepAlive
	if len(keepAlive) > 0 {
		value = keepAlive[0]
	}
	keep, err := ollama.ParseKeepAlive(value)
	if err != nil {
		return nil, err
	}
	return &Client{base: base, model: model, keepAlive: keep, http: &http.Client{Timeout: timeout, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}}, nil
}
func (c *Client) request(ctx context.Context, method, path string, payload []byte) ([]byte, error) {
	req, err := http.NewRequestWithContext(ctx, method, c.base+path, bytes.NewReader(payload))
	if err != nil {
		return nil, ErrNoDisponible
	}
	if payload != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	resp, err := c.http.Do(req)
	if err != nil {
		if ctx.Err() != nil {
			return nil, ctx.Err()
		}
		var timeout net.Error
		if errors.As(err, &timeout) && timeout.Timeout() {
			return nil, context.DeadlineExceeded
		}
		return nil, ErrNoDisponible
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return nil, ErrNoDisponible
	}
	data, err := io.ReadAll(io.LimitReader(resp.Body, 1024*1024+1))
	if err != nil {
		if ctx.Err() != nil {
			return nil, ctx.Err()
		}
		var timeout net.Error
		if errors.As(err, &timeout) && timeout.Timeout() {
			return nil, context.DeadlineExceeded
		}
		return nil, ErrNoDisponible
	}
	if len(data) > 1024*1024 {
		return nil, ErrNoDisponible
	}
	return data, nil
}
func (c *Client) Ping(ctx context.Context) error {
	data, err := c.request(ctx, "GET", "/api/tags", nil)
	if err != nil {
		return err
	}
	var response struct {
		Models []struct {
			Name string `json:"name"`
		} `json:"models"`
	}
	if json.Unmarshal(data, &response) != nil {
		return ErrNoDisponible
	}
	for _, m := range response.Models {
		if m.Name == c.model || m.Name == c.model+":latest" {
			return nil
		}
	}
	return ErrNoDisponible
}

var fenceLine = regexp.MustCompile("(?m)^[ \t]*```[A-Za-z0-9_+-]*[ \t]*\r?$")

func (c *Client) Extraer(ctx context.Context, data []byte) (Resultado, error) {
	start := time.Now()
	result := Resultado{Modelo: c.model}
	payload, err := json.Marshal(map[string]any{"model": c.model, "stream": false, "think": false, "keep_alive": c.keepAlive, "options": map[string]any{"temperature": 0, "num_predict": 1500}, "messages": []any{map[string]any{"role": "user", "content": Prompt, "images": []string{base64.StdEncoding.EncodeToString(data)}}}})
	if err != nil {
		return result, ErrNoDisponible
	}
	response, err := c.request(ctx, "POST", "/api/chat", payload)
	if err != nil {
		return result, err
	}
	var out struct {
		Message struct {
			Content *string `json:"content"`
		} `json:"message"`
		Error string `json:"error"`
	}
	if json.Unmarshal(response, &out) != nil || out.Message.Content == nil || out.Error != "" {
		return result, ErrNoDisponible
	}
	text := strings.TrimSpace(strings.ReplaceAll(fenceLine.ReplaceAllString(*out.Message.Content, ""), "```", ""))
	if text == "SIN_ERROR" || text == "" {
		result.SinError = true
	} else {
		runes := []rune(text)
		result.Texto = string(runes[:min(2000, len(runes))])
	}
	result.DuracionMS = float64(time.Since(start)) / float64(time.Millisecond)
	return result, nil
}
