package feedback

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"database/sql"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/url"
	"os"
	"path/filepath"
	"strings"
	"time"

	_ "github.com/mattn/go-sqlite3"

	"orchestor/buscador/internal/search"
)

const SchemaVersion = 1

var ErrRepetido = errors.New("Ese votante ya votó por esa solución")

type Almacen struct {
	db  *sql.DB
	sal []byte
}
type Contadores struct {
	Confirmations int `json:"confirmations"`
	Failures      int `json:"failures"`
}
type Voto struct {
	SolucionID  string `json:"solucion_id"`
	Fingerprint string `json:"fingerprint"`
	Funciono    bool   `json:"funciono"`
	CreadoUTC   string `json:"creado_utc"`
}

func conectar(ruta, modo string) (*sql.DB, error) {
	absoluta, err := filepath.Abs(ruta)
	if err != nil {
		return nil, err
	}
	u := url.URL{Scheme: "file", Path: absoluta}
	q := u.Query()
	q.Set("mode", modo)
	q.Set("_busy_timeout", "3000")
	q.Set("_txlock", "immediate")
	u.RawQuery = q.Encode()
	db, err := sql.Open("sqlite3", u.String())
	if err != nil {
		return nil, err
	}
	db.SetMaxOpenConns(1)
	return db, nil
}
func version(db *sql.DB) (int, error) {
	var v int
	err := db.QueryRow("PRAGMA user_version").Scan(&v)
	return v, err
}

func Abrir(ruta string) (*Almacen, error) {
	if ruta == "" {
		return nil, errors.New("CASTOR_VOTOS_DB no está configurado")
	}
	// La versión se verifica antes de cualquier PRAGMA que escriba en un archivo existente.
	file, err := os.OpenFile(ruta, os.O_RDWR|os.O_CREATE, 0600)
	if err != nil {
		return nil, err
	}
	if err = file.Close(); err != nil {
		return nil, err
	}
	db, err := conectar(ruta, "rw")
	if err != nil {
		return nil, err
	}
	ok := false
	defer func() {
		if !ok {
			db.Close()
		}
	}()
	v, err := version(db)
	if err != nil {
		return nil, err
	}
	if v != 0 && v != SchemaVersion {
		return nil, fmt.Errorf("Versión de votos incompatible: %d", v)
	}
	if v == 0 {
		var n int
		if err = db.QueryRow("SELECT count(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'").Scan(&n); err != nil {
			return nil, err
		}
		if n != 0 {
			return nil, errors.New("La base no es una base de votos vacía")
		}
	}
	var journal string
	if err = db.QueryRow("PRAGMA journal_mode=WAL").Scan(&journal); err != nil {
		return nil, err
	}
	if journal != "wal" {
		return nil, errors.New("No se pudo activar WAL")
	}
	tx, err := db.Begin()
	if err != nil {
		return nil, err
	}
	defer tx.Rollback()
	if _, err = tx.Exec(`CREATE TABLE IF NOT EXISTS votos (
 id INTEGER PRIMARY KEY, solucion_id TEXT NOT NULL, fingerprint TEXT NOT NULL,
 funciono INTEGER NOT NULL CHECK(funciono IN (0,1)), votante TEXT NOT NULL, creado_utc TEXT NOT NULL,
 UNIQUE(solucion_id,votante));
 CREATE TABLE IF NOT EXISTS configuracion (id INTEGER PRIMARY KEY CHECK(id=1),sal BLOB NOT NULL);
 PRAGMA user_version=1;`); err != nil {
		return nil, err
	}
	sal := make([]byte, 32)
	if _, err = rand.Read(sal); err != nil {
		return nil, err
	}
	if _, err = tx.Exec("INSERT OR IGNORE INTO configuracion(id,sal) VALUES(1,?)", sal); err != nil {
		return nil, err
	}
	if err = tx.QueryRow("SELECT sal FROM configuracion WHERE id=1").Scan(&sal); err != nil {
		return nil, err
	}
	if len(sal) != 32 {
		return nil, errors.New("Sal local de votos inválida")
	}
	if err = tx.Commit(); err != nil {
		return nil, err
	}
	ok = true
	return &Almacen{db: db, sal: sal}, nil
}
func (a *Almacen) Close() error { return a.db.Close() }
func (a *Almacen) Hash(cookie string) string {
	h := sha256.New()
	h.Write(a.sal)
	h.Write([]byte(cookie))
	return hex.EncodeToString(h.Sum(nil))
}
func (a *Almacen) Disponible(ctx context.Context) bool {
	if a == nil {
		return false
	}
	tx, err := a.db.BeginTx(ctx, nil)
	if err != nil {
		return false
	}
	defer tx.Rollback()
	// Un UPDATE revertido comprueba escritura, incluso si la conexión permite sólo lectura.
	_, err = tx.ExecContext(ctx, "UPDATE configuracion SET sal=sal WHERE id=1")
	return err == nil
}
func (a *Almacen) Registrar(ctx context.Context, id, fp string, funciono bool, votante string) (Contadores, error) {
	tx, err := a.db.BeginTx(ctx, nil)
	if err != nil {
		return Contadores{}, err
	}
	defer tx.Rollback()
	result, err := tx.ExecContext(ctx, `INSERT INTO votos(solucion_id,fingerprint,funciono,votante,creado_utc) VALUES(?,?,?,?,?) ON CONFLICT(solucion_id,votante) DO NOTHING`, id, fp, funciono, votante, time.Now().UTC().Format(time.RFC3339Nano))
	if err != nil {
		return Contadores{}, err
	}
	n, err := result.RowsAffected()
	if err != nil {
		return Contadores{}, err
	}
	if n == 0 {
		return Contadores{}, ErrRepetido
	}
	var c Contadores
	if err = tx.QueryRowContext(ctx, "SELECT COALESCE(sum(funciono),0),COALESCE(sum(1-funciono),0) FROM votos WHERE solucion_id=?", id).Scan(&c.Confirmations, &c.Failures); err != nil {
		return c, err
	}
	return c, tx.Commit()
}
func (a *Almacen) Totales(ctx context.Context, ids []string) (map[string]Contadores, error) {
	out := map[string]Contadores{}
	if len(ids) == 0 {
		return out, nil
	}
	marks := make([]string, len(ids))
	args := make([]any, len(ids))
	for i, id := range ids {
		marks[i] = "?"
		args[i] = id
	}
	rows, err := a.db.QueryContext(ctx, "SELECT solucion_id,sum(funciono),sum(1-funciono) FROM votos WHERE solucion_id IN ("+strings.Join(marks, ",")+") GROUP BY solucion_id", args...)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	for rows.Next() {
		var id string
		var c Contadores
		if err = rows.Scan(&id, &c.Confirmations, &c.Failures); err != nil {
			return nil, err
		}
		out[id] = c
	}
	return out, rows.Err()
}

// TotalesPorFingerprint agrupa los votos por fingerprint (caso) con una sola
// consulta. Es lo que consume el ajuste de ranking en search (VotosRanking),
// así que nunca escribe ni depende de que la base acepte escritura.
func (a *Almacen) TotalesPorFingerprint(ctx context.Context, fingerprint []string) (map[string]search.VotosCaso, error) {
	out := map[string]search.VotosCaso{}
	if len(fingerprint) == 0 {
		return out, nil
	}
	marks := make([]string, len(fingerprint))
	args := make([]any, len(fingerprint))
	for i, fp := range fingerprint {
		marks[i] = "?"
		args[i] = fp
	}
	rows, err := a.db.QueryContext(ctx, "SELECT fingerprint,sum(funciono),sum(1-funciono) FROM votos WHERE fingerprint IN ("+strings.Join(marks, ",")+") GROUP BY fingerprint", args...)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	for rows.Next() {
		var fp string
		var v search.VotosCaso
		if err = rows.Scan(&fp, &v.Positivos, &v.Negativos); err != nil {
			return nil, err
		}
		out[fp] = v
	}
	return out, rows.Err()
}
func Exportar(ctx context.Context, ruta string, out io.Writer) error {
	if ruta == "" {
		return errors.New("CASTOR_VOTOS_DB no está configurado")
	}
	db, err := conectar(ruta, "ro")
	if err != nil {
		return err
	}
	defer db.Close()
	v, err := version(db)
	if err != nil {
		return err
	}
	if v != SchemaVersion {
		return errors.New("Versión de votos incompatible")
	}
	rows, err := db.QueryContext(ctx, "SELECT solucion_id,fingerprint,funciono,creado_utc FROM votos ORDER BY id")
	if err != nil {
		return err
	}
	defer rows.Close()
	enc := json.NewEncoder(out)
	for rows.Next() {
		var voto Voto
		if err = rows.Scan(&voto.SolucionID, &voto.Fingerprint, &voto.Funciono, &voto.CreadoUTC); err != nil {
			return err
		}
		if err = enc.Encode(voto); err != nil {
			return err
		}
	}
	return rows.Err()
}
