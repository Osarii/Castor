package proyectos

import (
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"time"

	"orchestor/buscador/internal/contrato"
	"orchestor/buscador/internal/cuentas"
)

// Almacen gestiona la persistencia de proyectos por cuenta de usuario en SQLite.
type Almacen struct {
	db    *sql.DB
	Ahora func() time.Time
}

// NuevoAlmacen inicializa el almacén de proyectos sobre la base SQLite compartida y asegura las migraciones.
func NuevoAlmacen(db *sql.DB) (*Almacen, error) {
	if db == nil {
		return nil, errors.New("base de datos requerida")
	}
	if err := cuentas.Migrar(db); err != nil {
		return nil, err
	}
	return &Almacen{
		db:    db,
		Ahora: func() time.Time { return time.Now().UTC() },
	}, nil
}

// CrearDesdeSesion crea o recupera de forma idempotente el proyecto asociado a una sesión aceptada.
func (a *Almacen) CrearDesdeSesion(ctx context.Context, usuarioID int64, s *contrato.SesionEntrevista) (*Proyecto, error) {
	if existente, err := a.ObtenerPorSesion(ctx, usuarioID, s.ID); err == nil {
		return existente, nil
	} else if !errors.Is(err, ErrProyectoNoEncontrado) {
		return nil, err
	}

	proy := ConstruirDesdeSesion(s, a.Ahora())
	clienteJSON, err := json.Marshal(s.Cliente)
	if err != nil {
		return nil, fmt.Errorf("serializar cliente: %w", err)
	}
	datosJSON, err := json.Marshal(proy)
	if err != nil {
		return nil, fmt.Errorf("serializar proyecto: %w", err)
	}

	_, err = a.db.ExecContext(ctx, `
		INSERT INTO proyectos (usuario_id, id, sesion_id, nombre, cliente, dispositivo_id, creado, datos_json)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?)
	`, usuarioID, proy.ID, proy.SesionID, proy.Nombre, string(clienteJSON), proy.DispositivoID, proy.Creado, string(datosJSON))
	if err != nil {
		return nil, fmt.Errorf("insertar proyecto: %w", err)
	}

	return &proy, nil
}

// ObtenerPorSesion busca un proyecto por el identificador de la sesión que lo originó y la cuenta del usuario.
func (a *Almacen) ObtenerPorSesion(ctx context.Context, usuarioID int64, sesionID string) (*Proyecto, error) {
	var datosStr string
	err := a.db.QueryRowContext(ctx, `
		SELECT datos_json FROM proyectos
		WHERE usuario_id = ? AND sesion_id = ?
	`, usuarioID, sesionID).Scan(&datosStr)
	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrProyectoNoEncontrado
		}
		return nil, fmt.Errorf("consultar proyecto por sesión: %w", err)
	}
	var p Proyecto
	if err := json.Unmarshal([]byte(datosStr), &p); err != nil {
		return nil, fmt.Errorf("decodificar proyecto: %w", err)
	}
	return &p, nil
}

// Obtener recupera un proyecto por su ID dentro de la cuenta del usuario.
func (a *Almacen) Obtener(ctx context.Context, usuarioID int64, id string) (*Proyecto, error) {
	var datosStr string
	err := a.db.QueryRowContext(ctx, `
		SELECT datos_json FROM proyectos
		WHERE usuario_id = ? AND id = ?
	`, usuarioID, id).Scan(&datosStr)
	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrProyectoNoEncontrado
		}
		return nil, fmt.Errorf("consultar proyecto: %w", err)
	}
	var p Proyecto
	if err := json.Unmarshal([]byte(datosStr), &p); err != nil {
		return nil, fmt.Errorf("decodificar proyecto: %w", err)
	}
	return &p, nil
}

// Listar devuelve todos los proyectos pertenecientes a la cuenta del usuario.
func (a *Almacen) Listar(ctx context.Context, usuarioID int64) ([]Proyecto, error) {
	rows, err := a.db.QueryContext(ctx, `
		SELECT datos_json FROM proyectos
		WHERE usuario_id = ?
		ORDER BY creado DESC, id ASC
	`, usuarioID)
	if err != nil {
		return nil, fmt.Errorf("listar proyectos: %w", err)
	}
	defer rows.Close()

	lista := []Proyecto{}
	for rows.Next() {
		var datosStr string
		if err := rows.Scan(&datosStr); err != nil {
			return nil, fmt.Errorf("escanear proyecto: %w", err)
		}
		var p Proyecto
		if err := json.Unmarshal([]byte(datosStr), &p); err != nil {
			return nil, fmt.Errorf("decodificar proyecto en listado: %w", err)
		}
		lista = append(lista, p)
	}
	return lista, rows.Err()
}
