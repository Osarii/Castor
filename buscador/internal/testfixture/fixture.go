package testfixture

import (
	"fmt"
	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
	"path/filepath"
	"strings"
	"testing"
)

func Crear(t testing.TB, count int) string {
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
