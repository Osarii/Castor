package sesiones

import (
	"orchestor/buscador/internal/contrato"
)

// ValidarEntrada valida que el documento JSON crudo cumpla el esquema castor.sesion/v1
// y devuelve la sesión estructurada.
func ValidarEntrada(raw []byte) (*contrato.SesionEntrevista, error) {
	return contrato.DecodificarSesion(raw)
}

// EsEstadoValido comprueba si una cadena corresponde a un estado de sesión válido.
func EsEstadoValido(estado string) bool {
	switch EstadoSesion(estado) {
	case EstadoPendiente, EstadoAceptada, EstadoDescartada:
		return true
	default:
		return false
	}
}

// ConstruirResumen calcula los conteos de hallazgos, por_tipo y contradicciones a partir de la sesión.
func ConstruirResumen(s *contrato.SesionEntrevista, estado EstadoSesion) SesionResumen {
	var conteo PorTipo
	for _, item := range s.Requisitos.Items {
		switch item.Tipo {
		case "requisito":
			conteo.Requisito++
		case "proceso":
			conteo.Proceso++
		case "dolor":
			conteo.Dolor++
		case "supuesto":
			conteo.Supuesto++
		case "contradiccion":
			conteo.Contradiccion++
		case "pregunta_pendiente":
			conteo.PreguntaPendiente++
		case "fuera_de_alcance":
			conteo.FueraDeAlcance++
		}
	}
	return SesionResumen{
		ID:              s.ID,
		Cliente:         s.Cliente,
		Creada:          s.Creada,
		Estado:          estado,
		Hallazgos:       len(s.Requisitos.Items),
		PorTipo:         conteo,
		Contradicciones: conteo.Contradiccion,
	}
}
