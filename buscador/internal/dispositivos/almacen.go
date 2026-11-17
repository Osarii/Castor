package dispositivos

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"os"
	"strconv"
	"time"

	"orchestor/buscador/internal/cuentas"
)

// Almacen gestiona el registro de latidos y consulta de dispositivos por cuenta de usuario.
type Almacen struct {
	db     *sql.DB
	Umbral time.Duration
	Ahora  func() time.Time
}

func umbralDesdeEntorno(defecto time.Duration) time.Duration {
	raw := os.Getenv("CASTOR_DISPOSITIVO_UMBRAL")
	if raw == "" {
		return defecto
	}
	if d, err := time.ParseDuration(raw); err == nil && d > 0 {
		return d
	}
	if segs, err := strconv.Atoi(raw); err == nil && segs > 0 {
		return time.Duration(segs) * time.Second
	}
	return defecto
}

// NuevoAlmacen crea el almacén de dispositivos sobre la base SQLite compartida.
// Si umbral es <= 0, usa CASTOR_DISPOSITIVO_UMBRAL o 120 segundos por defecto.
func NuevoAlmacen(db *sql.DB, umbral time.Duration) (*Almacen, error) {
	if db == nil {
		return nil, errors.New("base de datos requerida")
	}
	if err := cuentas.Migrar(db); err != nil {
		return nil, err
	}
	if umbral <= 0 {
		umbral = umbralDesdeEntorno(UmbralPorDefecto)
	}
	return &Almacen{
		db:     db,
		Umbral: umbral,
		Ahora:  func() time.Time { return time.Now().UTC() },
	}, nil
}

// RegistrarLatido valida el cuerpo JSON y registra o actualiza el último latido del dispositivo.
func (a *Almacen) RegistrarLatido(ctx context.Context, usuarioID int64, raw []byte) (*Dispositivo, error) {
	entrada, err := ValidarLatido(raw)
	if err != nil {
		return nil, err
	}
	return a.GuardarLatido(ctx, usuarioID, entrada)
}

// GuardarLatido inserta o actualiza el latido de un dispositivo ya validado.
func (a *Almacen) GuardarLatido(ctx context.Context, usuarioID int64, entrada EntradaLatido) (*Dispositivo, error) {
	ahoraStr := a.Ahora().UTC().Format(time.RFC3339)
	_, err := a.db.ExecContext(ctx, `
		INSERT INTO dispositivos (usuario_id, id, nombre, sistema, ultimo_latido)
		VALUES (?, ?, ?, ?, ?)
		ON CONFLICT(usuario_id, id) DO UPDATE SET
			nombre = excluded.nombre,
			sistema = excluded.sistema,
			ultimo_latido = excluded.ultimo_latido
	`, usuarioID, entrada.ID, entrada.Nombre, entrada.Sistema, ahoraStr)
	if err != nil {
		return nil, fmt.Errorf("guardar latido de dispositivo: %w", err)
	}
	return &Dispositivo{
		ID:           entrada.ID,
		Nombre:       entrada.Nombre,
		Sistema:      entrada.Sistema,
		UltimoLatido: ahoraStr,
		EnLinea:      true,
	}, nil
}

// Listar devuelve todos los dispositivos de la cuenta del usuario, calculando si están en línea.
func (a *Almacen) Listar(ctx context.Context, usuarioID int64) ([]Dispositivo, error) {
	rows, err := a.db.QueryContext(ctx, `
		SELECT id, nombre, sistema, ultimo_latido
		FROM dispositivos
		WHERE usuario_id = ?
		ORDER BY id ASC
	`, usuarioID)
	if err != nil {
		return nil, fmt.Errorf("listar dispositivos: %w", err)
	}
	defer rows.Close()

	umbral := a.Umbral
	if umbral <= 0 {
		umbral = UmbralPorDefecto
	}
	ahora := a.Ahora().UTC()

	lista := []Dispositivo{}
	for rows.Next() {
		var d Dispositivo
		if err := rows.Scan(&d.ID, &d.Nombre, &d.Sistema, &d.UltimoLatido); err != nil {
			return nil, fmt.Errorf("escanear dispositivo: %w", err)
		}
		if tLatido, err := time.Parse(time.RFC3339Nano, d.UltimoLatido); err == nil {
			diff := ahora.Sub(tLatido.UTC())
			d.EnLinea = diff >= 0 && diff < umbral
		}
		lista = append(lista, d)
	}
	return lista, rows.Err()
}
