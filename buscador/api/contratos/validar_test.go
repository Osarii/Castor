package contratos

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"
	"unicode/utf8"
)

const (
	rutaEsquema = "sesion-entrevista.v1.schema.json"
	rutaEjemplo = "sesion-entrevista.v1.ejemplo.json"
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

type (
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
	Cliente struct {
		Nombre string  `json:"nombre"`
		Rubro  *string `json:"rubro,omitempty"`
	}
	Dispositivo struct {
		ID      string `json:"id"`
		Nombre  string `json:"nombre"`
		Sistema string `json:"sistema"`
	}
	Transcripcion struct {
		Turnos         []Turno `json:"turnos"`
		DescartadosEco *int    `json:"descartados_eco"`
	}
	Turno struct {
		Quien string  `json:"quien"`
		T     *string `json:"t"`
		Texto string  `json:"texto"`
	}
	RequisitosWeir struct {
		Formato            string          `json:"formato"`
		Items              []ItemRequisito `json:"items"`
		RevisionesFallidas *int            `json:"revisiones_fallidas,omitempty"`
	}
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
	RevisionCita struct {
		Veredicto string `json:"veredicto"`
		Razon     string `json:"razon"`
	}
	BorradorS0 struct {
		Resumen   string   `json:"resumen"`
		Preguntas []string `json:"preguntas"`
	}
	Origen struct {
		BotVersion string `json:"bot_version"`
		Modo       string `json:"modo"`
	}
)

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

// validarSesion comprueba con la biblioteca estándar que el JSON cumpla los
// campos requeridos, tipos, prohibición de propiedades desconocidas y
// enumeraciones definidos en sesion-entrevista.v1.schema.json.
func validarSesion(raw []byte) error {
	var mapa map[string]any
	if err := json.Unmarshal(raw, &mapa); err != nil {
		return fmt.Errorf("JSON inválido: %w", err)
	}
	for _, req := range []string{"formato", "id", "creada", "cliente", "dispositivo", "transcripcion", "requisitos", "origen"} {
		if _, ok := mapa[req]; !ok {
			return fmt.Errorf("falta campo raíz requerido: %s", req)
		}
	}
	if _, tieneFDE := mapa["fde"]; tieneFDE {
		return fmt.Errorf("la cuenta del FDE no debe enviarse en el JSON")
	}
	if err := rechazarNulos(mapa, ""); err != nil {
		return err
	}
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.DisallowUnknownFields()
	var s SesionEntrevista
	if err := dec.Decode(&s); err != nil {
		return fmt.Errorf("estructura o campo desconocido: %w", err)
	}
	if s.Formato != "castor.sesion/v1" {
		return fmt.Errorf("formato inválido: %q", s.Formato)
	}
	if !reUUID.MatchString(s.ID) {
		return fmt.Errorf("id no es un UUID válido: %q", s.ID)
	}
	if !reFecha.MatchString(s.Creada) {
		return fmt.Errorf("creada no cumple ISO 8601: %q", s.Creada)
	}
	if !reNoBlanco.MatchString(s.Cliente.Nombre) {
		return fmt.Errorf("cliente.nombre es requerido y no puede ser solo espacios")
	}
	if s.Cliente.Rubro != nil && !reNoBlanco.MatchString(*s.Cliente.Rubro) {
		return fmt.Errorf("cliente.rubro no puede ser vacío ni solo espacios si se incluye")
	}
	if !reNoBlanco.MatchString(s.Dispositivo.ID) || !reNoBlanco.MatchString(s.Dispositivo.Nombre) {
		return fmt.Errorf("dispositivo.id y dispositivo.nombre son requeridos y no pueden ser solo espacios")
	}
	if !sistemasValidos[s.Dispositivo.Sistema] {
		return fmt.Errorf("dispositivo.sistema inválido: %q", s.Dispositivo.Sistema)
	}
	if len(s.Transcripcion.Turnos) == 0 {
		return fmt.Errorf("transcripcion.turnos no puede estar vacío")
	}
	if s.Transcripcion.DescartadosEco == nil || *s.Transcripcion.DescartadosEco < 0 {
		return fmt.Errorf("transcripcion.descartados_eco debe ser un entero >= 0")
	}
	transMapa, _ := mapa["transcripcion"].(map[string]any)
	turnosCrudos, _ := transMapa["turnos"].([]any)
	for i, turno := range s.Transcripcion.Turnos {
		if i < len(turnosCrudos) {
			if tm, ok := turnosCrudos[i].(map[string]any); ok {
				if _, existeT := tm["t"]; !existeT {
					return fmt.Errorf("turno %d: falta el campo requerido t", i)
				}
			}
		}
		if !quienValidos[turno.Quien] || (turno.T != nil && !reMarca.MatchString(*turno.T)) || !reNoBlanco.MatchString(turno.Texto) {
			return fmt.Errorf("turno %d: datos inválidos", i)
		}
	}
	if err := validarRequisitos(s.Requisitos); err != nil {
		return err
	}
	if s.BorradorS0 != nil {
		largo := utf8.RuneCountInString(s.BorradorS0.Resumen)
		if largo == 0 || largo > 1200 || !reNoBlanco.MatchString(s.BorradorS0.Resumen) {
			return fmt.Errorf("borrador_s0.resumen inválido o fuera de rango (1..1200): %d", largo)
		}
		if s.BorradorS0.Preguntas == nil {
			return fmt.Errorf("borrador_s0.preguntas es requerido")
		}
		for i, p := range s.BorradorS0.Preguntas {
			if !reNoBlanco.MatchString(p) {
				return fmt.Errorf("borrador_s0.preguntas[%d] vacía o solo espacios", i)
			}
		}
	}
	if !reNoBlanco.MatchString(s.Origen.BotVersion) {
		return fmt.Errorf("origen.bot_version es requerido y no puede ser solo espacios")
	}
	if !modosValidos[s.Origen.Modo] {
		return fmt.Errorf("origen.modo inválido: %q", s.Origen.Modo)
	}
	return nil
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

func TestEsquemaJSON202012Estructura(t *testing.T) {
	raw, err := os.ReadFile(rutaEsquema)
	if err != nil {
		t.Fatalf("no se pudo leer %s: %v", rutaEsquema, err)
	}
	var doc map[string]any
	if err := json.Unmarshal(raw, &doc); err != nil {
		t.Fatalf("esquema JSON inválido: %v", err)
	}
	if doc["$schema"] != "https://json-schema.org/draft/2020-12/schema" {
		t.Fatalf("$schema inesperado: %v", doc["$schema"])
	}
	props, ok := doc["properties"].(map[string]any)
	if !ok {
		t.Fatal("faltan properties en el esquema raíz")
	}
	for _, campo := range []string{"formato", "id", "creada", "cliente", "dispositivo", "transcripcion", "requisitos", "borrador_s0", "origen"} {
		if _, existe := props[campo]; !existe {
			t.Errorf("falta propiedad %q en el esquema", campo)
		}
	}
	if _, existeFDE := props["fde"]; existeFDE {
		t.Error("el esquema no debe incluir la cuenta del FDE en el JSON")
	}
}

func TestEjemploCumpleContrato(t *testing.T) {
	raw, err := os.ReadFile(rutaEjemplo)
	if err != nil {
		t.Fatalf("no se pudo leer %s: %v", rutaEjemplo, err)
	}
	if err := validarSesion(raw); err != nil {
		t.Fatalf("el ejemplo no cumple el contrato: %v", err)
	}
	for _, marcaValida := range []string{"05:30", "01:02:10"} {
		var m map[string]any
		if err := json.Unmarshal(raw, &m); err != nil {
			t.Fatal(err)
		}
		m["transcripcion"].(map[string]any)["turnos"].([]any)[0].(map[string]any)["t"] = marcaValida
		conMarca, err := json.Marshal(m)
		if err != nil {
			t.Fatal(err)
		}
		if err := validarSesion(conMarca); err != nil {
			t.Fatalf("se esperaba marca de tiempo válida %q: %v", marcaValida, err)
		}
	}
}

func TestRechazaMutacionesInvalidas(t *testing.T) {
	baseRaw, err := os.ReadFile(rutaEjemplo)
	if err != nil {
		t.Fatal(err)
	}
	clonar := func() map[string]any {
		var m map[string]any
		if err := json.Unmarshal(baseRaw, &m); err != nil {
			t.Fatal(err)
		}
		return m
	}
	buscarItemPorTipo := func(m map[string]any, tipo string) map[string]any {
		for _, it := range m["requisitos"].(map[string]any)["items"].([]any) {
			if itemMap := it.(map[string]any); itemMap["tipo"] == tipo {
				return itemMap
			}
		}
		t.Fatalf("no se encontró ítem con tipo %q", tipo)
		return nil
	}

	casos := []struct {
		nombre string
		mutar  func(map[string]any)
	}{
		{"formato incorrecto", func(m map[string]any) { m["formato"] = "castor.sesion/v2" }},
		{"falta id", func(m map[string]any) { delete(m, "id") }},
		{"uuid invalido", func(m map[string]any) { m["id"] = "no-es-uuid" }},
		{"sistema invalido", func(m map[string]any) { m["dispositivo"].(map[string]any)["sistema"] = "linux" }},
		{"quien invalido", func(m map[string]any) {
			m["transcripcion"].(map[string]any)["turnos"].([]any)[0].(map[string]any)["quien"] = "otro"
		}},
		{"turno.t invalido (1:2)", func(m map[string]any) {
			m["transcripcion"].(map[string]any)["turnos"].([]any)[0].(map[string]any)["t"] = "1:2"
		}},
		{"modo origen invalido", func(m map[string]any) { m["origen"].(map[string]any)["modo"] = "automatico" }},
		{"tipo requisito weir invalido", func(m map[string]any) { buscarItemPorTipo(m, "requisito")["tipo"] = "otro_tipo" }},
		{"contradiccion sin cita2", func(m map[string]any) { delete(buscarItemPorTipo(m, "contradiccion"), "cita2") }},
		{"cadena solo espacios en blanco (pattern \\S)", func(m map[string]any) { m["cliente"].(map[string]any)["nombre"] = "   \t  " }},
		{"revisiones_fallidas negativo", func(m map[string]any) { m["requisitos"].(map[string]any)["revisiones_fallidas"] = -1 }},
		{"resolucion_nota vacia", func(m map[string]any) { buscarItemPorTipo(m, "contradiccion")["resolucion_nota"] = "" }},
		{"rubro null", func(m map[string]any) { m["cliente"].(map[string]any)["rubro"] = nil }},
		{"resumen s0 mayor a 1200 caracteres", func(m map[string]any) {
			m["borrador_s0"].(map[string]any)["resumen"] = strings.Repeat("a", 1201)
		}},
		{"campo raiz desconocido (fde)", func(m map[string]any) { m["fde"] = "fde@castor.local" }},
	}

	for _, tc := range casos {
		t.Run(tc.nombre, func(t *testing.T) {
			m := clonar()
			tc.mutar(m)
			mutado, err := json.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			if err := validarSesion(mutado); err == nil {
				t.Fatalf("se esperaba error de validación para %q", tc.nombre)
			}
		})
	}
}
