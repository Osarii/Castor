package cuentas

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"log/slog"
	"net/url"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"

	_ "github.com/mattn/go-sqlite3"
)

const (
	defaultBufferSize = 2048
	timeFormat        = time.RFC3339Nano
)

// Almacen gestiona la base de datos SQLite de cuentas y registros.
type Almacen struct {
	db       *sql.DB
	log      *slog.Logger
	asyncCh  chan Registro
	wg       sync.WaitGroup
	cancel   context.CancelFunc
	workerMu sync.Mutex
	closed   bool
}

func parseTime(s string) (time.Time, error) {
	if s == "" {
		return time.Time{}, errors.New("cadena de tiempo vacía")
	}
	if t, err := time.Parse(time.RFC3339Nano, s); err == nil {
		return t.UTC(), nil
	}
	if t, err := time.Parse(time.RFC3339, s); err == nil {
		return t.UTC(), nil
	}
	return time.Parse("2006-01-02 15:04:05", s)
}

// Abrir abre la base de datos SQLite en la ruta indicada, aplica la migración idempotente y
// arranca el trabajador en segundo plano para el registro asíncrono.
func Abrir(ruta string, logger *slog.Logger) (*Almacen, error) {
	if ruta == "" {
		ruta = "castor-cuentas.db"
	}
	if logger == nil {
		logger = slog.New(slog.NewJSONHandler(os.Stderr, nil))
	}

	dir := filepath.Dir(ruta)
	if dir != "" && dir != "." {
		if err := os.MkdirAll(dir, 0755); err != nil {
			return nil, fmt.Errorf("crear directorio para base de cuentas: %w", err)
		}
	}

	absoluta, err := filepath.Abs(ruta)
	if err != nil {
		return nil, fmt.Errorf("ruta absoluta de cuentas: %w", err)
	}

	u := url.URL{Scheme: "file", Path: absoluta}
	q := u.Query()
	q.Set("_busy_timeout", "5000")
	q.Set("_journal_mode", "WAL")
	q.Set("_synchronous", "NORMAL")
	q.Set("_foreign_keys", "ON")
	u.RawQuery = q.Encode()

	db, err := sql.Open("sqlite3", u.String())
	if err != nil {
		return nil, fmt.Errorf("abrir base de cuentas sqlite: %w", err)
	}
	db.SetMaxOpenConns(1)

	if err := migrar(db); err != nil {
		db.Close()
		return nil, fmt.Errorf("migración de cuentas: %w", err)
	}

	ctx, cancel := context.WithCancel(context.Background())
	a := &Almacen{
		db:      db,
		log:     logger,
		asyncCh: make(chan Registro, defaultBufferSize),
		cancel:  cancel,
	}

	a.wg.Add(1)
	go a.worker(ctx)

	return a, nil
}

func migrar(db *sql.DB) error {
	schema := `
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
	PRAGMA user_version = 1;
	`
	_, err := db.Exec(schema)
	return err
}

func (a *Almacen) worker(ctx context.Context) {
	defer a.wg.Done()
	for reg := range a.asyncCh {
		a.guardarRegistroDirecto(reg)
	}
}

func (a *Almacen) guardarRegistroDirecto(reg Registro) {
	momentoStr := reg.Momento.UTC().Format(timeFormat)
	if reg.Momento.IsZero() {
		momentoStr = time.Now().UTC().Format(timeFormat)
	}

	var res sql.Result
	var err error
	if reg.UsuarioID != nil {
		res, err = a.db.Exec(`
			INSERT INTO registros (usuario_id, momento, endpoint, metodo, estado, latencia_ms, bytes, resumen, prueba)
			VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
		`, *reg.UsuarioID, momentoStr, reg.Endpoint, reg.Metodo, reg.Estado, reg.LatenciaMS, reg.Bytes, reg.Resumen, reg.Prueba)
		if err == nil {
			_, _ = a.db.Exec(`UPDATE usuarios SET ultimo_uso = ? WHERE id = ?`, momentoStr, *reg.UsuarioID)
		}
	} else {
		res, err = a.db.Exec(`
			INSERT INTO registros (usuario_id, momento, endpoint, metodo, estado, latencia_ms, bytes, resumen, prueba)
			VALUES (NULL, ?, ?, ?, ?, ?, ?, ?, ?)
		`, momentoStr, reg.Endpoint, reg.Metodo, reg.Estado, reg.LatenciaMS, reg.Bytes, reg.Resumen, reg.Prueba)
	}

	if err != nil {
		a.log.Error("error al insertar registro asíncrono", "error", err.Error(), "endpoint", reg.Endpoint)
	} else if res != nil {
		_ = res
	}
}

// Close vacía la cola de registros asíncronos y cierra la conexión con la base de datos.
func (a *Almacen) Close() error {
	a.workerMu.Lock()
	if a.closed {
		a.workerMu.Unlock()
		return nil
	}
	a.closed = true
	close(a.asyncCh)
	a.workerMu.Unlock()

	a.wg.Wait()
	a.cancel()
	return a.db.Close()
}

// DB retorna el puntero subyacente a la base de datos sql.DB (útil para pruebas y verificación).
func (a *Almacen) DB() *sql.DB {
	return a.db
}

// RegistrarAsync envía un registro al canal de búfer para su inserción sin bloquear el hilo HTTP.
func (a *Almacen) RegistrarAsync(reg Registro) {
	a.workerMu.Lock()
	if a.closed {
		a.workerMu.Unlock()
		return
	}
	a.workerMu.Unlock()

	select {
	case a.asyncCh <- reg:
	default:
		a.log.Warn("búfer de registros lleno; registro omitido para preservar rendimiento", "endpoint", reg.Endpoint)
	}
}

// Flush espera hasta que todos los registros pendientes en la cola asíncrona sean escritos en disco.
func (a *Almacen) Flush() {
	done := make(chan struct{})
	go func() {
		for len(a.asyncCh) > 0 {
			time.Sleep(5 * time.Millisecond)
		}
		time.Sleep(10 * time.Millisecond)
		close(done)
	}()
	select {
	case <-done:
	case <-time.After(2 * time.Second):
	}
}

// CrearUsuario registra un nuevo usuario con su nombre, rol y hash del token.
func (a *Almacen) CrearUsuario(ctx context.Context, nombre string, rol Rol, tokenHash string) (*Usuario, error) {
	nombre = strings.TrimSpace(nombre)
	if nombre == "" {
		return nil, ErrNombreInvalido
	}
	if rol != RolAdmin && rol != RolProbador {
		return nil, ErrRolInvalido
	}
	if tokenHash == "" {
		return nil, errors.New("hash de token requerido")
	}

	now := time.Now().UTC()
	nowStr := now.Format(timeFormat)

	res, err := a.db.ExecContext(ctx, `
		INSERT INTO usuarios (nombre, rol, token_hash, activo, creado)
		VALUES (?, ?, ?, 1, ?)
	`, nombre, string(rol), tokenHash, nowStr)
	if err != nil {
		if strings.Contains(err.Error(), "UNIQUE") {
			return nil, ErrUsuarioExiste
		}
		return nil, fmt.Errorf("insertar usuario: %w", err)
	}

	id, err := res.LastInsertId()
	if err != nil {
		return nil, fmt.Errorf("obtener id insertado: %w", err)
	}

	return &Usuario{
		ID:        id,
		Nombre:    nombre,
		Rol:       rol,
		TokenHash: tokenHash,
		Activo:    true,
		Creado:    now,
	}, nil
}

// ObtenerUsuarioPorToken busca un usuario cuyo token coincida con el hash SHA-256 del token plano provisto.
// Realiza la comparación en tiempo constante. Si el usuario está inactivo, devuelve ErrUsuarioRevocado.
func (a *Almacen) ObtenerUsuarioPorToken(ctx context.Context, tokenPlano string) (*Usuario, error) {
	if tokenPlano == "" {
		return nil, ErrTokenInvalido
	}
	hashCalculado := HashToken(tokenPlano)

	var u Usuario
	var rolStr, creadoStr string
	var ultimoUsoStr sql.NullString
	var activoInt int

	err := a.db.QueryRowContext(ctx, `
		SELECT id, nombre, rol, token_hash, activo, creado, ultimo_uso
		FROM usuarios
		WHERE token_hash = ?
	`, hashCalculado).Scan(&u.ID, &u.Nombre, &rolStr, &u.TokenHash, &activoInt, &creadoStr, &ultimoUsoStr)

	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrTokenInvalido
		}
		return nil, fmt.Errorf("consultar usuario por token: %w", err)
	}

	// Comprobación en tiempo constante aunque la consulta ya haya filtrado
	if !CompararHashes(u.TokenHash, hashCalculado) {
		return nil, ErrTokenInvalido
	}

	u.Rol = Rol(rolStr)
	u.Activo = activoInt == 1
	if t, err := parseTime(creadoStr); err == nil {
		u.Creado = t
	}
	if ultimoUsoStr.Valid {
		if t, err := parseTime(ultimoUsoStr.String); err == nil {
			u.UltimoUso = &t
		}
	}

	if !u.Activo {
		return &u, ErrUsuarioRevocado
	}

	return &u, nil
}

// ObtenerUsuarioPorNombre busca un usuario por su nombre exacto.
func (a *Almacen) ObtenerUsuarioPorNombre(ctx context.Context, nombre string) (*Usuario, error) {
	var u Usuario
	var rolStr, creadoStr string
	var ultimoUsoStr sql.NullString
	var activoInt int

	err := a.db.QueryRowContext(ctx, `
		SELECT id, nombre, rol, token_hash, activo, creado, ultimo_uso
		FROM usuarios
		WHERE nombre = ?
	`, nombre).Scan(&u.ID, &u.Nombre, &rolStr, &u.TokenHash, &activoInt, &creadoStr, &ultimoUsoStr)

	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrUsuarioNoExiste
		}
		return nil, fmt.Errorf("consultar usuario por nombre: %w", err)
	}

	u.Rol = Rol(rolStr)
	u.Activo = activoInt == 1
	if t, err := parseTime(creadoStr); err == nil {
		u.Creado = t
	}
	if ultimoUsoStr.Valid {
		if t, err := parseTime(ultimoUsoStr.String); err == nil {
			u.UltimoUso = &t
		}
	}

	return &u, nil
}

// ListarUsuarios devuelve todos los usuarios registrados en el sistema.
func (a *Almacen) ListarUsuarios(ctx context.Context) ([]Usuario, error) {
	rows, err := a.db.QueryContext(ctx, `
		SELECT id, nombre, rol, token_hash, activo, creado, ultimo_uso
		FROM usuarios
		ORDER BY id ASC
	`)
	if err != nil {
		return nil, fmt.Errorf("listar usuarios: %w", err)
	}
	defer rows.Close()

	var lista []Usuario
	for rows.Next() {
		var u Usuario
		var rolStr, creadoStr string
		var ultimoUsoStr sql.NullString
		var activoInt int

		if err := rows.Scan(&u.ID, &u.Nombre, &rolStr, &u.TokenHash, &activoInt, &creadoStr, &ultimoUsoStr); err != nil {
			return nil, fmt.Errorf("escanear usuario: %w", err)
		}
		u.Rol = Rol(rolStr)
		u.Activo = activoInt == 1
		if t, err := parseTime(creadoStr); err == nil {
			u.Creado = t
		}
		if ultimoUsoStr.Valid {
			if t, err := parseTime(ultimoUsoStr.String); err == nil {
				u.UltimoUso = &t
			}
		}
		lista = append(lista, u)
	}
	return lista, rows.Err()
}

// RevocarUsuario marca a un usuario como inactivo (`activo = 0`).
func (a *Almacen) RevocarUsuario(ctx context.Context, nombre string) error {
	res, err := a.db.ExecContext(ctx, `UPDATE usuarios SET activo = 0 WHERE nombre = ?`, nombre)
	if err != nil {
		return fmt.Errorf("revocar usuario: %w", err)
	}
	n, err := res.RowsAffected()
	if err != nil {
		return err
	}
	if n == 0 {
		return ErrUsuarioNoExiste
	}
	return nil
}

// RotarToken actualiza el hash del token de un usuario y lo reactiva (`activo = 1`).
func (a *Almacen) RotarToken(ctx context.Context, nombre string, nuevoHash string) error {
	if nuevoHash == "" {
		return errors.New("nuevo hash de token requerido")
	}
	res, err := a.db.ExecContext(ctx, `UPDATE usuarios SET token_hash = ?, activo = 1 WHERE nombre = ?`, nuevoHash, nombre)
	if err != nil {
		return fmt.Errorf("rotar token: %w", err)
	}
	n, err := res.RowsAffected()
	if err != nil {
		return err
	}
	if n == 0 {
		return ErrUsuarioNoExiste
	}
	return nil
}

// ContarUsuarios devuelve el número total de usuarios registrados en la base de datos.
func (a *Almacen) ContarUsuarios(ctx context.Context) (int, error) {
	var count int
	err := a.db.QueryRowContext(ctx, `SELECT COUNT(*) FROM usuarios`).Scan(&count)
	return count, err
}

// ContarUsuariosActivos devuelve el número de usuarios con activo = 1.
func (a *Almacen) ContarUsuariosActivos(ctx context.Context) (int, error) {
	var count int
	err := a.db.QueryRowContext(ctx, `SELECT COUNT(*) FROM usuarios WHERE activo = 1`).Scan(&count)
	return count, err
}

// ListarRegistros devuelve los registros que cumplan con los filtros especificados.
func (a *Almacen) ListarRegistros(ctx context.Context, f FiltroRegistros) ([]Registro, error) {
	var clausulas []string
	var args []any

	if f.Usuario != "" {
		clausulas = append(clausulas, "u.nombre = ?")
		args = append(args, f.Usuario)
	}
	if f.Desde != nil {
		clausulas = append(clausulas, "r.momento >= ?")
		args = append(args, f.Desde.UTC().Format(timeFormat))
	}

	where := ""
	if len(clausulas) > 0 {
		where = "WHERE " + strings.Join(clausulas, " AND ")
	}

	limite := 500
	if f.Limite > 0 {
		limite = f.Limite
	}

	query := fmt.Sprintf(`
		SELECT r.id, r.usuario_id, COALESCE(u.nombre, ''), r.momento, r.endpoint, r.metodo,
		       r.estado, r.latencia_ms, r.bytes, r.resumen, r.prueba
		FROM registros r
		LEFT JOIN usuarios u ON r.usuario_id = u.id
		%s
		ORDER BY r.momento DESC, r.id DESC
		LIMIT %d
	`, where, limite)

	rows, err := a.db.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, fmt.Errorf("consultar registros: %w", err)
	}
	defer rows.Close()

	var lista []Registro
	for rows.Next() {
		var reg Registro
		var usuarioID sql.NullInt64
		var usuarioStr, momentoStr string

		if err := rows.Scan(
			&reg.ID, &usuarioID, &usuarioStr, &momentoStr, &reg.Endpoint, &reg.Metodo,
			&reg.Estado, &reg.LatenciaMS, &reg.Bytes, &reg.Resumen, &reg.Prueba,
		); err != nil {
			return nil, fmt.Errorf("escanear registro: %w", err)
		}

		if usuarioID.Valid {
			v := usuarioID.Int64
			reg.UsuarioID = &v
		}
		reg.Usuario = usuarioStr
		if t, err := parseTime(momentoStr); err == nil {
			reg.Momento = t
		}
		lista = append(lista, reg)
	}

	return lista, rows.Err()
}

// Resumen calcula métricas agrupadas por usuario (pruebas por persona, fallos, latencia media).
func (a *Almacen) Resumen(ctx context.Context, f FiltroRegistros) ([]ResumenUsuario, error) {
	var clausulas []string
	var args []any

	if f.Usuario != "" {
		clausulas = append(clausulas, "u.nombre = ?")
		args = append(args, f.Usuario)
	}
	if f.Desde != nil {
		clausulas = append(clausulas, "r.momento >= ?")
		args = append(args, f.Desde.UTC().Format(timeFormat))
	}

	where := ""
	if len(clausulas) > 0 {
		where = "WHERE " + strings.Join(clausulas, " AND ")
	}

	query := fmt.Sprintf(`
		SELECT COALESCE(u.nombre, 'anónimo') as usuario,
		       COALESCE(u.rol, 'probador') as rol,
		       COUNT(r.id) as total_pruebas,
		       SUM(CASE WHEN r.estado >= 400 THEN 1 ELSE 0 END) as fallos,
		       COALESCE(AVG(r.latencia_ms), 0.0) as latencia_media_ms,
		       MAX(r.momento) as ultima_prueba
		FROM registros r
		LEFT JOIN usuarios u ON r.usuario_id = u.id
		%s
		GROUP BY usuario, rol
		ORDER BY total_pruebas DESC, usuario ASC
	`, where)

	rows, err := a.db.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, fmt.Errorf("consultar resumen: %w", err)
	}
	defer rows.Close()

	var lista []ResumenUsuario
	for rows.Next() {
		var res ResumenUsuario
		var rolStr, ultimaStr sql.NullString

		if err := rows.Scan(
			&res.Usuario, &rolStr, &res.TotalPruebas, &res.Fallos, &res.LatenciaMediaMS, &ultimaStr,
		); err != nil {
			return nil, fmt.Errorf("escanear resumen: %w", err)
		}
		res.Rol = Rol(rolStr.String)
		if ultimaStr.Valid {
			if t, err := parseTime(ultimaStr.String); err == nil {
				res.UltimaPrueba = &t
			}
		}
		lista = append(lista, res)
	}

	return lista, rows.Err()
}
