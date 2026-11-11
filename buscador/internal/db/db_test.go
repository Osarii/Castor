package db

import (
	"database/sql"
	"fmt"
	"os"
	"strings"
	"testing"
)

func openTest(t *testing.T) *sql.DB {
	t.Helper()
	d, e := Abrir(t.TempDir() + "/test.db")
	if e != nil {
		t.Fatal(e)
	}
	t.Cleanup(func() { d.Close() })
	return d
}
func TestSchemaIdempotentAndVersion(t *testing.T) {
	p := t.TempDir() + "/x.db"
	d, e := Abrir(p)
	if e != nil {
		t.Fatal(e)
	}
	if e = d.Close(); e != nil {
		t.Fatal(e)
	}
	d, e = Abrir(p)
	if e != nil {
		t.Fatal(e)
	}
	d.Close()
	d, e = Abrir(p)
	if e != nil {
		t.Fatal(e)
	}
	if _, e = d.Exec("UPDATE esquema_version SET version=99"); e != nil {
		t.Fatal(e)
	}
	d.Close()
	if _, e = Abrir(p); e == nil || !strings.Contains(e.Error(), "incompatible") {
		t.Fatalf("se esperaba versión incompatible, got %v", e)
	}
}
func TestFTSAndDiacritics(t *testing.T) {
	d := openTest(t)
	if _, e := d.Exec("INSERT INTO casos(fingerprint,message_normalized,error_class,tool,example_sanitized,embedding_text) VALUES('fp1','Conexión inválida','NetworkError','Go','ejemplo','texto')"); e != nil {
		t.Fatal(e)
	}
	for _, q := range []string{"conexion", "Conexión"} {
		var fp string
		e := d.QueryRow("SELECT c.fingerprint FROM casos_fts f JOIN casos c ON c.id=f.rowid WHERE casos_fts MATCH ?", q).Scan(&fp)
		if e != nil || fp != "fp1" {
			t.Fatalf("búsqueda %q: fp=%q err=%v", q, fp, e)
		}
	}
}
func TestSQLiteVec(t *testing.T) {
	d := openTest(t)
	vec := make([]string, 768)
	for i := range vec {
		vec[i] = "0"
	}
	vec[0] = "1"
	v := "[" + strings.Join(vec, ",") + "]"
	if _, e := d.Exec("INSERT INTO casos_vec(rowid,embedding) VALUES(1,?)", v); e != nil {
		t.Fatal(e)
	}
	var dist float64
	if e := d.QueryRow("SELECT vec_distance_cosine(embedding,?) FROM casos_vec WHERE rowid=1", v).Scan(&dist); e != nil || dist > 0.00001 {
		t.Fatalf("dist=%v err=%v", dist, e)
	}
	if _, e := d.Exec("INSERT INTO casos_vec(rowid,embedding) VALUES(2,'[1,2]')"); e == nil {
		t.Fatal("vector de dimensión distinta fue aceptado")
	}
}
func TestTenFixtureRowsPerTable(t *testing.T) {
	d := openTest(t)
	for i := 0; i < 10; i++ {
		fp := fmt.Sprintf("fp%d", i)
		if _, e := d.Exec("INSERT INTO casos(fingerprint) VALUES(?)", fp); e != nil {
			t.Fatal(e)
		}
		if _, e := d.Exec("INSERT INTO soluciones(id,fingerprint) VALUES(?,?)", fmt.Sprintf("s%d", i), fp); e != nil {
			t.Fatal(e)
		}
		if _, e := d.Exec("INSERT INTO fuentes(id,fingerprint) VALUES(?,?)", fmt.Sprintf("f%d", i), fp); e != nil {
			t.Fatal(e)
		}
	}
}

func TestStableKeysAfterVacuum(t *testing.T) {
	d := openTest(t)
	for table, key := range map[string]string{"casos": "id", "soluciones": "rid"} {
		var primaryKey string
		if err := d.QueryRow("SELECT name FROM pragma_table_info(?) WHERE pk=1 AND type='INTEGER'", table).Scan(&primaryKey); err != nil || primaryKey != key {
			t.Fatalf("%s: primary key=%q, want %q; err=%v", table, primaryKey, key, err)
		}
	}
	for _, statement := range []string{
		"INSERT INTO casos(fingerprint,message_normalized) VALUES('discard','descartar'),('keep','Conexión estable')",
		"INSERT INTO soluciones(id,fingerprint,summary_sanitized) VALUES('discard','discard','descartar'),('keep','keep','Solución estable')",
		"DELETE FROM casos WHERE fingerprint='discard'",
		"DELETE FROM soluciones WHERE id='discard'",
	} {
		if _, err := d.Exec(statement); err != nil {
			t.Fatal(err)
		}
	}
	var caseID, solutionRID int64
	if err := d.QueryRow("SELECT id FROM casos WHERE fingerprint='keep'").Scan(&caseID); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT rid FROM soluciones WHERE id='keep'").Scan(&solutionRID); err != nil {
		t.Fatal(err)
	}
	vector := "[1," + strings.Repeat("0,", 766) + "0]"
	if _, err := d.Exec("INSERT INTO casos_vec(rowid,embedding) VALUES(?,?)", caseID, vector); err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("VACUUM"); err != nil {
		t.Fatal(err)
	}
	var keptCaseID, keptSolutionRID, vectorRowID int64
	var message, summary string
	if err := d.QueryRow("SELECT c.id,f.message_normalized FROM casos_fts f JOIN casos c ON c.id=f.rowid WHERE casos_fts MATCH 'conexion'").Scan(&keptCaseID, &message); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT s.rid,f.summary_sanitized FROM soluciones_fts f JOIN soluciones s ON s.rid=f.rowid WHERE soluciones_fts MATCH 'solucion'").Scan(&keptSolutionRID, &summary); err != nil {
		t.Fatal(err)
	}
	if err := d.QueryRow("SELECT rowid FROM casos_vec WHERE rowid=?", keptCaseID).Scan(&vectorRowID); err != nil {
		t.Fatal(err)
	}
	if keptCaseID != caseID || keptSolutionRID != solutionRID || vectorRowID != caseID || message != "Conexión estable" || summary != "Solución estable" {
		t.Fatalf("VACUUM changed links: case=%d/%d solution=%d/%d vec=%d", keptCaseID, caseID, keptSolutionRID, solutionRID, vectorRowID)
	}
}

func TestVersionOneRequiresReexport(t *testing.T) {
	path := t.TempDir() + "/v1.db"
	d, err := sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("CREATE TABLE esquema_version(version INTEGER NOT NULL); INSERT INTO esquema_version VALUES(1)"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	if _, err := Abrir(path); err == nil || !strings.Contains(err.Error(), "volver a exportar con -forzar") {
		t.Fatalf("missing reexport guidance for v1: %v", err)
	}
	d, err = sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	defer d.Close()
	var version int
	if err := d.QueryRow("SELECT version FROM esquema_version").Scan(&version); err != nil || version != 1 {
		t.Fatalf("v1 was modified: version=%d err=%v", version, err)
	}
}

func TestAbrirLectura(t *testing.T) {
	dir := t.TempDir()
	path := dir + "/lectura ?#ñ.db"
	original := dir + "/original.db"
	d, err := Abrir(original)
	if err != nil {
		t.Fatal(err)
	}
	d.Close()
	if err := os.Rename(original, path); err != nil {
		t.Fatal(err)
	}
	read, err := AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer read.Close()
	if read.Stats().MaxOpenConnections != 4 {
		t.Fatal("read pool must allow four connections")
	}
	if _, err := read.Exec("INSERT INTO casos(fingerprint) VALUES('forbidden')"); err == nil {
		t.Fatal("read-only connection allowed a write")
	}
	missing := t.TempDir() + "/missing.db"
	if d, err := AbrirLectura(missing); err == nil {
		d.Close()
		t.Fatal("missing database opened")
	}
	if _, err := os.Stat(missing); !os.IsNotExist(err) {
		t.Fatal("read-only open created a database")
	}
}
func TestAbrirLecturaRejectsVersion(t *testing.T) {
	path := t.TempDir() + "/v1.db"
	d, err := sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("CREATE TABLE esquema_version(version INTEGER); INSERT INTO esquema_version VALUES(1)"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	if d, err := AbrirLectura(path); err == nil {
		d.Close()
		t.Fatal("read-only open accepted old schema")
	}
	d, err = sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	defer d.Close()
	var version int
	if err := d.QueryRow("SELECT version FROM esquema_version").Scan(&version); err != nil || version != 1 {
		t.Fatalf("read-only open modified version: %d %v", version, err)
	}
}

func TestVersionTwoRequiresReexport(t *testing.T) {
	path := t.TempDir() + "/v2.db"
	d, err := sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := d.Exec("CREATE TABLE esquema_version(version INTEGER);INSERT INTO esquema_version VALUES(2)"); err != nil {
		t.Fatal(err)
	}
	d.Close()
	before, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	for _, open := range []func(string) (*sql.DB, error){Abrir, AbrirLectura} {
		if db, err := open(path); err == nil {
			db.Close()
			t.Fatal("v2 accepted")
		} else if !strings.Contains(err.Error(), "volver a exportar con -forzar") {
			t.Fatal(err)
		}
	}
	after, err := os.ReadFile(path)
	if err != nil || string(before) != string(after) {
		t.Fatal("v2 changed")
	}
}
