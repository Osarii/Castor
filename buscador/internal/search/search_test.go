package search

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"net/http"
	"net/http/httptest"
	"os/exec"
	"path/filepath"
	"reflect"
	"strings"
	"sync"
	"testing"
	"time"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
)

type embedderFunc func(context.Context, string) ([]float32, error)

func (f embedderFunc) EmbedQuery(ctx context.Context, text string) ([]float32, error) {
	return f(ctx, text)
}
func queryVector(context.Context, string) ([]float32, error) {
	v := make([]float32, 768)
	v[0] = 1
	return v, nil
}

func fixtureDB(t testing.TB, count int) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "fixture.db")
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	tx, err := d.Begin()
	if err != nil {
		t.Fatal(err)
	}
	for id := 1; id <= count; id++ {
		code, message := fmt.Sprintf("E%04d", id), "archivo módulo general"
		switch id {
		case 1:
			code, message = "TS2307", "Importación de módulo ausente"
		case 2:
			message = strings.Repeat("TS2307 ", 15)
		case 3:
			message = "Conexión inválida al servidor"
		case 4:
			message = "Salida inusual"
		case 5:
			message = "Objeto extraviado"
		case 6:
			message = "Huérfano general"
		}
		fp := fmt.Sprintf("%064x", id)
		if _, err := tx.Exec("INSERT INTO casos(id,fingerprint,tool,error_class,error_code,message_normalized,example_sanitized,embedding_text) VALUES(?,?,'node','RuntimeError',?,?,?,?)", id, fp, code, message, "ejemplo sanitizado", message); err != nil {
			t.Fatal(err)
		}
		if id != 6 {
			summary := "Reiniciar entorno general"
			if id == 4 {
				summary = "quasar recuperación exclusiva"
			}
			if _, err := tx.Exec("INSERT INTO soluciones(rid,id,fingerprint,summary_sanitized,modules,confirmations,failures,locally_reviewed,verified_by_runtime) VALUES(?,?,?,?,?,1,0,1,0)", id, fmt.Sprintf("s%d", id), fp, summary, `["node"]`); err != nil {
				t.Fatal(err)
			}
		}
		if _, err := tx.Exec("INSERT INTO fuentes(id,fingerprint,url,title,verified) VALUES(?,?,?,'Referencia',1)", fmt.Sprintf("f%d", id), fp, "https://example.invalid/reference"); err != nil {
			t.Fatal(err)
		}
		v := make([]float32, 768)
		v[1] = 1
		if id == 5 {
			v[1] = 0
			v[0] = 1
		}
		blob, err := vec.SerializeFloat32(v)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := tx.Exec("INSERT INTO casos_vec(rowid,embedding) VALUES(?,?)", id, blob); err != nil {
			t.Fatal(err)
		}
		if _, err := tx.Exec("INSERT INTO embeddings_meta(caso_id,modelo,texto_sha256,dimension,fecha_utc) VALUES(?,'nomic-embed-text','fixture',768,'2026-11-04T00:00:00Z')", id); err != nil {
			t.Fatal(err)
		}
	}
	for rid := count + 1; rid <= count+2; rid++ {
		if _, err := tx.Exec("INSERT INTO soluciones(rid,id,fingerprint,summary_sanitized,confirmations,failures) VALUES(?,?,?,'Ajustar configuración',?,?)", rid, fmt.Sprintf("s%d", rid), fmt.Sprintf("%064x", 1), 10+(rid-count-1)*2, 2+(rid-count-1)*2); err != nil {
			t.Fatal(err)
		}
	}
	if err := tx.Commit(); err != nil {
		t.Fatal(err)
	}
	if err := d.Close(); err != nil {
		t.Fatal(err)
	}
	return path
}

func reader(t testing.TB, path string) *sql.DB {
	t.Helper()
	d, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { d.Close() })
	return d
}
func update(t *testing.T, path string, queries ...string) {
	t.Helper()
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer d.Close()
	for _, q := range queries {
		if _, err := d.Exec(q); err != nil {
			t.Fatal(err)
		}
	}
}
func find(cases []Caso, id int64) *Caso {
	for i := range cases {
		if cases[i].ID == id {
			return &cases[i]
		}
	}
	return nil
}

func TestExactAndLexical(t *testing.T) {
	path := fixtureDB(t, 30)
	m := Nuevo(reader(t, path), nil, Opciones{})
	result, err := m.Buscar(context.Background(), Consulta{Texto: "TS2307"})
	if err != nil || len(result.Casos) == 0 || result.Casos[0].ID != 1 || result.Casos[0].Rangos["exacto"] != 1 {
		t.Fatalf("exact match did not win: %+v err=%v", result, err)
	}
	for _, tc := range []struct {
		q  string
		id int64
	}{{"conexion", 3}, {"quasar", 4}, {strings.ToUpper(fmt.Sprintf("%064x", 10)), 10}} {
		result, err := m.Buscar(context.Background(), Consulta{Texto: tc.q})
		if err != nil || find(result.Casos, tc.id) == nil {
			t.Fatalf("query %q missed %d: %+v err=%v", tc.q, tc.id, result, err)
		}
	}
	result, err = m.Buscar(context.Background(), Consulta{Texto: "E0006", K: 1})
	if err != nil || len(result.Casos) != 1 || result.Casos[0].ID != 6 || result.Casos[0].Soluciones == nil || len(result.Casos[0].Soluciones) != 0 {
		t.Fatalf("case without solutions: %+v %v", result, err)
	}
	encoded, err := json.Marshal(result)
	if err != nil || !bytes.Contains(encoded, []byte(`"soluciones":[]`)) {
		t.Fatalf("empty solutions not JSON []: %s %v", encoded, err)
	}
	result, err = m.Buscar(context.Background(), Consulta{Texto: "TS2307", K: 1})
	if err != nil {
		t.Fatal(err)
	}
	got := []int64{}
	for _, s := range result.Casos[0].Soluciones {
		got = append(got, s.RID)
	}
	if !reflect.DeepEqual(got, []int64{31, 32, 1}) || len(result.Casos[0].Fuentes) != 1 {
		t.Fatalf("related records: solutions=%v sources=%v", got, result.Casos[0].Fuentes)
	}
}

func TestQuerySanitizationAndK(t *testing.T) {
	path := fixtureDB(t, 30)
	d := reader(t, path)
	m := Nuevo(d, nil, Opciones{})
	for _, q := range []string{`"`, "a AND b", "NEAR(x y)", `NEAR( "foo`, "message_normalized:foo", "foo*", "-bar", "^baz", "()", `'; DROP TABLE casos; --`, strings.Repeat("á", 2000)} {
		result, err := m.Buscar(context.Background(), Consulta{Texto: q})
		if err != nil {
			t.Errorf("query %q failed: %v", q, err)
		}
		state := result.Canales["lexico"]
		if q == `"` || q == "()" {
			if state.Usado || state.Motivo != "sin palabras en la consulta" {
				t.Errorf("query %q should skip lexical search: %+v", q, state)
			}
		} else if !state.Usado || strings.Contains(strings.ToLower(state.Motivo), "error") {
			t.Errorf("query %q disabled or broke lexical search: %+v", q, state)
		}
		for _, c := range result.Casos {
			if c.ID < 1 || c.ID > 30 {
				t.Errorf("invalid result: %+v", c)
			}
		}
	}
	var count int
	if err := d.QueryRow("SELECT count(*) FROM casos").Scan(&count); err != nil || count != 30 {
		t.Fatalf("fixture damaged: %d %v", count, err)
	}
	for k, want := range map[int]int{-1: 1, 0: 5, 1: 1, 21: 20} {
		result, err := m.Buscar(context.Background(), Consulta{Texto: "general", K: k})
		if err != nil || len(result.Casos) != want {
			t.Errorf("k=%d got=%d want=%d err=%v", k, len(result.Casos), want, err)
		}
	}
	for _, q := range []string{"", "   ", strings.Repeat("á", 2001)} {
		if _, err := m.Buscar(context.Background(), Consulta{Texto: q}); err == nil {
			t.Error("invalid query accepted")
		}
	}
	if got := matchText("a AND b"); got != `"AND"` {
		t.Fatalf("unquoted operator: %s", got)
	}
	if len(strings.Split(matchText(strings.Repeat("word ", 50)), " OR ")) != 32 {
		t.Fatal("lexical term limit failed")
	}
	if len(codes(strings.Repeat("TS2307 ", 5))) != 1 || len(codes(strings.Repeat("A", 65))) != 0 || len(codes("aa abcd")) != 0 {
		t.Fatal("code constraints failed")
	}
	tokens := []string{}
	for i := 0; i < 30; i++ {
		tokens = append(tokens, fmt.Sprintf("E%03d", i))
	}
	if len(codes(strings.Join(tokens, " "))) != 20 {
		t.Fatal("exact token limit failed")
	}
}

func TestLexicalQueryDoesNotFilterColumn(t *testing.T) {
	path := fixtureDB(t, 30)
	update(t, path, "UPDATE casos SET example_sanitized='foo' WHERE id=7")
	m := Nuevo(reader(t, path), nil, Opciones{})
	result, err := m.Buscar(context.Background(), Consulta{Texto: "message_normalized:foo"})
	if err != nil {
		t.Fatal(err)
	}
	c := find(result.Casos, 7)
	if c == nil {
		t.Fatalf("column-like input excluded example_sanitized match: cases=%+v lexical=%+v", result.Casos, result.Canales["lexico"])
	}
	if c.Rangos["lexico"] == 0 || c.Ejemplo != "foo" || strings.Contains(c.Mensaje, "foo") {
		t.Fatalf("expected foo only in example_sanitized, found by lexical search: %+v", c)
	}
}

func TestSemanticAndCoverage(t *testing.T) {
	path := fixtureDB(t, 30)
	d := reader(t, path)
	m := Nuevo(d, embedderFunc(queryVector), Opciones{})
	result, err := m.Buscar(context.Background(), Consulta{Texto: "galaxia", K: 1})
	if err != nil || len(result.Casos) != 1 || result.Casos[0].ID != 5 || !result.Canales["semantico"].Usado {
		t.Fatalf("semantic miss: %+v err=%v", result, err)
	}
	update(t, path, "DELETE FROM casos_vec WHERE rowid>3", "DELETE FROM embeddings_meta WHERE caso_id>3")
	result, err = m.Buscar(context.Background(), Consulta{Texto: "conexion"})
	if err != nil || !result.Canales["semantico"].Usado || !strings.Contains(result.Canales["semantico"].Motivo, "cobertura 3/30") {
		t.Fatalf("missing coverage: %+v %v", result.Canales, err)
	}
	update(t, path, "UPDATE embeddings_meta SET modelo='other'")
	result, err = m.Buscar(context.Background(), Consulta{Texto: "conexion"})
	if err != nil || !result.Canales["semantico"].Usado || !strings.Contains(result.Canales["semantico"].Motivo, "modelo distinto") {
		t.Fatalf("missing model warning: %+v %v", result.Canales, err)
	}
}

func TestDegradationAndTimeout(t *testing.T) {
	for _, kind := range []string{"nil", "failure", "deadline", "empty", "slow", "invalid vector"} {
		t.Run(kind, func(t *testing.T) {
			path := fixtureDB(t, 30)
			var emb Embedder = embedderFunc(queryVector)
			finished := make(chan struct{})
			switch kind {
			case "nil":
				emb = nil
			case "failure":
				emb = embedderFunc(func(context.Context, string) ([]float32, error) { return nil, errors.New("fixture") })
			case "deadline":
				emb = embedderFunc(func(context.Context, string) ([]float32, error) { return nil, context.DeadlineExceeded })
			case "empty":
				update(t, path, "DELETE FROM casos_vec", "DELETE FROM embeddings_meta")
			case "invalid vector":
				emb = embedderFunc(func(context.Context, string) ([]float32, error) { return []float32{1}, nil })
			case "slow":
				emb = embedderFunc(func(context.Context, string) ([]float32, error) {
					defer close(finished)
					time.Sleep(300 * time.Millisecond)
					return queryVector(context.Background(), "")
				})
			}
			timeout := time.Second
			if kind == "slow" {
				timeout = 100 * time.Millisecond
			}
			m := Nuevo(reader(t, path), emb, Opciones{Timeout: timeout})
			start := time.Now()
			result, err := m.Buscar(context.Background(), Consulta{Texto: "conexion"})
			elapsed := time.Since(start)
			if err != nil || find(result.Casos, 3) == nil {
				t.Fatalf("degraded search lost lexical result: %+v %v", result, err)
			}
			state := result.Canales["semantico"]
			switch kind {
			case "nil":
				if state.Usado || state.Motivo != "sin embedder" {
					t.Fatalf("state=%+v", state)
				}
			case "failure":
				if state.Usado || state.Motivo != "error del embedder" {
					t.Fatalf("state=%+v", state)
				}
			case "deadline":
				if state.Usado || state.Motivo != "timeout" {
					t.Fatalf("state=%+v", state)
				}
			case "empty":
				if !state.Usado || !strings.Contains(state.Motivo, "casos_vec vacía") || !strings.Contains(state.Motivo, "cobertura 0/30") {
					t.Fatalf("state=%+v", state)
				}
			case "invalid vector":
				if state.Usado || state.Motivo != "vector de consulta inválido" {
					t.Fatalf("state=%+v", state)
				}
			case "slow":
				if state.Usado || state.Motivo != "timeout" || elapsed > timeout+75*time.Millisecond {
					t.Fatalf("state=%+v elapsed=%v", state, elapsed)
				}
				<-finished
			}
		})
	}
}

func TestWeightedRRFAndTies(t *testing.T) {
	m := Nuevo(nil, nil, Opciones{})
	outputs := [3]salidaCanal{
		{casos: []Caso{{ID: 4}, {ID: 1}}, estado: EstadoCanal{Usado: true}},
		{casos: []Caso{{ID: 2}, {ID: 1}, {ID: 3}}, estado: EstadoCanal{Usado: true}},
		{casos: []Caso{{ID: 3}, {ID: 1}, {ID: 2}}, estado: EstadoCanal{Usado: true}},
	}
	want := map[int64]float64{1: 13.0 / 62, 4: 10.0 / 61, 2: 2.0/61 + 1.0/63, 3: 2.0/63 + 1.0/61}
	cases := m.fusionar(outputs, 4)
	for i, c := range cases {
		if math.Abs(c.Score-want[c.ID]) > 1e-9 {
			t.Errorf("id=%d score=%g want=%g", c.ID, c.Score, want[c.ID])
		}
		if i > 0 && cases[i-1].Score < c.Score {
			t.Error("scores not descending")
		}
	}
	if cases[0].ID != 1 || cases[1].ID != 4 || cases[0].Rangos["semantico"] != 2 {
		t.Fatalf("wrong fusion: %+v", cases)
	}
	m = Nuevo(nil, nil, Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1}})
	outputs = [3]salidaCanal{{casos: []Caso{{ID: 2}}, estado: EstadoCanal{Usado: true}}, {casos: []Caso{{ID: 1}}, estado: EstadoCanal{Usado: true}}, {}}
	cases = m.fusionar(outputs, 2)
	if cases[0].ID != 1 || cases[1].ID != 2 || cases[0].Score != cases[1].Score {
		t.Fatalf("tie not ordered by ID: %+v", cases)
	}
}

func TestParallelChannels(t *testing.T) {
	m := Nuevo(reader(t, fixtureDB(t, 30)), nil, Opciones{})
	var mutex sync.Mutex
	connections := map[*sql.Conn]bool{}
	for i := range m.canales {
		id := int64(i + 1)
		m.canales[i] = func(ctx context.Context, conn *sql.Conn, _ string) (salidaCanal, error) {
			mutex.Lock()
			connections[conn] = true
			mutex.Unlock()
			timer := time.NewTimer(200 * time.Millisecond)
			defer timer.Stop()
			select {
			case <-timer.C:
			case <-ctx.Done():
				return salidaCanal{}, ctx.Err()
			}
			return salidaCanal{casos: []Caso{{ID: id, Fingerprint: fmt.Sprintf("%064x", id)}}, estado: EstadoCanal{Usado: true}}, nil
		}
	}
	start := time.Now()
	result, err := m.Buscar(context.Background(), Consulta{Texto: "test"})
	elapsed := time.Since(start)
	if err != nil || len(result.Casos) != 3 || elapsed >= 400*time.Millisecond || len(connections) != 3 {
		t.Fatalf("channels not parallel: %v connections=%d err=%v", elapsed, len(connections), err)
	}
}

func TestConcurrentSearchAndDatabaseFailures(t *testing.T) {
	path := fixtureDB(t, 30)
	d := reader(t, path)
	m := Nuevo(d, embedderFunc(queryVector), Opciones{})
	var group sync.WaitGroup
	for i := 0; i < 8; i++ {
		group.Add(1)
		go func() {
			defer group.Done()
			result, err := m.Buscar(context.Background(), Consulta{Texto: "TS2307", K: 1})
			if err != nil || len(result.Casos) != 1 || result.Casos[0].ID != 1 {
				t.Errorf("concurrent search: %+v %v", result, err)
			}
		}()
	}
	group.Wait()
	d.Close()
	if _, err := m.Buscar(context.Background(), Consulta{Texto: "TS2307"}); err == nil {
		t.Fatal("three database errors did not fail search")
	}
	d = reader(t, path)
	update(t, path, "DROP TABLE casos_fts")
	result, err := Nuevo(d, embedderFunc(queryVector), Opciones{}).Buscar(context.Background(), Consulta{Texto: "TS2307"})
	if err != nil || find(result.Casos, 1) == nil || result.Canales["lexico"].Motivo != "error de base de datos" {
		t.Fatalf("one DB channel failure was fatal: %+v %v", result, err)
	}
}

func TestBuscarCLI(t *testing.T) {
	path := fixtureDB(t, 30)
	binary := filepath.Join(t.TempDir(), "buscar")
	ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
	defer cancel()
	build := exec.CommandContext(ctx, "go", "build", "-tags", "sqlite_fts5", "-o", binary, "../../cmd/buscar")
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build CLI: %v %s", err, output)
	}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "fixture unavailable", 400) }))
	defer server.Close()
	for _, disabled := range []bool{true, false} {
		args := []string{"-db", path, "-q", "TS2307", "-k", "1", "-timeout", "1s"}
		if disabled {
			args = append(args, "-sin-semantica")
		} else {
			args = append(args, "-ollama", server.URL)
		}
		command := exec.CommandContext(ctx, binary, args...)
		var stdout, stderr bytes.Buffer
		command.Stdout, command.Stderr = &stdout, &stderr
		if err := command.Run(); err != nil {
			t.Fatalf("CLI: %v %s", err, stderr.String())
		}
		var result Resultado
		if err := json.Unmarshal(stdout.Bytes(), &result); err != nil || len(result.Casos) != 1 || result.Casos[0].ID != 1 || result.Canales["semantico"].Usado {
			t.Fatalf("CLI result: %s %v", stdout.String(), err)
		}
		if !json.Valid(bytes.TrimSpace(stderr.Bytes())) || strings.Contains(stderr.String(), "TS2307") {
			t.Fatalf("CLI logging: %s", stderr.String())
		}
		if disabled {
			t.Logf("Ejemplo cmd/buscar sobre fixture:\n%s", stdout.String())
		}
	}
}

func BenchmarkBuscar(b *testing.B) {
	path := fixtureDB(b, 3562)
	m := Nuevo(reader(b, path), embedderFunc(queryVector), Opciones{})
	b.ReportAllocs()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		result, err := m.Buscar(context.Background(), Consulta{Texto: "TS2307 conexión módulo", K: 5})
		if err != nil || len(result.Casos) == 0 {
			b.Fatalf("benchmark search: %v", err)
		}
	}
}
