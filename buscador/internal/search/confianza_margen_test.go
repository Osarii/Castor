package search

import "testing"

func TestConfianzaMargenSoloMismaEscala(t *testing.T) {
	alto := 9.0
	r := Resultado{
		Orden: "reranker",
		Casos: []Caso{
			{ID: 1, Score: 9.0, PuntajeReranker: &alto},
			{ID: 2, Score: 0.016}, // sin puntaje de reranker (RerankTopN=1)
		},
	}
	c := calcularConfianza(r)
	if c.Margen != nil || c.Nivel != "baja" {
		t.Fatalf("no debe mezclar logit con RRF ni dar confianza alta: %+v", c)
	}
	bajo := 2.0
	r.Casos[1].PuntajeReranker = &bajo
	c = calcularConfianza(r)
	if c.Margen == nil || *c.Margen != 7.0 || c.Nivel != "alta" {
		t.Fatalf("con dos puntajes de reranker debe calcular margen 7 y alta: %+v", c)
	}
}

func TestNormalizarTextoBusquedaSoloRutaQuedaVacio(t *testing.T) {
	if got := normalizarTextoBusqueda("file:///tmp/app/main.go"); got != "" {
		t.Fatalf("se esperaba vacío (Buscar conserva el original): %q", got)
	}
}
