package embeddings

import (
	"bytes"
	"context"
	"crypto/sha256"
	"database/sql"
	"encoding/json"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/ollama"
)

type fixture struct {
	server          *httptest.Server
	models          []string
	requests, texts atomic.Int32
}

type embedHook func(http.ResponseWriter, *http.Request, int, []string) bool

func newOllama(t *testing.T, hook embedHook, available ...[]string) *fixture {
	t.Helper()
	f := &fixture{models: []string{"nomic-embed-text:latest", "bge-m3:latest"}}
	if len(available) > 0 {
		f.models = available[0]
	}
	f.server = httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method == http.MethodGet && r.URL.Path == "/api/tags" {
			models := make([]map[string]string, 0, len(f.models))
			for _, model := range f.models {
				models = append(models, map[string]string{"name": model})
			}
			_ = json.NewEncoder(w).Encode(map[string]any{"models": models})
			return
		}
		if r.Method != http.MethodPost || r.URL.Path != "/api/embed" {
			t.Errorf("unexpected request %s %s", r.Method, r.URL.Path)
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
			return
		}
		if !req.Truncate {
			t.Error("truncate must be true")
		}
		n := int(f.requests.Add(1))
		f.texts.Add(int32(len(req.Input)))
		if hook != nil && hook(w, r, n, req.Input) {
			return
		}
		vectors := make([][]float32, len(req.Input))
		for i, text := range req.Input {
			vectors[i] = fixedVector(1)
			if req.Model == "bge-m3" {
				vectors[i] = make([]float32, 1024)
				vectors[i][1] = 1
			}
			if strings.Contains(text, "caso-000") || strings.Contains(text, "rojo") {
				vectors[i][1] = 0
				vectors[i][0] = 1
			}
		}
		_ = json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
	}))
	t.Cleanup(f.server.Close)
	return f
}

func fixedVector(axis int) []float32 {
	vector := make([]float32, ollama.Dimension)
	vector[axis] = 1
	return vector
}

func (f *fixture) client(t *testing.T, model string) *ollama.Client {
	t.Helper()
	client, err := ollama.New(f.server.URL, model, time.Second)
	if err != nil {
		t.Fatal(err)
	}
	return client
}

func openDB(t *testing.T, path string) *sql.DB {
	t.Helper()
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { d.Close() })
	return d
}

func fixtureDB(t *testing.T, count int) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "castor.db")
	d := openDB(t, path)
	for i := 0; i < count; i++ {
		if _, err := d.Exec("INSERT INTO casos(fingerprint,embedding_text) VALUES(?,?)", fmt.Sprintf("fp-%03d", i), fmt.Sprintf("caso-%03d", i)); err != nil {
			t.Fatal(err)
		}
	}
	d.Close()
	return path
}

func logger() *slog.Logger { return slog.New(slog.NewJSONHandler(io.Discard, nil)) }

func counts(t *testing.T, path string, want int) {
	t.Helper()
	d := openDB(t, path)
	defer d.Close()
	for _, table := range []string{"casos_vec", "embeddings_meta WHERE modelo='nomic-embed-text'"} {
		var got int
		if err := d.QueryRow("SELECT count(*) FROM " + table).Scan(&got); err != nil || got != want {
			t.Fatalf("%s count=%d want=%d err=%v", table, got, want, err)
		}
	}
	if err := verify(d); err != nil {
		t.Fatal(err)
	}
}

func TestResumeTextAndModelChanges(t *testing.T) {
	path := fixtureDB(t, 100)
	f := newOllama(t, nil)
	client := f.client(t, ollama.DefaultModel)
	opt := Options{Path: path, BatchSize: 32, Limit: 40}
	stats, err := Run(context.Background(), client, opt, logger())
	if err != nil || stats.Ready != 40 || f.requests.Load() != 2 || f.texts.Load() != 40 {
		t.Fatalf("first run: stats=%+v requests=%d texts=%d err=%v", stats, f.requests.Load(), f.texts.Load(), err)
	}
	counts(t, path, 40)
	opt.Limit = 0
	stats, err = Run(context.Background(), client, opt, logger())
	if err != nil || stats.Ready != 60 || f.requests.Load() != 4 || f.texts.Load() != 100 {
		t.Fatalf("resume: stats=%+v requests=%d texts=%d err=%v", stats, f.requests.Load(), f.texts.Load(), err)
	}
	stats, err = Run(context.Background(), client, opt, logger())
	if err != nil || stats.Ready != 0 || f.requests.Load() != 4 {
		t.Fatalf("unchanged: stats=%+v err=%v", stats, err)
	}
	exactText := "  rojo ] \"conexión\"\n"
	d := openDB(t, path)
	if _, err := d.Exec("UPDATE casos SET embedding_text=? WHERE id=1", exactText); err != nil {
		t.Fatal(err)
	}
	d.Close()
	stats, err = Run(context.Background(), client, opt, logger())
	if err != nil || stats.Ready != 1 || f.requests.Load() != 5 {
		t.Fatalf("changed text: stats=%+v requests=%d err=%v", stats, f.requests.Load(), err)
	}
	d = openDB(t, path)
	var hash, date, model string
	var dimension int
	if err := d.QueryRow("SELECT texto_sha256,fecha_utc,modelo,dimension FROM embeddings_meta WHERE caso_id=1").Scan(&hash, &date, &model, &dimension); err != nil {
		t.Fatal(err)
	}
	if hash != fmt.Sprintf("%x", sha256.Sum256([]byte(exactText))) || model != ollama.DefaultModel || dimension != 768 {
		t.Fatalf("wrong metadata: %s %s %d", hash, model, dimension)
	}
	if parsed, err := time.Parse(time.RFC3339Nano, date); err != nil || parsed.Location() != time.UTC {
		t.Fatalf("non UTC date: %s err=%v", date, err)
	}
	d.Close()
	stats, err = Run(context.Background(), f.client(t, "bge-m3"), opt, logger())
	if err != nil || stats.Ready != 100 || f.requests.Load() != 9 || f.texts.Load() != 201 {
		t.Fatalf("changed model: stats=%+v requests=%d texts=%d err=%v", stats, f.requests.Load(), f.texts.Load(), err)
	}
	d = openDB(t, path)
	var changed int
	if err := d.QueryRow("SELECT count(*) FROM embeddings_meta WHERE modelo='bge-m3'").Scan(&changed); err != nil || changed != 100 {
		t.Fatalf("changed=%d err=%v", changed, err)
	}
	d.Close()
	counts(t, path, 100)
}

func TestInvalidVectorsLeaveDatabaseUnchanged(t *testing.T) {
	valid, _ := json.Marshal(fixedVector(0))
	short, _ := json.Marshal(fixedVector(0)[:767])
	zero, _ := json.Marshal(make([]float32, 768))
	for _, kind := range []string{"767", "NaN", "Inf", "zeros", "fewer", "null", "float32-overflow"} {
		t.Run(kind, func(t *testing.T) {
			bad := string(valid)
			switch kind {
			case "767":
				bad = string(short)
			case "NaN":
				bad = strings.Replace(bad, "[1", "[NaN", 1)
			case "Inf":
				bad = strings.Replace(bad, "[1", "[1e400", 1)
			case "zeros":
				bad = string(zero)
			case "null":
				bad = strings.Replace(bad, "[1", "[null", 1)
			case "float32-overflow":
				bad = strings.Replace(bad, "[1", "[1e39", 1)
			}
			payload := `{"embeddings":[` + string(valid) + "," + bad + "]}"
			if kind == "fewer" {
				payload = `{"embeddings":[` + string(valid) + "]}"
			}
			f := newOllama(t, func(w http.ResponseWriter, _ *http.Request, _ int, _ []string) bool {
				fmt.Fprint(w, payload)
				return true
			})
			path := fixtureDB(t, 2)
			before, err := os.ReadFile(path)
			if err != nil {
				t.Fatal(err)
			}
			stats, err := Run(context.Background(), f.client(t, ollama.DefaultModel), Options{Path: path, BatchSize: 32}, logger())
			if err == nil || stats.Ready != 0 || stats.Failed != 2 || f.requests.Load() != 1 {
				t.Fatalf("invalid response accepted or retried: stats=%+v requests=%d err=%v", stats, f.requests.Load(), err)
			}
			after, err := os.ReadFile(path)
			if err != nil || !bytes.Equal(before, after) {
				t.Fatalf("database changed on invalid response: %v", err)
			}
			counts(t, path, 0)
		})
	}
}

func TestBatchRollbackAndStop(t *testing.T) {
	path := fixtureDB(t, 6)
	d := openDB(t, path)
	if _, err := d.Exec(`CREATE TRIGGER fixture_fail BEFORE INSERT ON embeddings_meta WHEN NEW.caso_id=4 BEGIN SELECT RAISE(ABORT,'fixture failure'); END`); err != nil {
		t.Fatal(err)
	}
	d.Close()
	f := newOllama(t, nil)
	stats, err := Run(context.Background(), f.client(t, ollama.DefaultModel), Options{Path: path, BatchSize: 2}, logger())
	if err == nil || stats.Ready != 2 || stats.Failed != 2 || f.requests.Load() != 2 {
		t.Fatalf("stats=%+v requests=%d err=%v", stats, f.requests.Load(), err)
	}
	counts(t, path, 2)
	d = openDB(t, path)
	var partial int
	if err := d.QueryRow("SELECT count(*) FROM embeddings_meta WHERE caso_id>2").Scan(&partial); err != nil || partial != 0 {
		t.Fatalf("partial batch metadata: %d err=%v", partial, err)
	}
	if err := d.QueryRow("SELECT count(*) FROM casos_vec WHERE rowid>2").Scan(&partial); err != nil || partial != 0 {
		t.Fatalf("partial batch vectors: %d err=%v", partial, err)
	}
	d.Close()
}

func TestRollbackPreservesPreviousEmbeddings(t *testing.T) {
	path := fixtureDB(t, 4)
	f := newOllama(t, nil)
	opt := Options{Path: path, BatchSize: 32}
	if _, err := Run(context.Background(), f.client(t, ollama.DefaultModel), opt, logger()); err != nil {
		t.Fatal(err)
	}
	d := openDB(t, path)
	var before []byte
	if err := d.QueryRow("SELECT embedding FROM casos_vec WHERE rowid=1").Scan(&before); err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec(`CREATE TRIGGER fixture_fail BEFORE INSERT ON embeddings_meta WHEN NEW.caso_id=2 AND NEW.modelo='bge-m3' BEGIN SELECT RAISE(ABORT,'fixture failure'); END`); err != nil {
		t.Fatal(err)
	}
	d.Close()
	f.server.Close()
	f = newOllama(t, func(w http.ResponseWriter, _ *http.Request, _ int, input []string) bool {
		vectors := make([][]float32, len(input))
		for i := range vectors {
			vectors[i] = make([]float32, 1024)
			vectors[i][1] = 1
		}
		_ = json.NewEncoder(w).Encode(map[string]any{"embeddings": vectors})
		return true
	})
	stats, err := Run(context.Background(), f.client(t, "bge-m3"), opt, logger())
	if err == nil || stats.Ready != 0 || stats.Failed != 4 {
		t.Fatalf("stats=%+v err=%v", stats, err)
	}
	counts(t, path, 4)
	d = openDB(t, path)
	var after []byte
	var oldModels int
	if err := d.QueryRow("SELECT embedding FROM casos_vec WHERE rowid=1").Scan(&after); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT count(*) FROM embeddings_meta WHERE modelo=?", ollama.DefaultModel).Scan(&oldModels); err != nil || oldModels != 4 || !bytes.Equal(before, after) {
		t.Fatalf("rollback lost existing embeddings: models=%d err=%v", oldModels, err)
	}
	d.Close()
}

func TestHTTPFailureStopsAfterRetries(t *testing.T) {
	path := fixtureDB(t, 6)
	f := newOllama(t, func(w http.ResponseWriter, _ *http.Request, n int, _ []string) bool {
		if n == 1 {
			return false
		}
		http.Error(w, "fixture error", 503)
		return true
	})
	stats, err := Run(context.Background(), f.client(t, ollama.DefaultModel), Options{Path: path, BatchSize: 2}, logger())
	if err == nil || stats.Ready != 2 || stats.Failed != 2 || f.requests.Load() != 5 {
		t.Fatalf("stats=%+v requests=%d err=%v", stats, f.requests.Load(), err)
	}
	counts(t, path, 2)
}

func TestEmptyTextAndGracefulCancellation(t *testing.T) {
	t.Run("skip empty and null", func(t *testing.T) {
		path := fixtureDB(t, 5)
		d := openDB(t, path)
		for _, q := range []string{"UPDATE casos SET embedding_text='' WHERE id=3", "UPDATE casos SET embedding_text=NULL WHERE id=4", "UPDATE casos SET embedding_text='   ' WHERE id=5"} {
			if _, err := d.Exec(q); err != nil {
				t.Fatal(err)
			}
		}
		d.Close()
		f := newOllama(t, nil)
		stats, err := Run(context.Background(), f.client(t, ollama.DefaultModel), Options{Path: path, BatchSize: 32}, logger())
		if err != nil || stats.Ready != 3 || stats.Skipped != 2 {
			t.Fatalf("stats=%+v err=%v", stats, err)
		}
		counts(t, path, 3)
	})
	t.Run("finish active batch", func(t *testing.T) {
		path := fixtureDB(t, 6)
		ctx, cancel := context.WithCancel(context.Background())
		defer cancel()
		f := newOllama(t, func(_ http.ResponseWriter, _ *http.Request, _ int, _ []string) bool { cancel(); return false })
		stats, err := Run(ctx, f.client(t, ollama.DefaultModel), Options{Path: path, BatchSize: 2}, logger())
		if err != nil || stats.Ready != 2 || !stats.Interrupted || f.requests.Load() != 1 {
			t.Fatalf("stats=%+v requests=%d err=%v", stats, f.requests.Load(), err)
		}
		counts(t, path, 2)
	})
}

func TestQueryCosineDistance(t *testing.T) {
	path := fixtureDB(t, 2)
	f := newOllama(t, nil)
	client := f.client(t, ollama.DefaultModel)
	if _, err := Run(context.Background(), client, Options{Path: path, BatchSize: 32}, logger()); err != nil {
		t.Fatal(err)
	}
	query, err := client.EmbedQuery(context.Background(), "caso-000")
	if err != nil {
		t.Fatal(err)
	}
	blob, err := vec.SerializeFloat32(query)
	if err != nil {
		t.Fatal(err)
	}
	d := openDB(t, path)
	var own, other float64
	if err := d.QueryRow("SELECT vec_distance_cosine(embedding,?) FROM casos_vec WHERE rowid=1", blob).Scan(&own); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT vec_distance_cosine(embedding,?) FROM casos_vec WHERE rowid=2", blob).Scan(&other); err != nil {
		t.Fatal(err)
	}
	if own >= other {
		t.Fatalf("own distance %v >= other %v", own, other)
	}
}

func TestCLIPingBeforeOpeningAndSIGINT(t *testing.T) {
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	binary := filepath.Join(t.TempDir(), "embeddings")
	build := exec.CommandContext(ctx, "go", "build", "-tags", "sqlite_fts5", "-o", binary, "../../cmd/embeddings")
	build.Env = append(os.Environ(), "CGO_ENABLED=1")
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build CLI: %v\n%s", err, output)
	}
	t.Run("BGE CLI resumes its own profile", func(t *testing.T) {
		path := fixtureDB(t, 6)
		f := newOllama(t, nil)
		for i := 0; i < 2; i++ {
			command := exec.CommandContext(ctx, binary, "-db", path, "-modelo", "bge-m3", "-ollama", f.server.URL)
			if output, err := command.CombinedOutput(); err != nil {
				t.Fatal(err, string(output))
			}
		}
		if f.requests.Load() != 1 || f.texts.Load() != 6 {
			t.Fatal(f.requests.Load(), f.texts.Load())
		}
		d := openDB(t, path)
		var n int
		if err := d.QueryRow("SELECT count(*) FROM casos_vec_bge_m3").Scan(&n); err != nil || n != 6 {
			t.Fatal(n, err)
		}
		if err := d.QueryRow("SELECT count(*) FROM embeddings_meta WHERE modelo='bge-m3' AND dimension=1024").Scan(&n); err != nil || n != 6 {
			t.Fatal(n, err)
		}
		if err := verify(d); err != nil {
			t.Fatal(err)
		}
	})
	t.Run("missing model leaves database untouched", func(t *testing.T) {
		f := newOllama(t, nil, []string{})
		for _, exists := range []bool{false, true} {
			path := filepath.Join(t.TempDir(), "do-not-open.db")
			sentinel := []byte("fixture: not a SQLite database")
			if exists {
				if err := os.WriteFile(path, sentinel, 0600); err != nil {
					t.Fatal(err)
				}
			}
			command := exec.CommandContext(ctx, binary, "-db", path, "-ollama", f.server.URL)
			output, err := command.CombinedOutput()
			if err == nil || !bytes.Contains(output, []byte("ollama pull nomic-embed-text")) {
				t.Fatalf("missing model error: %v %s", err, output)
			}
			after, readErr := os.ReadFile(path)
			if exists && (readErr != nil || !bytes.Equal(after, sentinel)) {
				t.Fatal("Ping failure changed existing file")
			}
			if !exists && !os.IsNotExist(readErr) {
				t.Fatal("Ping failure created database")
			}
		}
		if f.requests.Load() != 0 {
			t.Fatal("embedding called despite missing model")
		}
	})
	t.Run("SIGINT commits active batch", func(t *testing.T) {
		path := fixtureDB(t, 6)
		started, release := make(chan struct{}), make(chan struct{})
		defer func() {
			select {
			case <-release:
			default:
				close(release)
			}
		}()
		f := newOllama(t, func(_ http.ResponseWriter, r *http.Request, n int, _ []string) bool {
			if n == 1 {
				close(started)
				select {
				case <-release:
				case <-r.Context().Done():
				}
			}
			return false
		})
		command := exec.CommandContext(ctx, binary, "-db", path, "-ollama", f.server.URL, "-lote", "2")
		var stdout, stderr bytes.Buffer
		command.Stdout, command.Stderr = &stdout, &stderr
		if err := command.Start(); err != nil {
			t.Fatal(err)
		}
		defer func() {
			if command.ProcessState == nil {
				command.Process.Kill()
				command.Wait()
			}
		}()
		select {
		case <-started:
		case <-ctx.Done():
			t.Fatal("CLI did not request first batch")
		}
		if err := command.Process.Signal(os.Interrupt); err != nil {
			t.Fatal(err)
		}
		// Allow signal delivery while the fake Ollama holds the active request.
		time.Sleep(100 * time.Millisecond)
		close(release)
		if err := command.Wait(); err == nil {
			t.Fatal("SIGINT CLI exited with success")
		} else if exit, ok := err.(*exec.ExitError); !ok || exit.ExitCode() != 130 {
			t.Fatalf("SIGINT CLI: %v %s", err, stderr.String())
		}
		if f.requests.Load() != 1 || stdout.Len() != 0 {
			t.Fatalf("requests=%d stdout=%s", f.requests.Load(), stdout.String())
		}
		var final struct {
			Listos, Omitidos, Fallidos int
			Interrumpido               bool
		}
		lines := bytes.Split(bytes.TrimSpace(stderr.Bytes()), []byte("\n"))
		for _, line := range lines {
			if !json.Valid(line) || bytes.Contains(line, []byte("caso-")) {
				t.Fatalf("unsafe or invalid JSON log: %s", line)
			}
		}
		if err := json.Unmarshal(lines[len(lines)-1], &final); err != nil || final.Listos != 2 || final.Fallidos != 0 || !final.Interrumpido {
			t.Fatalf("bad final log: %s err=%v", stderr.String(), err)
		}
		counts(t, path, 2)
	})

	t.Run("SIGINT logs active batch error", func(t *testing.T) {
		path := fixtureDB(t, 6)
		started, release := make(chan struct{}), make(chan struct{})
		defer func() {
			select {
			case <-release:
			default:
				close(release)
			}
		}()
		f := newOllama(t, func(w http.ResponseWriter, r *http.Request, n int, _ []string) bool {
			if n == 1 {
				close(started)
				select {
				case <-release:
				case <-r.Context().Done():
				}
			}
			fmt.Fprint(w, `{"embeddings":[]}`)
			return true
		})
		command := exec.CommandContext(ctx, binary, "-db", path, "-ollama", f.server.URL, "-lote", "2")
		var stdout, stderr bytes.Buffer
		command.Stdout, command.Stderr = &stdout, &stderr
		if err := command.Start(); err != nil {
			t.Fatal(err)
		}
		defer func() {
			if command.ProcessState == nil {
				command.Process.Kill()
				command.Wait()
			}
		}()
		select {
		case <-started:
		case <-ctx.Done():
			t.Fatal("CLI did not start batch")
		}
		if err := command.Process.Signal(os.Interrupt); err != nil {
			t.Fatal(err)
		}
		time.Sleep(100 * time.Millisecond)
		close(release)
		if err := command.Wait(); err == nil {
			t.Fatal("interrupted CLI succeeded")
		} else if exit, ok := err.(*exec.ExitError); !ok || exit.ExitCode() != 130 {
			t.Fatalf("expected exit 130: %v %s", err, stderr.String())
		}
		if stdout.Len() != 0 {
			t.Fatalf("unexpected stdout: %s", stdout.String())
		}
		lines := bytes.Split(bytes.TrimSpace(stderr.Bytes()), []byte("\n"))
		var last struct{ Level, Msg, Error string }
		for _, line := range lines {
			if !json.Valid(line) {
				t.Fatalf("invalid JSON log: %s", line)
			}
		}
		if err := json.Unmarshal(lines[len(lines)-1], &last); err != nil || last.Level != "ERROR" || last.Msg != "generación fallida" || !strings.Contains(last.Error, "cantidad de vectores") {
			t.Fatalf("batch error was lost on interrupt: %s err=%v", stderr.String(), err)
		}
		counts(t, path, 0)
	})

	t.Run("second SIGINT exits immediately", func(t *testing.T) {
		path := fixtureDB(t, 6)
		started := make(chan struct{})
		f := newOllama(t, func(_ http.ResponseWriter, r *http.Request, n int, _ []string) bool {
			if n == 1 {
				close(started)
				<-r.Context().Done()
			}
			return true
		})
		command := exec.CommandContext(ctx, binary, "-db", path, "-ollama", f.server.URL, "-lote", "2")
		var stderr bytes.Buffer
		command.Stderr = &stderr
		if err := command.Start(); err != nil {
			t.Fatal(err)
		}
		defer func() {
			if command.ProcessState == nil {
				command.Process.Kill()
				command.Wait()
			}
		}()
		select {
		case <-started:
		case <-ctx.Done():
			t.Fatal("CLI did not start batch")
		}
		if err := command.Process.Signal(os.Interrupt); err != nil {
			t.Fatal(err)
		}
		time.Sleep(100 * time.Millisecond)
		if err := command.Process.Signal(os.Interrupt); err != nil {
			t.Fatal(err)
		}
		done := make(chan error, 1)
		go func() { done <- command.Wait() }()
		select {
		case err := <-done:
			if exit, ok := err.(*exec.ExitError); !ok || exit.ExitCode() != 130 {
				t.Fatalf("second SIGINT: %v %s", err, stderr.String())
			}
		case <-time.After(2 * time.Second):
			command.Process.Kill()
			<-done
			t.Fatal("second SIGINT waited for active batch")
		}
		counts(t, path, 0)
	})
}

func TestVerifyRejectsOrphan(t *testing.T) {
	path := fixtureDB(t, 1)
	d := openDB(t, path)
	if _, err := d.Exec("PRAGMA foreign_keys=OFF"); err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("INSERT INTO embeddings_meta(caso_id,modelo,texto_sha256,dimension,fecha_utc) VALUES(999,'fixture','hash',768,'2026-11-04T00:00:00Z')"); err != nil {
		t.Fatal(err)
	}
	if err := verify(d); err == nil || !strings.Contains(err.Error(), "huérfanos=1") {
		t.Fatalf("missing orphan integrity error: %v", err)
	}
}

func TestResumePerProfile(t *testing.T) {
	path := fixtureDB(t, 5)
	f := newOllama(t, nil)
	opt := Options{Path: path, BatchSize: 2, Limit: 3}
	nomic, bge := f.client(t, "nomic-embed-text"), f.client(t, "bge-m3")
	for _, client := range []*ollama.Client{nomic, bge} {
		stats, err := Run(context.Background(), client, opt, logger())
		if err != nil || stats.Ready != 3 {
			t.Fatal(stats, err)
		}
	}
	opt.Limit = 0
	for _, client := range []*ollama.Client{nomic, bge} {
		stats, err := Run(context.Background(), client, opt, logger())
		if err != nil || stats.Ready != 2 {
			t.Fatal(stats, err)
		}
		stats, err = Run(context.Background(), client, opt, logger())
		if err != nil || stats.Ready != 0 {
			t.Fatal(stats, err)
		}
	}
	if f.requests.Load() != 6 || f.texts.Load() != 10 {
		t.Fatal(f.requests.Load(), f.texts.Load())
	}
	d := openDB(t, path)
	for _, table := range []string{"casos_vec", "casos_vec_bge_m3"} {
		var n int
		if err := d.QueryRow("SELECT count(*) FROM " + table).Scan(&n); err != nil || n != 5 {
			t.Fatal(table, n, err)
		}
	}
	if err := verify(d); err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("UPDATE casos SET embedding_text='cambió' WHERE id=1"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	for _, client := range []*ollama.Client{nomic, bge} {
		stats, err := Run(context.Background(), client, opt, logger())
		if err != nil || stats.Ready != 1 {
			t.Fatal(stats, err)
		}
	}
}
