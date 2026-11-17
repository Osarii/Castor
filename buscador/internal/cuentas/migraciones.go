package cuentas

import (
	"database/sql"
	"fmt"
	"time"
)

type migracion struct {
	version int
	nombre  string
	sql     string
}

var migraciones = []migracion{
	{
		version: 1,
		nombre:  "001_usuarios_y_registros",
		sql: `
		CREATE TABLE IF NOT EXISTS usuarios (
			id INTEGER PRIMARY KEY AUTOINCREMENT,
			nombre TEXT NOT NULL UNIQUE,
			rol TEXT NOT NULL CHECK(rol IN ('admin', 'probador')),
			token_hash TEXT NOT NULL UNIQUE,
			activo INTEGER NOT NULL DEFAULT 1 CHECK(activo IN (0, 1)),
			creado TEXT NOT NULL,
			ultimo_uso TEXT
		);
		CREATE INDEX IF NOT EXISTS idx_usuarios_token_hash ON usuarios(token_hash);
		CREATE INDEX IF NOT EXISTS idx_usuarios_nombre ON usuarios(nombre);

		CREATE TABLE IF NOT EXISTS registros (
			id INTEGER PRIMARY KEY AUTOINCREMENT,
			usuario_id INTEGER REFERENCES usuarios(id),
			momento TEXT NOT NULL,
			endpoint TEXT NOT NULL,
			metodo TEXT NOT NULL,
			estado INTEGER NOT NULL,
			latencia_ms REAL NOT NULL,
			bytes INTEGER NOT NULL DEFAULT 0,
			resumen TEXT NOT NULL DEFAULT '',
			prueba TEXT NOT NULL DEFAULT ''
		);
		CREATE INDEX IF NOT EXISTS idx_registros_momento ON registros(momento);
		CREATE INDEX IF NOT EXISTS idx_registros_usuario_id ON registros(usuario_id);
		CREATE INDEX IF NOT EXISTS idx_registros_prueba ON registros(prueba);
		`,
	},
	{
		version: 2,
		nombre:  "002_sesiones_proyectos_dispositivos",
		sql: `
		CREATE TABLE IF NOT EXISTS sesiones (
			usuario_id INTEGER NOT NULL REFERENCES usuarios(id),
			id TEXT NOT NULL,
			cliente_nombre TEXT NOT NULL,
			cliente_rubro TEXT,
			dispositivo_id TEXT NOT NULL,
			creada TEXT NOT NULL,
			recibida TEXT NOT NULL,
			estado TEXT NOT NULL CHECK(estado IN ('pendiente', 'aceptada', 'descartada')),
			proyecto_id TEXT,
			documento_json TEXT NOT NULL,
			PRIMARY KEY (usuario_id, id)
		);
		CREATE INDEX IF NOT EXISTS idx_sesiones_usuario_estado ON sesiones(usuario_id, estado);

		CREATE TABLE IF NOT EXISTS proyectos (
			usuario_id INTEGER NOT NULL REFERENCES usuarios(id),
			id TEXT NOT NULL,
			sesion_id TEXT NOT NULL,
			nombre TEXT NOT NULL,
			cliente TEXT NOT NULL,
			dispositivo_id TEXT NOT NULL,
			creado TEXT NOT NULL,
			datos_json TEXT NOT NULL,
			PRIMARY KEY (usuario_id, id),
			UNIQUE (usuario_id, sesion_id)
		);
		CREATE INDEX IF NOT EXISTS idx_proyectos_usuario ON proyectos(usuario_id);

		CREATE TABLE IF NOT EXISTS dispositivos (
			usuario_id INTEGER NOT NULL REFERENCES usuarios(id),
			id TEXT NOT NULL,
			nombre TEXT NOT NULL,
			sistema TEXT NOT NULL CHECK(sistema IN ('windows', 'mac')),
			ultimo_latido TEXT NOT NULL,
			PRIMARY KEY (usuario_id, id)
		);
		CREATE INDEX IF NOT EXISTS idx_dispositivos_usuario ON dispositivos(usuario_id);
		`,
	},
}

// Migrar aplica de forma numerada e idempotente las migraciones sobre la base SQLite de cuentas.
func Migrar(db *sql.DB) error {
	const tablaMigraciones = `
	CREATE TABLE IF NOT EXISTS schema_migraciones (
		version INTEGER PRIMARY KEY,
		nombre TEXT NOT NULL,
		aplicada TEXT NOT NULL
	);`
	if _, err := db.Exec(tablaMigraciones); err != nil {
		return fmt.Errorf("crear tabla de migraciones: %w", err)
	}

	ahora := time.Now().UTC().Format(timeFormat)
	for _, m := range migraciones {
		if _, err := db.Exec(m.sql); err != nil {
			return fmt.Errorf("aplicar migración %d (%s): %w", m.version, m.nombre, err)
		}
		if _, err := db.Exec(
			`INSERT OR IGNORE INTO schema_migraciones (version, nombre, aplicada) VALUES (?, ?, ?)`,
			m.version, m.nombre, ahora,
		); err != nil {
			return fmt.Errorf("registrar migración %d: %w", m.version, err)
		}
		if _, err := db.Exec(fmt.Sprintf("PRAGMA user_version = %d;", m.version)); err != nil {
			return fmt.Errorf("actualizar user_version a %d: %w", m.version, err)
		}
	}
	return nil
}

func migrar(db *sql.DB) error {
	return Migrar(db)
}
