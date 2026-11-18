package sesiones

import (
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"time"

	"orchestor/buscador/internal/contrato"
	"orchestor/buscador/internal/cuentas"
	"orchestor/buscador/internal/proyectos"
)

// Almacen gestiona la persistencia de sesiones de entrevista por cuenta de usuario.
type Almacen struct {
	db        *sql.DB
	proyectos *proyectos.Almacen
	Ahora     func() time.Time
}

// NuevoAlmacen crea el almacén de sesiones sobre la base SQLite compartida.
func NuevoAlmacen(db *sql.DB, proyAlmacen *proyectos.Almacen) (*Almacen, error) {
	if db == nil {
		return nil, errors.New("base de datos requerida")
	}
	if err := cuentas.Migrar(db); err != nil {
		return nil, err
	}
	if proyAlmacen == nil {
		var err error
		proyAlmacen, err = proyectos.NuevoAlmacen(db)
		if err != nil {
			return nil, err
		}
	}
	return &Almacen{
		db:        db,
		proyectos: proyAlmacen,
		Ahora:     func() time.Time { return time.Now().UTC() },
	}, nil
}

// Registrar valida e inserta una nueva sesión o devuelve la existente si el envío es idempotente.
// Devuelve creada=true cuando la sesión es nueva (201) y creada=false cuando ya existía (200).
func (a *Almacen) Registrar(ctx context.Context, usuarioID int64, raw []byte) (SesionResumen, bool, error) {
	nueva, err := ValidarEntrada(raw)
	if err != nil {
		return SesionResumen{}, false, err
	}

	var docExistente, estadoStr string
	err = a.db.QueryRowContext(ctx, `
		SELECT documento_json, estado FROM sesiones
		WHERE usuario_id = ? AND id = ?
	`, usuarioID, nueva.ID).Scan(&docExistente, &estadoStr)

	if err == nil {
		var existente contrato.SesionEntrevista
		if decErr := json.Unmarshal([]byte(docExistente), &existente); decErr != nil {
			return SesionResumen{}, false, fmt.Errorf("decodificar sesión previa: %w", decErr)
		}
		if !reflect.DeepEqual(&existente, nueva) {
			return SesionResumen{}, false, ErrConflictoContenido
		}
		return ConstruirResumen(&existente, EstadoSesion(estadoStr)), false, nil
	}
	if !errors.Is(err, sql.ErrNoRows) {
		return SesionResumen{}, false, fmt.Errorf("consultar sesión previa: %w", err)
	}

	recibidaStr := a.Ahora().UTC().Format(time.RFC3339)
	var rubro sql.NullString
	if nueva.Cliente.Rubro != nil {
		rubro = sql.NullString{String: *nueva.Cliente.Rubro, Valid: true}
	}

	_, err = a.db.ExecContext(ctx, `
		INSERT INTO sesiones (usuario_id, id, cliente_nombre, cliente_rubro, dispositivo_id, creada, recibida, estado, proyecto_id, documento_json)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?, NULL, ?)
	`, usuarioID, nueva.ID, nueva.Cliente.Nombre, rubro, nueva.Dispositivo.ID, nueva.Creada, recibidaStr, string(EstadoPendiente), string(raw))
	if err != nil {
		return SesionResumen{}, false, fmt.Errorf("insertar sesión: %w", err)
	}

	return ConstruirResumen(nueva, EstadoPendiente), true, nil
}

// Listar devuelve las sesiones de la cuenta del usuario, opcionalmente filtradas por estado.
func (a *Almacen) Listar(ctx context.Context, usuarioID int64, filtroEstado string) ([]SesionResumen, error) {
	if filtroEstado != "" && !EsEstadoValido(filtroEstado) {
		return nil, ErrEstadoInvalido
	}

	query := `SELECT documento_json, estado FROM sesiones WHERE usuario_id = ?`
	args := []any{usuarioID}
	if filtroEstado != "" {
		query += ` AND estado = ?`
		args = append(args, filtroEstado)
	}
	query += ` ORDER BY recibida DESC, id ASC`

	rows, err := a.db.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, fmt.Errorf("listar sesiones: %w", err)
	}
	defer rows.Close()

	lista := []SesionResumen{}
	for rows.Next() {
		var docStr, estadoStr string
		if err := rows.Scan(&docStr, &estadoStr); err != nil {
			return nil, fmt.Errorf("escanear sesión: %w", err)
		}
		var s contrato.SesionEntrevista
		if err := json.Unmarshal([]byte(docStr), &s); err != nil {
			return nil, fmt.Errorf("decodificar sesión en listado: %w", err)
		}
		lista = append(lista, ConstruirResumen(&s, EstadoSesion(estadoStr)))
	}
	return lista, rows.Err()
}

// ObtenerDetalle devuelve el documento completo y metadatos de una sesión para GET /sesiones/{id}.
func (a *Almacen) ObtenerDetalle(ctx context.Context, usuarioID int64, id string) (*DetalleSesion, error) {
	var docStr, estadoStr, recibidaStr string
	var proyectoID sql.NullString

	err := a.db.QueryRowContext(ctx, `
		SELECT documento_json, estado, recibida, proyecto_id
		FROM sesiones
		WHERE usuario_id = ? AND id = ?
	`, usuarioID, id).Scan(&docStr, &estadoStr, &recibidaStr, &proyectoID)
	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrSesionNoEncontrada
		}
		return nil, fmt.Errorf("consultar detalle de sesión: %w", err)
	}

	var proyPtr *string
	if proyectoID.Valid {
		v := proyectoID.String
		proyPtr = &v
	}

	return &DetalleSesion{
		Sesion:     json.RawMessage(docStr),
		Estado:     EstadoSesion(estadoStr),
		Recibida:   recibidaStr,
		ProyectoID: proyPtr,
	}, nil
}

// Aceptar marca la sesión como aceptada y crea su proyecto asociado.
func (a *Almacen) Aceptar(ctx context.Context, usuarioID int64, id string) (*SesionResumen, error) {
	var docStr, estadoStr string
	err := a.db.QueryRowContext(ctx, `
		SELECT documento_json, estado FROM sesiones
		WHERE usuario_id = ? AND id = ?
	`, usuarioID, id).Scan(&docStr, &estadoStr)
	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrSesionNoEncontrada
		}
		return nil, fmt.Errorf("consultar sesión para aceptar: %w", err)
	}

	if EstadoSesion(estadoStr) == EstadoDescartada {
		return nil, ErrConflictoEstado
	}

	var s contrato.SesionEntrevista
	if err := json.Unmarshal([]byte(docStr), &s); err != nil {
		return nil, fmt.Errorf("decodificar sesión al aceptar: %w", err)
	}

	proy, err := a.proyectos.CrearDesdeSesion(ctx, usuarioID, &s)
	if err != nil {
		return nil, err
	}

	if _, err := a.db.ExecContext(ctx, `
		UPDATE sesiones SET estado = ?, proyecto_id = ?
		WHERE usuario_id = ? AND id = ?
	`, string(EstadoAceptada), proy.ID, usuarioID, id); err != nil {
		return nil, fmt.Errorf("actualizar sesión a aceptada: %w", err)
	}

	res := ConstruirResumen(&s, EstadoAceptada)
	return &res, nil
}

// Descartar marca la sesión como descartada si no había sido aceptada previamente.
func (a *Almacen) Descartar(ctx context.Context, usuarioID int64, id string) (*SesionResumen, error) {
	var docStr, estadoStr string
	err := a.db.QueryRowContext(ctx, `
		SELECT documento_json, estado FROM sesiones
		WHERE usuario_id = ? AND id = ?
	`, usuarioID, id).Scan(&docStr, &estadoStr)
	if err != nil {
		if errors.Is(err, sql.ErrNoRows) {
			return nil, ErrSesionNoEncontrada
		}
		return nil, fmt.Errorf("consultar sesión para descartar: %w", err)
	}

	if EstadoSesion(estadoStr) == EstadoAceptada {
		return nil, ErrConflictoEstado
	}

	var s contrato.SesionEntrevista
	if err := json.Unmarshal([]byte(docStr), &s); err != nil {
		return nil, fmt.Errorf("decodificar sesión al descartar: %w", err)
	}

	if _, err := a.db.ExecContext(ctx, `
		UPDATE sesiones SET estado = ?
		WHERE usuario_id = ? AND id = ?
	`, string(EstadoDescartada), usuarioID, id); err != nil {
		return nil, fmt.Errorf("actualizar sesión a descartada: %w", err)
	}

	res := ConstruirResumen(&s, EstadoDescartada)
	return &res, nil
}
