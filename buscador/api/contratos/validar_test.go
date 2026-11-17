package contratos

import (
	"encoding/json"
	"os"
	"strings"
	"testing"

	"orchestor/buscador/internal/contrato"
)

const (
	rutaEsquema = "sesion-entrevista.v1.schema.json"
	rutaEjemplo = "sesion-entrevista.v1.ejemplo.json"
)

func validarSesion(raw []byte) error {
	return contrato.ValidarSesion(raw)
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
