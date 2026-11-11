package enrich

import (
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/embeddings"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/testfixture"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"strings"
	"sync/atomic"
	"testing"
	"time"
)

func descriptions(t *testing.T, lines string) string {
	t.Helper()
	p := filepath.Join(t.TempDir(), "descripciones.jsonl")
	if err := os.WriteFile(p, []byte(lines), 0600); err != nil {
		t.Fatal(err)
	}
	return p
}
func TestIdempotenceFTSUnknownAndInvalidLines(t *testing.T) {
	path := testfixture.Crear(t, 3)
	fp := fmt.Sprintf("%064x", 1)
	jsonl := descriptions(t, fmt.Sprintf(`{"fingerprint":%q,"es":"xilófono conexión","modelo":"fixture"}
{"fingerprint":"unknown","es":"ignorar","modelo":"fixture"}
not JSON
null
{"fingerprint":"bad","es":123}
{"fingerprint":"empty","es":""}
`, fp))
	stats, err := Run(context.Background(), path, jsonl)
	if err != nil || stats.Enriquecidos != 1 || stats.SinDescripcion != 2 || stats.LineasInvalidas != 4 || !reflect.DeepEqual(stats.Desconocidos, []string{"unknown"}) {
		t.Fatal(stats, err)
	}
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	var text string
	if err := d.QueryRow("SELECT embedding_text FROM casos WHERE id=1").Scan(&text); err != nil || text != "Importación de módulo ausente | ES: xilófono conexión" {
		t.Fatal(text, err)
	}
	var id int
	if err := d.QueryRow("SELECT rowid FROM casos_fts WHERE casos_fts MATCH 'xilofono'").Scan(&id); err != nil || id != 1 {
		t.Fatal(id, err)
	}
	d.Close()
	before, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	second, err := Run(context.Background(), path, jsonl)
	if err != nil || !reflect.DeepEqual(stats, second) {
		t.Fatal(second, err)
	}
	after, err := os.ReadFile(path)
	if err != nil || !bytes.Equal(before, after) {
		t.Fatal("idempotent run changed database bytes")
	}
	replacement := descriptions(t, fmt.Sprintf(`{"fingerprint":%q,"es":"nueva descripción","modelo":"fixture"}`, fp))
	if _, err := Run(context.Background(), path, replacement); err != nil {
		t.Fatal(err)
	}
	d, err = localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer d.Close()
	if err := d.QueryRow("SELECT embedding_text FROM casos WHERE id=1").Scan(&text); err != nil || text != "Importación de módulo ausente | ES: nueva descripción" || strings.Count(text, separador) != 1 {
		t.Fatal(text, err)
	}
	var count int
	if err := d.QueryRow("SELECT count(*) FROM casos_fts WHERE casos_fts MATCH 'xilofono'").Scan(&count); err != nil || count != 0 {
		t.Fatal("stale FTS", count, err)
	}
}
func TestRollbackAndNoCreation(t *testing.T) {
	path := testfixture.Crear(t, 3)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("CREATE TRIGGER fixture_fail BEFORE UPDATE ON casos WHEN NEW.id=2 BEGIN SELECT RAISE(ABORT,'fixture'); END"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	jsonl := descriptions(t, fmt.Sprintf("{\"fingerprint\":%q,\"es\":\"primera\"}\n{\"fingerprint\":%q,\"es\":\"segunda\"}\n", fmt.Sprintf("%064x", 1), fmt.Sprintf("%064x", 2)))
	before, _ := os.ReadFile(path)
	if _, err := Run(context.Background(), path, jsonl); err == nil {
		t.Fatal("batch failure expected")
	}
	after, _ := os.ReadFile(path)
	if !bytes.Equal(before, after) {
		t.Fatal("transaction partially committed")
	}
	missing := filepath.Join(t.TempDir(), "missing.db")
	if _, err := Run(context.Background(), missing, jsonl); err == nil {
		t.Fatal("created missing base")
	}
	if _, err := os.Stat(missing); !os.IsNotExist(err) {
		t.Fatal(err)
	}
}
func TestEmbeddingHashRegeneratesOnlyEnrichedCase(t *testing.T) {
	path := testfixture.Crear(t, 3)
	var count atomic.Int32
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/api/tags" {
			fmt.Fprint(w, `{"models":[{"name":"nomic-embed-text"}]}`)
			return
		}
		var input struct{ Input []string }
		if err := json.NewDecoder(r.Body).Decode(&input); err != nil {
			t.Error(err)
		}
		count.Add(int32(len(input.Input)))
		vectors := make([][]float32, len(input.Input))
		for i := range vectors {
			vectors[i] = make([]float32, 768)
			vectors[i][0] = 1
		}
		json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
	}))
	defer server.Close()
	client, err := ollama.New(server.URL, "nomic-embed-text", time.Second)
	if err != nil {
		t.Fatal(err)
	}
	opt := embeddings.Options{Path: path, BatchSize: 32}
	logger := slog.New(slog.NewJSONHandler(io.Discard, nil))
	if s, err := embeddings.Run(context.Background(), client, opt, logger); err != nil || s.Ready != 3 {
		t.Fatal(s, err)
	}
	jsonl := descriptions(t, fmt.Sprintf(`{"fingerprint":%q,"es":"añadida","modelo":"fixture"}`, fmt.Sprintf("%064x", 1)))
	if _, err := Run(context.Background(), path, jsonl); err != nil {
		t.Fatal(err)
	}
	if s, err := embeddings.Run(context.Background(), client, opt, logger); err != nil || s.Ready != 1 || count.Load() != 4 {
		t.Fatal(s, err, count.Load())
	}
	if _, err := Run(context.Background(), path, jsonl); err != nil {
		t.Fatal(err)
	}
	if s, err := embeddings.Run(context.Background(), client, opt, logger); err != nil || s.Ready != 0 || count.Load() != 4 {
		t.Fatal(s, err, count.Load())
	}
	d, _ := localdb.Abrir(path)
	defer d.Close()
	var text, hash string
	if err := d.QueryRow("SELECT c.embedding_text,m.texto_sha256 FROM casos c JOIN embeddings_meta m ON c.id=m.caso_id WHERE c.id=1").Scan(&text, &hash); err != nil || hash != fmt.Sprintf("%x", sha256.Sum256([]byte(text))) {
		t.Fatal(hash, err)
	}
}
func TestCLI(t *testing.T) {
	dir := t.TempDir()
	binary := filepath.Join(dir, "enriquecer")
	build := exec.Command("go", "build", "-tags", "sqlite_fts5", "-o", binary, "../../cmd/enriquecer")
	build.Env = append(os.Environ(), "CGO_ENABLED=1")
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatal(err, string(out))
	}
	path := testfixture.Crear(t, 3)
	jsonl := descriptions(t, fmt.Sprintf(`{"fingerprint":%q,"es":"descripción privada","modelo":"fixture"}`, fmt.Sprintf("%064x", 1)))
	command := exec.Command(binary, "-db", path, "-descripciones", jsonl)
	var stdout, stderr bytes.Buffer
	command.Stdout = &stdout
	command.Stderr = &stderr
	if err := command.Run(); err != nil {
		t.Fatal(err, stderr.String())
	}
	if stdout.Len() != 0 || strings.Contains(stderr.String(), "descripción privada") {
		t.Fatal("unsafe CLI logs")
	}
	var record Stats
	if err := json.Unmarshal(stderr.Bytes(), &record); err != nil || record.Enriquecidos != 1 || record.SinDescripcion != 2 {
		t.Fatal(stderr.String(), err)
	}
}
