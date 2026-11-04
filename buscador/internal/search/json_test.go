package search

import (
	"encoding/json"
	"math"
	"reflect"
	"testing"
	"time"
)

func TestJSONDurations(t *testing.T) {
	check := func(t *testing.T, raw json.RawMessage, want time.Duration) {
		t.Helper()
		var fields struct {
			Duracion   *int64   `json:"duracion"`
			DuracionMS *float64 `json:"duracion_ms"`
		}
		if err := json.Unmarshal(raw, &fields); err != nil {
			t.Fatal(err)
		}
		if fields.Duracion == nil || *fields.Duracion != int64(want) {
			t.Fatalf("nanosecond duration changed: %s", raw)
		}
		expectedMS := float64(want) / float64(time.Millisecond)
		if fields.DuracionMS == nil || math.Abs(*fields.DuracionMS-expectedMS) > 1e-12 {
			t.Fatalf("missing or truncated milliseconds: %s, want %g", raw, expectedMS)
		}
	}
	for _, duration := range []time.Duration{0, 1500250 * time.Nanosecond, 5 * time.Second} {
		t.Run(duration.String(), func(t *testing.T) {
			channel := EstadoCanal{Usado: true, Resultados: 1, Motivo: "fixture", Duracion: duration}
			result := Resultado{
				Casos:    []Caso{{ID: 7, Mensaje: "conexión", Soluciones: []Solucion{}, Fuentes: []Fuente{}}},
				Canales:  map[string]EstadoCanal{"exacto": channel},
				Duracion: duration,
			}
			raw, err := json.Marshal(result)
			if err != nil {
				t.Fatal(err)
			}
			check(t, raw, duration)
			var object struct {
				Canales map[string]json.RawMessage `json:"canales"`
			}
			if err := json.Unmarshal(raw, &object); err != nil {
				t.Fatal(err)
			}
			check(t, object.Canales["exacto"], duration)
			rawChannel, err := json.Marshal(channel)
			if err != nil {
				t.Fatal(err)
			}
			check(t, rawChannel, duration)
			var decoded Resultado
			if err := json.Unmarshal(raw, &decoded); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(decoded, result) {
				t.Fatalf("existing result fields changed: got=%+v want=%+v", decoded, result)
			}
		})
	}
}
