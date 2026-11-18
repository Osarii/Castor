package sesiones

import (
	"encoding/json"
	"errors"

	"orchestor/buscador/internal/contrato"
)

// EstadoSesion representa el estado de revisión de una sesión en Castor.
type EstadoSesion string

const (
	EstadoPendiente  EstadoSesion = "pendiente"
	EstadoAceptada   EstadoSesion = "aceptada"
	EstadoDescartada EstadoSesion = "descartada"
)

var (
	// ErrSesionNoEncontrada indica que la sesión no existe o pertenece a otra cuenta.
	ErrSesionNoEncontrada = errors.New("sesión no encontrada")
	// ErrEstadoInvalido indica que el filtro de estado no es pendiente, aceptada ni descartada.
	ErrEstadoInvalido = errors.New("estado de sesión inválido")
	// ErrConflictoEstado indica una transición de estado incompatible (p. ej. aceptar una sesión descartada).
	ErrConflictoEstado = errors.New("conflicto con el estado actual de la sesión")
	// ErrConflictoContenido indica que se envió el mismo ID de sesión con contenido distinto.
	ErrConflictoContenido = errors.New("ya existe una sesión con ese id y contenido distinto")
)

// PorTipo agrupa el conteo de hallazgos de cada uno de los 7 tipos de weir.requirements/v1.
type PorTipo struct {
	Requisito         int `json:"requisito"`
	Proceso           int `json:"proceso"`
	Dolor             int `json:"dolor"`
	Supuesto          int `json:"supuesto"`
	Contradiccion     int `json:"contradiccion"`
	PreguntaPendiente int `json:"pregunta_pendiente"`
	FueraDeAlcance    int `json:"fuera_de_alcance"`
}

// SesionResumen representa la vista resumida de una sesión en respuestas de registro, listado y cambio de estado.
type SesionResumen struct {
	ID              string           `json:"id"`
	Cliente         contrato.Cliente `json:"cliente"`
	Creada          string           `json:"creada"`
	Estado          EstadoSesion     `json:"estado"`
	Hallazgos       int              `json:"hallazgos"`
	PorTipo         PorTipo          `json:"por_tipo"`
	Contradicciones int              `json:"contradicciones"`
}

// DetalleSesion representa la respuesta de GET /sesiones/{id}.
type DetalleSesion struct {
	Sesion     json.RawMessage `json:"sesion"`
	Estado     EstadoSesion    `json:"estado"`
	Recibida   string          `json:"recibida"`
	ProyectoID *string         `json:"proyecto_id"`
}

// ListadoSesiones envuelve la lista de sesiones devuelta por GET /sesiones.
type ListadoSesiones struct {
	Sesiones []SesionResumen `json:"sesiones"`
}
