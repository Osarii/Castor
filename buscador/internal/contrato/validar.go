package contrato

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"regexp"
	"unicode/utf8"
)

var (
	reUUID     = regexp.MustCompile(`^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`)
	reFecha    = regexp.MustCompile(`^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$`)
	reMarca    = regexp.MustCompile(`^(\d{1,2}:)?[0-5]?\d:[0-5]\d$`)
	reNoBlanco = regexp.MustCompile(`\S`)
)

var (
	sistemasValidos = map[string]bool{"windows": true, "mac": true}
	quienValidos    = map[string]bool{"fde": true, "emp": true, "sin_pista": true}
	modosValidos    = map[string]bool{"pistas": true, "una_pista": true, "demo": true}
	tiposValidos    = map[string]bool{
		"requisito": true, "proceso": true, "dolor": true, "supuesto": true,
		"contradiccion": true, "pregunta_pendiente": true, "fuera_de_alcance": true,
	}
	estadosItemValidos = map[string]bool{"dicho": true, "supuesto": true}
	medibleValidos     = map[string]bool{"si": true, "no": true}
	resolucionValidos  = map[string]bool{"sin_resolver": true, "cita": true, "cita2": true, "ambas": true}
	veredictosValidos  = map[string]bool{"respalda": true, "dudoso": true, "no respalda": true}
)

// EsSistemaValido informa si el sistema operativo pertenece al contrato ("windows" o "mac").
func EsSistemaValido(sistema string) bool {
	return sistemasValidos[sistema]
}

// EsTextoNoBlanco informa si la cadena contiene al menos un carácter que no sea espacio en blanco.
func EsTextoNoBlanco(s string) bool {
	return reNoBlanco.MatchString(s)
}

func rechazarNulos(v any, ruta string) error {
	switch nodo := v.(type) {
	case map[string]any:
		for k, val := range nodo {
			sub := k
			if ruta != "" {
				sub = ruta + "." + k
			}
			if val == nil {
				if k == "t" && ruta == "transcripcion.turnos[]" {
					continue
				}
				return fmt.Errorf("%s no puede ser null", sub)
			}
			if err := rechazarNulos(val, sub); err != nil {
				return err
			}
		}
	case []any:
		for _, elem := range nodo {
			if elem == nil {
				return fmt.Errorf("%s[] no puede ser null", ruta)
			}
			if err := rechazarNulos(elem, ruta+"[]"); err != nil {
				return err
			}
		}
	}
	return nil
}

// ValidarSesion comprueba con la biblioteca estándar que el JSON cumpla los
// campos requeridos, tipos, prohibición de propiedades desconocidas y
// enumeraciones definidos en sesion-entrevista.v1.schema.json.
func ValidarSesion(raw []byte) error {
	_, err := DecodificarSesion(raw)
	return err
}

// DecodificarSesion valida el documento crudo según castor.sesion/v1 y devuelve la estructura tipada.
func DecodificarSesion(raw []byte) (*SesionEntrevista, error) {
	var mapa map[string]any
	if err := json.Unmarshal(raw, &mapa); err != nil {
		return nil, fmt.Errorf("JSON inválido: %w", err)
	}
	if mapa == nil {
		return nil, fmt.Errorf("el documento debe ser un objeto JSON")
	}
	for _, req := range []string{"formato", "id", "creada", "cliente", "dispositivo", "transcripcion", "requisitos", "origen"} {
		if _, ok := mapa[req]; !ok {
			return nil, fmt.Errorf("falta campo raíz requerido: %s", req)
		}
	}
	if _, tieneFDE := mapa["fde"]; tieneFDE {
		return nil, fmt.Errorf("la cuenta del FDE no debe enviarse en el JSON")
	}
	if err := rechazarNulos(mapa, ""); err != nil {
		return nil, err
	}
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.DisallowUnknownFields()
	var s SesionEntrevista
	if err := dec.Decode(&s); err != nil {
		return nil, fmt.Errorf("estructura o campo desconocido: %w", err)
	}
	if err := dec.Decode(new(any)); err != io.EOF {
		return nil, fmt.Errorf("contenido adicional tras el objeto JSON")
	}
	if s.Formato != "castor.sesion/v1" {
		return nil, fmt.Errorf("formato inválido: %q", s.Formato)
	}
	if !reUUID.MatchString(s.ID) {
		return nil, fmt.Errorf("id no es un UUID válido: %q", s.ID)
	}
	if !reFecha.MatchString(s.Creada) {
		return nil, fmt.Errorf("creada no cumple ISO 8601: %q", s.Creada)
	}
	if !reNoBlanco.MatchString(s.Cliente.Nombre) {
		return nil, fmt.Errorf("cliente.nombre es requerido y no puede ser solo espacios")
	}
	if s.Cliente.Rubro != nil && !reNoBlanco.MatchString(*s.Cliente.Rubro) {
		return nil, fmt.Errorf("cliente.rubro no puede ser vacío ni solo espacios si se incluye")
	}
	if !reNoBlanco.MatchString(s.Dispositivo.ID) || !reNoBlanco.MatchString(s.Dispositivo.Nombre) {
		return nil, fmt.Errorf("dispositivo.id y dispositivo.nombre son requeridos y no pueden ser solo espacios")
	}
	if !sistemasValidos[s.Dispositivo.Sistema] {
		return nil, fmt.Errorf("dispositivo.sistema inválido: %q", s.Dispositivo.Sistema)
	}
	if len(s.Transcripcion.Turnos) == 0 {
		return nil, fmt.Errorf("transcripcion.turnos no puede estar vacío")
	}
	if s.Transcripcion.DescartadosEco == nil || *s.Transcripcion.DescartadosEco < 0 {
		return nil, fmt.Errorf("transcripcion.descartados_eco debe ser un entero >= 0")
	}
	transMapa, _ := mapa["transcripcion"].(map[string]any)
	turnosCrudos, _ := transMapa["turnos"].([]any)
	for i, turno := range s.Transcripcion.Turnos {
		if i < len(turnosCrudos) {
			if tm, ok := turnosCrudos[i].(map[string]any); ok {
				if _, existeT := tm["t"]; !existeT {
					return nil, fmt.Errorf("turno %d: falta el campo requerido t", i)
				}
			}
		}
		if !quienValidos[turno.Quien] || (turno.T != nil && !reMarca.MatchString(*turno.T)) || !reNoBlanco.MatchString(turno.Texto) {
			return nil, fmt.Errorf("turno %d: datos inválidos", i)
		}
	}
	if err := validarRequisitos(s.Requisitos); err != nil {
		return nil, err
	}
	if s.BorradorS0 != nil {
		largo := utf8.RuneCountInString(s.BorradorS0.Resumen)
		if largo == 0 || largo > 1200 || !reNoBlanco.MatchString(s.BorradorS0.Resumen) {
			return nil, fmt.Errorf("borrador_s0.resumen inválido o fuera de rango (1..1200): %d", largo)
		}
		if s.BorradorS0.Preguntas == nil {
			return nil, fmt.Errorf("borrador_s0.preguntas es requerido")
		}
		for i, p := range s.BorradorS0.Preguntas {
			if !reNoBlanco.MatchString(p) {
				return nil, fmt.Errorf("borrador_s0.preguntas[%d] vacía o solo espacios", i)
			}
		}
	}
	if !reNoBlanco.MatchString(s.Origen.BotVersion) {
		return nil, fmt.Errorf("origen.bot_version es requerido y no puede ser solo espacios")
	}
	if !modosValidos[s.Origen.Modo] {
		return nil, fmt.Errorf("origen.modo inválido: %q", s.Origen.Modo)
	}
	return &s, nil
}

func validarRequisitos(r RequisitosWeir) error {
	if r.Formato != "weir.requirements/v1" {
		return fmt.Errorf("requisitos.formato inválido: %q", r.Formato)
	}
	if r.Items == nil {
		return fmt.Errorf("requisitos.items es requerido")
	}
	if r.RevisionesFallidas != nil && *r.RevisionesFallidas < 0 {
		return fmt.Errorf("requisitos.revisiones_fallidas debe ser >= 0")
	}
	for i, item := range r.Items {
		if !tiposValidos[item.Tipo] {
			return fmt.Errorf("item %d: tipo inválido %q", i, item.Tipo)
		}
		if !reNoBlanco.MatchString(item.Texto) || !reNoBlanco.MatchString(item.Cita) {
			return fmt.Errorf("item %d: texto y cita son requeridos y no pueden ser solo espacios", i)
		}
		if item.Cita2 != nil && !reNoBlanco.MatchString(*item.Cita2) {
			return fmt.Errorf("item %d: cita2 no puede ser vacía ni solo espacios", i)
		}
		if !estadosItemValidos[item.Estado] {
			return fmt.Errorf("item %d: estado inválido %q", i, item.Estado)
		}
		estadoEsperado := "dicho"
		if item.Tipo == "supuesto" {
			estadoEsperado = "supuesto"
		}
		if item.Estado != estadoEsperado {
			return fmt.Errorf("item %d (%s): se esperaba estado %q, tiene %q", i, item.Tipo, estadoEsperado, item.Estado)
		}
		if item.Confirmado == nil {
			return fmt.Errorf("item %d: confirmado es requerido", i)
		}
		if item.Pregunta == nil {
			return fmt.Errorf("item %d: pregunta es requerida", i)
		}
		if item.CriterioAceptacion != nil && !reNoBlanco.MatchString(*item.CriterioAceptacion) {
			return fmt.Errorf("item %d: criterio_aceptacion no puede ser vacío ni solo espacios", i)
		}
		if item.MediblePorMotor != nil && !medibleValidos[*item.MediblePorMotor] {
			return fmt.Errorf("item %d: medible_por_motor inválido", i)
		}
		if item.Tipo == "requisito" && (item.CriterioAceptacion == nil || item.MediblePorMotor == nil) {
			return fmt.Errorf("item %d: requisito requiere criterio_aceptacion y medible_por_motor", i)
		}
		if item.Tipo == "contradiccion" && item.Cita2 == nil {
			return fmt.Errorf("item %d: contradiccion requiere cita2", i)
		}
		if item.Resolucion != nil && !resolucionValidos[*item.Resolucion] {
			return fmt.Errorf("item %d: resolucion inválida %q", i, *item.Resolucion)
		}
		if item.ResolucionNota != nil && *item.ResolucionNota == "" {
			return fmt.Errorf("item %d: resolucion_nota no puede ser vacía", i)
		}
		if item.Revision != nil && (!veredictosValidos[item.Revision.Veredicto] || item.Revision.Razon == "") {
			return fmt.Errorf("item %d: revision inválida", i)
		}
	}
	return nil
}
