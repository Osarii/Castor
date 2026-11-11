package exporter

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	localdb "orchestor/buscador/internal/db"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"time"
)

const pageSize = 500
const schemaVersion = localdb.SchemaVersion

var forbidden = regexp.MustCompile(`(?i)\b(INSERT|UPDATE|DELETE|ALTER|DROP|CREATE|TRUNCATE|GRANT)\b`)
var selectStart = regexp.MustCompile(`(?i)^SELECT\b`)
var queries = map[string]string{
	"casos":      `SELECT fingerprint, tool, error_class, error_code, message_normalized, example_sanitized, first_seen_at, last_seen_at, seen_count, provenance, review_status, embedding_text, embedding, created_at FROM error_cases ORDER BY fingerprint LIMIT 500 OFFSET %d`,
	"soluciones": `SELECT id, fingerprint, summary_sanitized, modules, run_id, confirmations, failures, origin, locally_reviewed, verified_by_runtime, created_at, updated_at FROM error_solutions ORDER BY id LIMIT 500 OFFSET %d`,
	"fuentes":    `SELECT id, fingerprint, url, title, excerpt, source_type, retrieved_at, verified FROM error_sources ORDER BY id LIMIT 500 OFFSET %d`,
}
var countQueries = map[string]string{"casos": "SELECT count(*) FROM error_cases", "soluciones": "SELECT count(*) FROM error_solutions", "fuentes": "SELECT count(*) FROM error_sources"}
var columns = map[string][]string{
	"casos":      {"fingerprint", "tool", "error_class", "error_code", "message_normalized", "example_sanitized", "first_seen_at", "last_seen_at", "seen_count", "provenance", "review_status", "embedding_text", "embedding", "created_at"},
	"soluciones": {"id", "fingerprint", "summary_sanitized", "modules", "run_id", "confirmations", "failures", "origin", "locally_reviewed", "verified_by_runtime", "created_at", "updated_at"},
	"fuentes":    {"id", "fingerprint", "url", "title", "excerpt", "source_type", "retrieved_at", "verified"},
}

func ValidateSQL(q string) error {
	s := strings.TrimSpace(q)
	if !selectStart.MatchString(s) {
		return errors.New("consulta rechazada: debe comenzar con SELECT")
	}
	if forbidden.MatchString(s) {
		return errors.New("consulta rechazada: contiene palabra prohibida")
	}
	if i := strings.IndexByte(s, ';'); i >= 0 && strings.TrimSpace(s[i+1:]) != "" {
		return errors.New("consulta rechazada: múltiples sentencias")
	}
	return nil
}
func ParseRows(text string) ([]map[string]any, error) {
	var outer struct {
		Result string `json:"result"`
	}
	if json.Unmarshal([]byte(text), &outer) == nil && outer.Result != "" {
		text = outer.Result
	}
	start := strings.IndexByte(text, '[')
	if start < 0 {
		return nil, fmt.Errorf("respuesta MCP sin arreglo JSON")
	}
	dec := json.NewDecoder(strings.NewReader(text[start:]))
	var rows []map[string]any
	if err := dec.Decode(&rows); err != nil {
		return nil, fmt.Errorf("respuesta MCP con JSON inválido")
	}
	return rows, nil
}

type Caller interface {
	Call(context.Context, string) (string, error)
}
type Options struct {
	Output string
	Force  bool
}

func Export(ctx context.Context, caller Caller, opt Options) error {
	if _, err := os.Stat(opt.Output); err == nil && !opt.Force {
		return fmt.Errorf("el destino ya existe (use -forzar para reemplazarlo)")
	} else if err != nil && !os.IsNotExist(err) {
		return fmt.Errorf("comprobar destino: %w", err)
	}
	tmp, err := os.CreateTemp(filepath.Dir(opt.Output), ".castor-export-*.db")
	if err != nil {
		return fmt.Errorf("crear temporal: %w", err)
	}
	tmpPath := tmp.Name()
	tmp.Close()
	os.Remove(tmpPath)
	defer os.Remove(tmpPath)
	local, err := localdb.Abrir(tmpPath)
	if err != nil {
		return err
	}
	counts := map[string]int{}
	for _, table := range []string{"casos", "soluciones", "fuentes"} {
		offset := 0
		for {
			q := fmt.Sprintf(queries[table], offset)
			if err = ValidateSQL(q); err != nil {
				local.Close()
				return err
			}
			body, e := caller.Call(ctx, q)
			if e != nil {
				local.Close()
				return e
			}
			rows, e := ParseRows(body)
			if e != nil {
				local.Close()
				return e
			}
			if err = insertRows(local, table, rows); err != nil {
				local.Close()
				return fmt.Errorf("insertar %s localmente: %w", table, err)
			}
			counts[table] += len(rows)
			if len(rows) < pageSize {
				break
			}
			offset += pageSize
		}
		q := countQueries[table]
		if err = ValidateSQL(q); err != nil {
			local.Close()
			return err
		}
		body, e := caller.Call(ctx, q)
		if e != nil {
			local.Close()
			return e
		}
		rows, e := ParseRows(body)
		if e != nil {
			local.Close()
			return e
		}
		if len(rows) != 1 {
			local.Close()
			return fmt.Errorf("conteo remoto inválido para %s", table)
		}
		remote, ok := number(rows[0]["count"])
		if !ok || remote != counts[table] {
			local.Close()
			return fmt.Errorf("conteo distinto en %s: remoto=%v, local=%d", table, rows[0]["count"], counts[table])
		}
	}
	if _, err = local.Exec(`INSERT INTO exportacion(fecha_utc,conteos_json,version_esquema) VALUES(?,?,?)`, time.Now().UTC().Format(time.RFC3339Nano), jsonString(counts), schemaVersion); err != nil {
		local.Close()
		return err
	}
	if err = local.Close(); err != nil {
		return err
	}
	if err = os.Rename(tmpPath, opt.Output); err != nil {
		return fmt.Errorf("publicar base exportada: %w", err)
	}
	return nil
}
func insertRows(db *sql.DB, table string, rows []map[string]any) error {
	cols := columns[table]
	marks := strings.TrimRight(strings.Repeat("?,", len(cols)), ",")
	stmt, err := db.Prepare(`INSERT INTO ` + table + ` (` + strings.Join(cols, ",") + `) VALUES (` + marks + `)`)
	if err != nil {
		return err
	}
	defer stmt.Close()
	for _, row := range rows {
		values := make([]any, len(cols))
		for i, c := range cols {
			v := row[c]
			if (c == "modules" || c == "provenance") && v != nil {
				if _, isString := v.(string); !isString {
					v = jsonString(v)
				}
			}
			values[i] = v
		}
		if _, err = stmt.Exec(values...); err != nil {
			return err
		}
	}
	return nil
}
func jsonString(v any) string { b, _ := json.Marshal(v); return string(b) }
func number(v any) (int, bool) {
	switch n := v.(type) {
	case float64:
		return int(n), n == float64(int(n))
	case json.Number:
		i, e := n.Int64()
		return int(i), e == nil
	case int:
		return n, true
	}
	return 0, false
}

type Client struct {
	URL, Authorization string
	HTTP               *http.Client
	session            string
	initialized        bool
	id                 int
}

func (c *Client) Call(ctx context.Context, query string) (string, error) {
	if c.HTTP == nil {
		c.HTTP = &http.Client{Timeout: 60 * time.Second}
	}
	if !c.initialized {
		if _, e := c.rpc(ctx, "initialize", map[string]any{"protocolVersion": "2024-11-05", "capabilities": map[string]any{}, "clientInfo": map[string]string{"name": "castor-buscador-exporter", "version": "1.0"}}); e != nil {
			return "", e
		}
		if e := c.notify(ctx, "notifications/initialized", map[string]any{}); e != nil {
			return "", e
		}
		c.initialized = true
	}
	return c.rpc(ctx, "tools/call", map[string]any{"name": "execute_sql", "arguments": map[string]string{"query": query}})
}
func (c *Client) rpc(ctx context.Context, method string, params any) (string, error) {
	c.id++
	payload, _ := json.Marshal(map[string]any{"jsonrpc": "2.0", "id": c.id, "method": method, "params": params})
	body, headers, e := c.post(ctx, payload)
	if e != nil {
		return "", e
	}
	if sid := headers.Get("mcp-session-id"); sid != "" {
		c.session = sid
	}
	var r struct {
		Result struct {
			IsError bool `json:"isError"`
			Content []struct {
				Text string `json:"text"`
			} `json:"content"`
		} `json:"result"`
		Error *struct {
			Message string `json:"message"`
		} `json:"error"`
	}
	if json.Unmarshal(body, &r) != nil {
		return "", fmt.Errorf("respuesta MCP inválida")
	}
	if r.Result.IsError {
		return "", fmt.Errorf("MCP: la consulta devolvió un error")
	}
	if r.Error != nil {
		return "", fmt.Errorf("MCP rechazó la solicitud")
	}
	if len(r.Result.Content) > 0 {
		return r.Result.Content[0].Text, nil
	}
	return string(body), nil
}
func (c *Client) notify(ctx context.Context, method string, params any) error {
	payload, _ := json.Marshal(map[string]any{"jsonrpc": "2.0", "method": method, "params": params})
	_, _, e := c.post(ctx, payload)
	return e
}
func (c *Client) post(ctx context.Context, payload []byte) ([]byte, http.Header, error) {
	req, e := http.NewRequestWithContext(ctx, http.MethodPost, c.URL, bytes.NewReader(payload))
	if e != nil {
		return nil, nil, fmt.Errorf("preparar solicitud MCP")
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Accept", "application/json, text/event-stream")
	req.Header.Set("Authorization", c.Authorization)
	if c.session != "" {
		req.Header.Set("mcp-session-id", c.session)
	}
	resp, e := c.HTTP.Do(req)
	if e != nil {
		return nil, nil, fmt.Errorf("conexión MCP fallida")
	}
	defer resp.Body.Close()
	b, e := io.ReadAll(resp.Body)
	if e != nil {
		return nil, nil, fmt.Errorf("leer respuesta MCP")
	}
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return nil, nil, fmt.Errorf("MCP respondió HTTP %d", resp.StatusCode)
	}
	if bytes.Contains(b, []byte("data:")) {
		for _, line := range bytes.Split(b, []byte("\n")) {
			line = bytes.TrimSpace(line)
			if bytes.HasPrefix(line, []byte("data:")) {
				return bytes.TrimSpace(bytes.TrimPrefix(line, []byte("data:"))), resp.Header, nil
			}
		}
	}
	return b, resp.Header, nil
}
