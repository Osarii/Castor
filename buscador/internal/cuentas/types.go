package cuentas

import (
	"errors"
	"time"
)

// Rol representa el rol asignado a un usuario en el sistema.
type Rol string

const (
	RolAdmin    Rol = "admin"
	RolProbador Rol = "probador"
)

var (
	ErrUsuarioExiste   = errors.New("el usuario ya existe")
	ErrUsuarioNoExiste = errors.New("el usuario no existe")
	ErrTokenInvalido   = errors.New("token inválido")
	ErrUsuarioRevocado = errors.New("usuario inactivo o revocado")
	ErrRolInvalido     = errors.New("rol inválido; debe ser admin o probador")
	ErrNombreInvalido  = errors.New("nombre de usuario inválido")
)

// Usuario representa una cuenta de usuario en la base de datos.
type Usuario struct {
	ID        int64      `json:"id"`
	Nombre    string     `json:"nombre"`
	Rol       Rol        `json:"rol"`
	TokenHash string     `json:"-"`
	Activo    bool       `json:"activo"`
	Creado    time.Time  `json:"creado"`
	UltimoUso *time.Time `json:"ultimo_uso,omitempty"`
}

// Registro representa un evento de petición HTTP registrado para un usuario.
type Registro struct {
	ID         int64     `json:"id"`
	UsuarioID  *int64    `json:"usuario_id,omitempty"`
	Usuario    string    `json:"usuario,omitempty"`
	Momento    time.Time `json:"momento"`
	Endpoint   string    `json:"endpoint"`
	Metodo     string    `json:"metodo"`
	Estado     int       `json:"estado"`
	LatenciaMS float64   `json:"latencia_ms"`
	Bytes      int64     `json:"bytes"`
	Resumen    string    `json:"resumen"`
	Prueba     string    `json:"prueba,omitempty"`
}

// FiltroRegistros define los criterios de filtrado para listar registros.
type FiltroRegistros struct {
	Usuario string
	Desde   *time.Time
	Limite  int
}

// ResumenUsuario contiene métricas agregadas de pruebas por usuario.
type ResumenUsuario struct {
	Usuario         string     `json:"usuario"`
	Rol             Rol        `json:"rol"`
	TotalPruebas    int64      `json:"total_pruebas"`
	Fallos          int64      `json:"fallos"`
	LatenciaMediaMS float64    `json:"latencia_media_ms"`
	UltimaPrueba    *time.Time `json:"ultima_prueba,omitempty"`
}
