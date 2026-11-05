package db

import (
	"database/sql"
	"fmt"
	"net/url"
	"os"
	"path/filepath"

	"github.com/asg017/sqlite-vec-go-bindings/cgo"
	_ "github.com/mattn/go-sqlite3"
)

const SchemaVersion = 3

func Abrir(ruta string) (*sql.DB, error) {
	vec.Auto()
	db, err := sql.Open("sqlite3", ruta)
	if err != nil {
		return nil, fmt.Errorf("abrir SQLite: %w", err)
	}
	db.SetMaxOpenConns(1)
	if err = db.Ping(); err != nil {
		db.Close()
		return nil, fmt.Errorf("conectar SQLite: %w", err)
	}
	var exists int
	_ = db.QueryRow(`SELECT count(*) FROM sqlite_master WHERE type='table' AND name='esquema_version'`).Scan(&exists)
	if exists == 1 {
		var version int
		if err = db.QueryRow(`SELECT version FROM esquema_version LIMIT 1`).Scan(&version); err != nil {
			db.Close()
			return nil, fmt.Errorf("leer versión del esquema: %w", err)
		}
		if version != SchemaVersion {
			db.Close()
			return nil, fmt.Errorf("versión de esquema incompatible: base=%d, requerida=%d; hay que volver a exportar con -forzar", version, SchemaVersion)
		}
		return db, nil
	}
	if _, err = os.Stat(ruta); err == nil && ruta != ":memory:" {
		var tables int
		if e := db.QueryRow(`SELECT count(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'`).Scan(&tables); e == nil && tables > 0 {
			db.Close()
			return nil, fmt.Errorf("la base existente no tiene versión de esquema; no se aplican migraciones")
		}
	}
	if _, err = db.Exec(schema); err != nil {
		db.Close()
		return nil, fmt.Errorf("crear esquema local (compruebe FTS5 y sqlite-vec): %w", err)
	}
	return db, nil
}

const schema = `
CREATE TABLE esquema_version (version INTEGER NOT NULL);
CREATE TABLE exportacion (id INTEGER PRIMARY KEY, fecha_utc TEXT NOT NULL, conteos_json TEXT NOT NULL, version_esquema INTEGER NOT NULL);
INSERT INTO esquema_version VALUES (3);
CREATE TABLE casos (id INTEGER PRIMARY KEY, fingerprint TEXT NOT NULL UNIQUE, tool TEXT, error_class TEXT, error_code TEXT, message_normalized TEXT, example_sanitized TEXT, first_seen_at TEXT, last_seen_at TEXT, seen_count INTEGER, provenance TEXT, review_status TEXT, embedding_text TEXT, embedding BLOB, created_at TEXT);
CREATE TABLE embeddings_meta (caso_id INTEGER NOT NULL REFERENCES casos(id), modelo TEXT NOT NULL, texto_sha256 TEXT NOT NULL, dimension INTEGER NOT NULL, fecha_utc TEXT NOT NULL, PRIMARY KEY(caso_id,modelo));
CREATE INDEX casos_error_code_idx ON casos(error_code);
CREATE TABLE soluciones (rid INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, fingerprint TEXT, summary_sanitized TEXT, modules TEXT, run_id TEXT, confirmations INTEGER, failures INTEGER, origin TEXT, locally_reviewed INTEGER, verified_by_runtime INTEGER, created_at TEXT, updated_at TEXT);
CREATE INDEX soluciones_fingerprint_idx ON soluciones(fingerprint);
CREATE TABLE fuentes (id TEXT PRIMARY KEY, fingerprint TEXT, url TEXT, title TEXT, excerpt TEXT, source_type TEXT, retrieved_at TEXT, verified INTEGER);
CREATE INDEX fuentes_fingerprint_idx ON fuentes(fingerprint);
CREATE VIRTUAL TABLE casos_fts USING fts5(message_normalized, example_sanitized, error_class, tool, embedding_text, content='casos', content_rowid='id', tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER casos_ai AFTER INSERT ON casos BEGIN INSERT INTO casos_fts(rowid,message_normalized,example_sanitized,error_class,tool,embedding_text) VALUES(new.id,new.message_normalized,new.example_sanitized,new.error_class,new.tool,new.embedding_text); END;
CREATE TRIGGER casos_ad AFTER DELETE ON casos BEGIN INSERT INTO casos_fts(casos_fts,rowid,message_normalized,example_sanitized,error_class,tool,embedding_text) VALUES('delete',old.id,old.message_normalized,old.example_sanitized,old.error_class,old.tool,old.embedding_text); END;
CREATE TRIGGER casos_au AFTER UPDATE ON casos BEGIN INSERT INTO casos_fts(casos_fts,rowid,message_normalized,example_sanitized,error_class,tool,embedding_text) VALUES('delete',old.id,old.message_normalized,old.example_sanitized,old.error_class,old.tool,old.embedding_text); INSERT INTO casos_fts(rowid,message_normalized,example_sanitized,error_class,tool,embedding_text) VALUES(new.id,new.message_normalized,new.example_sanitized,new.error_class,new.tool,new.embedding_text); END;
CREATE VIRTUAL TABLE soluciones_fts USING fts5(summary_sanitized, content='soluciones', content_rowid='rid', tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER soluciones_ai AFTER INSERT ON soluciones BEGIN INSERT INTO soluciones_fts(rowid,summary_sanitized) VALUES(new.rid,new.summary_sanitized); END;
CREATE TRIGGER soluciones_ad AFTER DELETE ON soluciones BEGIN INSERT INTO soluciones_fts(soluciones_fts,rowid,summary_sanitized) VALUES('delete',old.rid,old.summary_sanitized); END;
CREATE TRIGGER soluciones_au AFTER UPDATE ON soluciones BEGIN INSERT INTO soluciones_fts(soluciones_fts,rowid,summary_sanitized) VALUES('delete',old.rid,old.summary_sanitized); INSERT INTO soluciones_fts(rowid,summary_sanitized) VALUES(new.rid,new.summary_sanitized); END;
-- casos_vec.rowid = casos.id; el INTEGER PRIMARY KEY conserva el vínculo tras VACUUM.
CREATE VIRTUAL TABLE casos_vec USING vec0(embedding float[768]);
-- casos_vec_bge_m3.rowid = casos.id.
CREATE VIRTUAL TABLE casos_vec_bge_m3 USING vec0(embedding float[1024]);
`

// AbrirLectura validates an existing database without creating or modifying it.
func AbrirLectura(ruta string) (*sql.DB, error) {
	path, err := filepath.Abs(ruta)
	if err != nil {
		return nil, fmt.Errorf("ruta de SQLite: %w", err)
	}
	uri := url.URL{Scheme: "file", Path: path}
	uri.RawQuery = "mode=ro"
	vec.Auto()
	d, err := sql.Open("sqlite3", uri.String())
	if err != nil {
		return nil, fmt.Errorf("abrir SQLite de lectura: %w", err)
	}
	d.SetMaxOpenConns(4)
	d.SetMaxIdleConns(4)
	var version int
	if err = d.QueryRow("SELECT version FROM esquema_version LIMIT 1").Scan(&version); err != nil {
		d.Close()
		return nil, fmt.Errorf("leer versión del esquema en solo lectura: %w", err)
	}
	if version != SchemaVersion {
		d.Close()
		return nil, fmt.Errorf("versión de esquema incompatible: base=%d, requerida=%d; hay que volver a exportar con -forzar", version, SchemaVersion)
	}
	return d, nil
}
