package feedback

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"orchestor/buscador/internal/search"
)

func TestStoreSchemaSaltAndExport(t *testing.T) {
	path := filepath.Join(t.TempDir(), "votos.db")
	a, err := Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	var journal string
	var v int
	if err = a.db.QueryRow("PRAGMA journal_mode").Scan(&journal); err != nil || journal != "wal" {
		t.Fatal(journal, err)
	}
	if err = a.db.QueryRow("PRAGMA user_version").Scan(&v); err != nil || v != SchemaVersion {
		t.Fatal(v, err)
	}
	token := "00112233445566778899aabbccddeeff"
	hash := a.Hash(token)
	if len(hash) != 64 || hash == token {
		t.Fatal("bad salted hash")
	}
	if !a.Disponible(context.Background()) {
		t.Fatal("unavailable")
	}
	c, err := a.Registrar(context.Background(), "s1", "fp1", true, hash)
	if err != nil || c.Confirmations != 1 || c.Failures != 0 {
		t.Fatal(c, err)
	}
	if _, err = a.Registrar(context.Background(), "s1", "fp1", false, hash); !errors.Is(err, ErrRepetido) {
		t.Fatal(err)
	}
	c, err = a.Registrar(context.Background(), "s1", "fp1", false, a.Hash("otro"))
	if err != nil || c.Confirmations != 1 || c.Failures != 1 {
		t.Fatal(c, err)
	}
	a.Close()
	a, err = Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer a.Close()
	if a.Hash(token) != hash {
		t.Fatal("salt changed on reopen")
	}
	var stored string
	if err = a.db.QueryRow("SELECT votante FROM votos ORDER BY id LIMIT 1").Scan(&stored); err != nil || stored != hash {
		t.Fatal(stored, err)
	}
	totals, err := a.Totales(context.Background(), []string{"s1", "missing"})
	if err != nil || totals["s1"].Confirmations != 1 || totals["s1"].Failures != 1 {
		t.Fatal(totals, err)
	}
	var out bytes.Buffer
	if err = Exportar(context.Background(), path, &out); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.String(), hash) || strings.Contains(out.String(), token) || strings.Contains(out.String(), "votante") {
		t.Fatal("identity in export")
	}
	for _, line := range strings.Split(strings.TrimSpace(out.String()), "\n") {
		var value map[string]any
		if err = json.Unmarshal([]byte(line), &value); err != nil || len(value) != 4 || value["solucion_id"] != "s1" || value["fingerprint"] != "fp1" || value["creado_utc"] == "" {
			t.Fatal(value, err)
		}
		if _, ok := value["funciono"].(bool); !ok {
			t.Fatal(value)
		}
	}
	for _, suffix := range []string{"", "-wal"} {
		raw, err := os.ReadFile(path + suffix)
		if err != nil && !os.IsNotExist(err) {
			t.Fatal(err)
		}
		if bytes.Contains(raw, []byte(token)) {
			t.Fatal("cookie plaintext on disk")
		}
	}
}
func TestStoreRollbackReadonlyAndVersion(t *testing.T) {
	path := filepath.Join(t.TempDir(), "votos.db")
	a, err := Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err = a.db.Exec(`CREATE TRIGGER romper AFTER INSERT ON votos BEGIN SELECT RAISE(ABORT,'fixture'); END;`); err != nil {
		t.Fatal(err)
	}
	if _, err = a.Registrar(context.Background(), "s1", "fp1", true, a.Hash("a")); err == nil {
		t.Fatal("write should fail")
	}
	var n int
	if err = a.db.QueryRow("SELECT count(*) FROM votos").Scan(&n); err != nil || n != 0 {
		t.Fatal(n, err)
	}
	if _, err = a.db.Exec("PRAGMA query_only=ON"); err != nil {
		t.Fatal(err)
	}
	if a.Disponible(context.Background()) {
		t.Fatal("readonly available")
	}
	a.Close()
	db, err := sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err = db.Exec("PRAGMA user_version=99"); err != nil {
		t.Fatal(err)
	}
	db.Close()
	if wrong, err := Abrir(path); err == nil {
		wrong.Close()
		t.Fatal("incompatible version accepted")
	}
	if a.Disponible(context.Background()) {
		t.Fatal("closed available")
	}
}

// B11: los votos agrupados por fingerprint, una sola consulta; sin filas
// el mapa queda vacío y con votos pagados suman por caso.
func TestTotalesPorFingerprint(t *testing.T) {
	path := filepath.Join(t.TempDir(), "votos.db")
	a, err := Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer a.Close()
	ctx := context.Background()
	for _, seat := range []struct {
		id, fp, votante string
		funciono        bool
	}{
		{"s1", "fp1", "v1", true},
		{"s2", "fp1", "v2", true},
		{"s3", "fp1", "v3", false},
		{"s4", "fp2", "v1", true},
	} {
		if _, err := a.Registrar(ctx, seat.id, seat.fp, seat.funciono, a.Hash(seat.votante)); err != nil {
			t.Fatal(err)
		}
	}
	totales, err := a.TotalesPorFingerprint(ctx, []string{"fp1", "fp2", "fp-no-votado"})
	if err != nil {
		t.Fatal(err)
	}
	if len(totales) != 2 {
		t.Fatalf(" fingerprints sin votos no deberían aparecer: %v", totales)
	}
	if got := totales["fp1"]; got.Positivos != 2 || got.Negativos != 1 {
		t.Fatalf("fp1: %+v", got)
	}
	if got := totales["fp2"]; got.Positivos != 1 || got.Negativos != 0 {
		t.Fatalf("fp2: %+v", got)
	}
	if _, err := a.TotalesPorFingerprint(ctx, nil); err != nil {
		t.Fatal(err)
	}
	satisfies := a
	var _ interface {
		TotalesPorFingerprint(context.Context, []string) (map[string]search.VotosCaso, error)
	} = satisfies
}
