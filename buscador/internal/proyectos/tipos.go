package proyectos

import (
	"errors"

	"orchestor/buscador/internal/contrato"
)

var (
	// ErrProyectoNoEncontrado indica que el proyecto no existe o pertenece a otra cuenta.
	ErrProyectoNoEncontrado = errors.New("proyecto no encontrado")
)

// FilaResumen representa un par etiqueta/valor en el resumen de un proyecto o etapa.
type FilaResumen struct {
	DT     string `json:"dt"`
	DD     string `json:"dd"`
	Alerta bool   `json:"alerta,omitempty"`
}

// ResumenProyecto describe el resumen general de un proyecto en Castor.
type ResumenProyecto struct {
	Texto string        `json:"texto"`
	Pasos int           `json:"pasos"`
	Filas []FilaResumen `json:"filas"`
}

// ResumenEtapa describe el resumen de una etapa individual dentro del proyecto.
type ResumenEtapa struct {
	Texto string        `json:"texto"`
	Filas []FilaResumen `json:"filas"`
}

// Etapa representa un nodo de etapa en el flujo del proyecto.
type Etapa struct {
	ID      string       `json:"id"`
	Tipo    string       `json:"tipo"`
	Estado  string       `json:"estado"`
	Mono    string       `json:"mono,omitempty"`
	Titulo  string       `json:"titulo"`
	Meta    string       `json:"meta"`
	Arista  string       `json:"arista,omitempty"`
	Resumen ResumenEtapa `json:"resumen"`
}

// Tarea representa una actividad asociada al proyecto.
type Tarea struct {
	ID     string `json:"id"`
	Texto  string `json:"texto"`
	Estado string `json:"estado"`
	Cuando string `json:"cuando"`
}

// Proyecto representa un proyecto creado al aceptar una sesión de entrevista.
type Proyecto struct {
	ID            string           `json:"id"`
	SesionID      string           `json:"sesion_id"`
	Nombre        string           `json:"nombre"`
	Cliente       contrato.Cliente `json:"cliente"`
	DispositivoID string           `json:"dispositivo_id"`
	Dispositivo   string           `json:"dispositivo"`
	Iniciales     string           `json:"iniciales"`
	Color         string           `json:"color"`
	Estado        string           `json:"estado"`
	EstadoTexto   string           `json:"estado_texto"`
	Subtitulo     string           `json:"subtitulo"`
	Creado        string           `json:"creado"`
	Resumen       ResumenProyecto  `json:"resumen"`
	Etapas        []Etapa          `json:"etapas"`
	Tareas        []Tarea          `json:"tareas"`
}

// ListadoProyectos envuelve la lista de proyectos devuelta por GET /proyectos.
type ListadoProyectos struct {
	Proyectos []Proyecto `json:"proyectos"`
}
