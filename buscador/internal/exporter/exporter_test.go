package exporter

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"

	localdb "orchestor/buscador/internal/db"
)

func TestValidateSQL(t *testing.T) {
	for _, q := range queries {
		if err := ValidateSQL(fmt.Sprintf(q, 0)); err != nil {
			t.Errorf("query rejected: %v", err)
		}
	}
	for _, q := range countQueries {
		if err := ValidateSQL(q); err != nil {
			t.Errorf("count rejected: %v", err)
		}
	}
	for _, word := range []string{"INSERT", "UPDATE", "DELETE", "ALTER", "DROP", "CREATE", "TRUNCATE", "GRANT"} {
		if err := ValidateSQL("SELECT " + word + " FROM x"); err == nil {
			t.Errorf("accepted %s", word)
		}
	}
	for _, q := range []string{"SELECT 1; DELETE FROM x", "SELECT 1; SELECT 2"} {
		if err := ValidateSQL(q); err == nil {
			t.Errorf("accepted intermediate semicolon: %s", q)
		}
	}
	if err := ValidateSQL("SELECT 1;"); err != nil {
		t.Fatalf("rejected trailing semicolon: %v", err)
	}
}

func TestParseRows(t *testing.T) {
	for _, fixture := range []string{
		`[{"a":1}]`,
		`<untrusted-data-123>[{"a":1}]</untrusted-data-123>`,
		`{"result":"<untrusted-data-x>[{\"a\":1}]</untrusted-data-x>"}`,
	} {
		rows, err := ParseRows(fixture)
		if err != nil || len(rows) != 1 {
			t.Fatalf("fixture %q: rows=%v err=%v", fixture, rows, err)
		}
	}
	if _, err := ParseRows("database error"); err == nil {
		t.Fatal("accepted error text")
	}
}

const fixtureDate = "2026-11-04T12:30:45Z"
const fixtureMessage = `Conexión inválida: "]", petición "rápida"`

func fixtureRows(table string) []map[string]any {
	rows := make([]map[string]any, 0, 10)
	for i := 0; i < 10; i++ {
		fp := fmt.Sprintf("fp%d", i)
		switch table {
		case "casos":
			message := fmt.Sprintf("Fallo secundario %d", i)
			if i == 0 {
				message = fixtureMessage
			}
			rows = append(rows, map[string]any{
				"fingerprint": fp, "tool": "go", "error_class": "NetworkError", "error_code": "E1",
				"message_normalized": message, "example_sanitized": `falló "]" con "tildes": áéíóú`,
				"first_seen_at": fixtureDate, "last_seen_at": fixtureDate, "seen_count": 2,
				"provenance": "osint_gemini", "review_status": "reviewed",
				"embedding_text": "petición fallida", "embedding": nil, "created_at": fixtureDate,
			})
		case "soluciones":
			rows = append(rows, map[string]any{
				"id": fmt.Sprintf("s%d", i), "fingerprint": fp, "summary_sanitized": `Revisar "conexión" y "]"`,
				"modules": []any{"http", "conexión"}, "run_id": "run-fixture", "confirmations": 3, "failures": 0,
				"origin": "osint", "locally_reviewed": true, "verified_by_runtime": false,
				"created_at": fixtureDate, "updated_at": fixtureDate,
			})
		case "fuentes":
			rows = append(rows, map[string]any{
				"id": fmt.Sprintf("f%d", i), "fingerprint": fp, "url": "https://example.invalid/error",
				"title": "Documentación", "excerpt": `Texto "]" con "comillas" y tildes: conexión`,
				"source_type": "documentation", "retrieved_at": fixtureDate, "verified": i%2 == 0,
			})
		default:
			panic("unknown fixture table")
		}
	}
	return rows
}

type fakeCaller struct {
	mismatch bool
	calls    int
}

func (f *fakeCaller) Call(_ context.Context, q string) (string, error) {
	f.calls++
	var rows []map[string]any
	switch {
	case strings.Contains(q, "count(*)"):
		n := 10
		if f.mismatch && strings.Contains(q, "error_solutions") {
			n = 9
		}
		rows = []map[string]any{{"count": n}}
	case strings.Contains(q, "FROM error_cases"):
		rows = fixtureRows("casos")
	case strings.Contains(q, "FROM error_solutions"):
		rows = fixtureRows("soluciones")
	case strings.Contains(q, "FROM error_sources"):
		rows = fixtureRows("fuentes")
	default:
		return "", fmt.Errorf("unexpected fixture query")
	}
	return "<untrusted-data-fixture>" + jsonString(rows) + "</untrusted-data-fixture>", nil
}

func fakeMCP(t *testing.T, fake *fakeCaller, authorization, failure string) *httptest.Server {
	t.Helper()
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != authorization {
			t.Error("authorization header not passed")
		}
		var req struct {
			ID     int    `json:"id"`
			Method string `json:"method"`
			Params struct {
				Name      string `json:"name"`
				Arguments struct {
					Query string `json:"query"`
				} `json:"arguments"`
			} `json:"params"`
		}
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
			http.Error(w, "bad request", http.StatusBadRequest)
			return
		}
		switch req.Method {
		case "notifications/initialized":
			w.WriteHeader(http.StatusAccepted)
			return
		case "initialize":
			_ = json.NewEncoder(w).Encode(map[string]any{"jsonrpc": "2.0", "id": req.ID, "result": map[string]any{
				"protocolVersion": "2024-11-05", "capabilities": map[string]any{},
				"serverInfo": map[string]string{"name": "fake", "version": "1"},
			}})
			return
		case "tools/call":
			if req.Params.Name != "execute_sql" {
				t.Error("unexpected MCP tool")
			}
			if err := ValidateSQL(req.Params.Arguments.Query); err != nil {
				t.Error(err)
			}
		default:
			t.Error("unexpected MCP method")
			http.Error(w, "bad method", http.StatusBadRequest)
			return
		}
		if failure == "http500" {
			http.Error(w, "Authorization: "+authorization, http.StatusInternalServerError)
			return
		}
		text, err := fake.Call(r.Context(), req.Params.Arguments.Query)
		if err != nil {
			t.Error(err)
			return
		}
		isError := failure == "isError"
		if isError {
			text = jsonString(map[string]any{"error": map[string]string{
				"message": "permission denied [42501] [] Authorization: " + authorization,
			}})
		}
		payload := jsonString(map[string]any{"jsonrpc": "2.0", "id": req.ID, "result": map[string]any{
			"isError": isError, "content": []any{map[string]any{"type": "text", "text": text}},
		}})
		w.Header().Set("Content-Type", "text/event-stream")
		fmt.Fprintf(w, "data: %s\n\n", payload)
	}))
	t.Cleanup(server.Close)
	return server
}

func TestClientToolError(t *testing.T) {
	for _, text := range []string{`{"error":{"message":"permission denied [42501]"}}`, "[]"} {
		t.Run(text, func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				_ = json.NewEncoder(w).Encode(map[string]any{"result": map[string]any{
					"isError": true, "content": []any{map[string]string{"text": text}},
				}})
			}))
			defer server.Close()
			client := &Client{URL: server.URL, Authorization: "Bearer fixture-secret", HTTP: server.Client()}
			got, err := client.rpc(context.Background(), "tools/call", map[string]any{
				"name": "execute_sql", "arguments": map[string]string{"query": "SELECT 1"},
			})
			if err == nil || err.Error() != "MCP: la consulta devolvió un error" || got != "" {
				t.Fatalf("tool error not sanitized: text=%q err=%v", got, err)
			}
		})
	}
}

func TestInsertRowsJSONAndStrings(t *testing.T) {
	for _, table := range []string{"casos", "soluciones"} {
		field := "provenance"
		if table == "soluciones" {
			field = "modules"
		}
		for _, value := range []any{"osint_gemini", []any{"http", "conexión"}} {
			t.Run(table+"/"+fmt.Sprintf("%T", value), func(t *testing.T) {
				d, err := localdb.Abrir(filepath.Join(t.TempDir(), "test.db"))
				if err != nil {
					t.Fatal(err)
				}
				defer d.Close()
				if err := insertRows(d, table, []map[string]any{{"id": "s0", "fingerprint": "fp0", field: value}}); err != nil {
					t.Fatal(err)
				}
				var got string
				if err := d.QueryRow("SELECT " + field + " FROM " + table).Scan(&got); err != nil {
					t.Fatal(err)
				}
				want, ok := value.(string)
				if !ok {
					want = jsonString(value)
				}
				if got != want {
					t.Fatalf("%s: got %q, want %q", field, got, want)
				}
			})
		}
	}
}

func checkExportedFixture(t *testing.T, path string) {
	t.Helper()
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer d.Close()
	for _, table := range []string{"casos", "soluciones", "fuentes"} {
		key := "id"
		if table == "casos" {
			key = "fingerprint"
		}
		for _, fixture := range fixtureRows(table) {
			got := make([]any, len(columns[table]))
			dest := make([]any, len(got))
			for i := range got {
				dest[i] = &got[i]
			}
			if err := d.QueryRow("SELECT "+strings.Join(columns[table], ",")+" FROM "+table+" WHERE "+key+"=?", fixture[key]).Scan(dest...); err != nil {
				t.Fatal(err)
			}
			for i, column := range columns[table] {
				want := fixture[column]
				switch v := want.(type) {
				case int:
					want = int64(v)
				case bool:
					want = int64(0)
					if v {
						want = int64(1)
					}
				case []any:
					want = jsonString(v)
				}
				if !reflect.DeepEqual(got[i], want) {
					t.Errorf("%s.%s: got %#v, want %#v", table, column, got[i], want)
				}
			}
		}
	}
	var id, ftsID int64
	if err := d.QueryRow("SELECT id FROM casos WHERE fingerprint='fp0'").Scan(&id); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT rowid FROM casos_fts WHERE casos_fts MATCH 'conexion'").Scan(&ftsID); err != nil {
		t.Fatal(err)
	}
	var fp string
	if err := d.QueryRow("SELECT c.fingerprint FROM casos_fts f JOIN casos c ON c.id=f.rowid WHERE casos_fts MATCH 'conexion'").Scan(&fp); err != nil {
		t.Fatal(err)
	}
	if id <= 0 || ftsID != id || fp != "fp0" {
		t.Fatalf("FTS link: id=%d, fts rowid=%d, fingerprint=%q", id, ftsID, fp)
	}
	var vectors int
	if err := d.QueryRow("SELECT count(*) FROM casos_vec").Scan(&vectors); err != nil || vectors != 0 {
		t.Fatalf("expected empty vector table: count=%d err=%v", vectors, err)
	}
}

func TestExportHTTPFakeAndNoToken(t *testing.T) {
	const token = "Bearer fixture-never-persist-this"
	fake := &fakeCaller{}
	server := fakeMCP(t, fake, token, "")
	out := filepath.Join(t.TempDir(), "export.db")
	client := &Client{URL: server.URL, Authorization: token}
	if err := Export(context.Background(), client, Options{Output: out}); err != nil {
		t.Fatal(err)
	}
	raw, err := os.ReadFile(out)
	if err != nil {
		t.Fatal(err)
	}
	if bytes.Contains(raw, []byte(token)) {
		t.Fatal("token persisted in database")
	}
	if fake.calls != 6 {
		t.Fatalf("expected 6 calls, got %d", fake.calls)
	}
	checkExportedFixture(t, out)
}

func TestCLINeverLogsToken(t *testing.T) {
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	binary := filepath.Join(t.TempDir(), "exportar")
	build := exec.CommandContext(ctx, "go", "build", "-tags", "sqlite_fts5", "-o", binary, "../../cmd/exportar")
	build.Env = append(os.Environ(), "CGO_ENABLED=1")
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build CLI: %v\n%s", err, output)
	}
	for _, failure := range []string{"", "http500", "isError"} {
		name := failure
		if name == "" {
			name = "success"
		}
		t.Run(name, func(t *testing.T) {
			const token = "fixture-secret-not-for-output"
			server := fakeMCP(t, &fakeCaller{}, "Bearer "+token, failure)
			dir := t.TempDir()
			cfg := filepath.Join(dir, "mcp.json")
			data := jsonString(map[string]any{"mcpServers": map[string]any{"castor-supabase": map[string]any{
				"serverUrl": server.URL, "headers": map[string]string{"Authorization": "Bearer " + token},
			}}})
			if err := os.WriteFile(cfg, []byte(data), 0600); err != nil {
				t.Fatal(err)
			}
			out := filepath.Join(dir, "export.db")
			command := exec.CommandContext(ctx, binary, "-mcp-config", cfg, "-salida", out)
			var stdout, stderr bytes.Buffer
			command.Stdout, command.Stderr = &stdout, &stderr
			err := command.Run()
			for stream, output := range map[string]string{"stdout": stdout.String(), "stderr": stderr.String()} {
				if strings.Contains(output, token) || strings.Contains(output, "Authorization") || strings.Contains(output, "permission denied") {
					t.Fatalf("sensitive server text leaked to %s", stream)
				}
			}
			if failure == "" {
				if err != nil {
					t.Fatalf("CLI failed: %v: %s", err, stderr.String())
				}
				checkExportedFixture(t, out)
				raw, readErr := os.ReadFile(out)
				if readErr != nil || bytes.Contains(raw, []byte(token)) {
					t.Fatal("database missing or contains token")
				}
			} else {
				if err == nil {
					t.Fatal("CLI unexpectedly succeeded")
				}
				want := "MCP respondió HTTP 500"
				if failure == "isError" {
					want = "MCP: la consulta devolvió un error"
				}
				if !strings.Contains(stderr.String(), want) {
					t.Fatalf("missing clear error: %s", stderr.String())
				}
				if _, statErr := os.Stat(out); !os.IsNotExist(statErr) {
					t.Fatalf("failed CLI left a database: %v", statErr)
				}
				temps, globErr := filepath.Glob(filepath.Join(dir, ".castor-export-*"))
				if globErr != nil || len(temps) != 0 {
					t.Fatalf("failed CLI left temporary files: %v %v", temps, globErr)
				}
			}
			for _, line := range strings.Split(strings.TrimSpace(stderr.String()), "\n") {
				if !json.Valid([]byte(line)) {
					t.Fatalf("stderr is not JSON lines: %q", line)
				}
			}
		})
	}
}

func TestExportMismatchLeavesNoFile(t *testing.T) {
	dir := t.TempDir()
	out := filepath.Join(dir, "out.db")
	f := &fakeCaller{mismatch: true}
	if err := Export(context.Background(), f, Options{Output: out}); err == nil {
		t.Fatal("expected count mismatch")
	}
	if _, err := os.Stat(out); !os.IsNotExist(err) {
		t.Fatalf("database left behind: %v", err)
	}
	entries, err := os.ReadDir(dir)
	if err != nil || len(entries) != 0 {
		t.Fatalf("temporary file left behind: %v %v", entries, err)
	}
}

func TestExistingOutputRequiresForce(t *testing.T) {
	out := filepath.Join(t.TempDir(), "out.db")
	if err := os.WriteFile(out, []byte("keep"), 0600); err != nil {
		t.Fatal(err)
	}
	f := &fakeCaller{}
	if err := Export(context.Background(), f, Options{Output: out}); err == nil {
		t.Fatal("expected existing destination error")
	}
	if f.calls != 0 {
		t.Fatal("network called before destination check")
	}
}
