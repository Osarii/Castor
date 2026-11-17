package contrato

// TiposItem enumera las 7 categorías válidas en requisitos.items de castor.sesion/v1.
var TiposItem = []string{
	"requisito",
	"proceso",
	"dolor",
	"supuesto",
	"contradiccion",
	"pregunta_pendiente",
	"fuera_de_alcance",
}

type (
	// SesionEntrevista representa el documento raíz castor.sesion/v1.
	SesionEntrevista struct {
		Formato       string         `json:"formato"`
		ID            string         `json:"id"`
		Creada        string         `json:"creada"`
		Cliente       Cliente        `json:"cliente"`
		Dispositivo   Dispositivo    `json:"dispositivo"`
		Transcripcion Transcripcion  `json:"transcripcion"`
		Requisitos    RequisitosWeir `json:"requisitos"`
		BorradorS0    *BorradorS0    `json:"borrador_s0,omitempty"`
		Origen        Origen         `json:"origen"`
	}

	// Cliente contiene los datos de la empresa o cliente entrevistado.
	Cliente struct {
		Nombre string  `json:"nombre"`
		Rubro  *string `json:"rubro,omitempty"`
	}

	// Dispositivo describe el equipo desde el cual se capturó o envió la sesión.
	Dispositivo struct {
		ID      string `json:"id"`
		Nombre  string `json:"nombre"`
		Sistema string `json:"sistema"`
	}

	// Transcripcion agrupa los turnos de conversación y el conteo de descartes por eco.
	Transcripcion struct {
		Turnos         []Turno `json:"turnos"`
		DescartadosEco *int    `json:"descartados_eco"`
	}

	// Turno representa una intervención individual en la transcripción.
	Turno struct {
		Quien string  `json:"quien"`
		T     *string `json:"t"`
		Texto string  `json:"texto"`
	}

	// RequisitosWeir representa el bloque weir.requirements/v1 dentro de la sesión.
	RequisitosWeir struct {
		Formato            string          `json:"formato"`
		Items              []ItemRequisito `json:"items"`
		RevisionesFallidas *int            `json:"revisiones_fallidas,omitempty"`
	}

	// ItemRequisito representa un hallazgo individual clasificado por tipo.
	ItemRequisito struct {
		Tipo               string        `json:"tipo"`
		Texto              string        `json:"texto"`
		Cita               string        `json:"cita"`
		Cita2              *string       `json:"cita2,omitempty"`
		Estado             string        `json:"estado"`
		Confirmado         *bool         `json:"confirmado"`
		Pregunta           *string       `json:"pregunta"`
		CriterioAceptacion *string       `json:"criterio_aceptacion,omitempty"`
		MediblePorMotor    *string       `json:"medible_por_motor,omitempty"`
		Resolucion         *string       `json:"resolucion,omitempty"`
		ResolucionNota     *string       `json:"resolucion_nota,omitempty"`
		Revision           *RevisionCita `json:"revision,omitempty"`
	}

	// RevisionCita contiene el veredicto del verificador sobre la cita del hallazgo.
	RevisionCita struct {
		Veredicto string `json:"veredicto"`
		Razon     string `json:"razon"`
	}

	// BorradorS0 contiene el resumen opcional del objetivo S0 y las preguntas abiertas.
	BorradorS0 struct {
		Resumen   string   `json:"resumen"`
		Preguntas []string `json:"preguntas"`
	}

	// Origen describe la versión y el modo de captura del bot.
	Origen struct {
		BotVersion string `json:"bot_version"`
		Modo       string `json:"modo"`
	}
)
