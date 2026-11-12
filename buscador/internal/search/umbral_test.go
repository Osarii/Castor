package search

import (
	"context"
	"testing"

	"orchestor/buscador/internal/testfixture"
)

func TestParseUmbral(t *testing.T) {
	for _, off := range []string{"", " ", "off", "OFF", "no"} {
		if u, err := ParseUmbral(off); u != nil || err != nil {
			t.Fatalf("%q debería desactivar: %v %v", off, u, err)
		}
	}
	if u, err := ParseUmbral(UmbralPorOmision); err != nil || u == nil || *u != -2.5 {
		t.Fatal(u, err)
	}
	for _, malo := range []string{"abc", "NaN", "Inf", "100", "-51"} {
		if _, err := ParseUmbral(malo); err == nil {
			t.Fatalf("%q debería fallar", malo)
		}
	}
}

func TestUmbralRerankerMarcaSinCoincidencia(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 30))
	umbral := -2.5
	casos := []struct {
		nombre  string
		puntaje []float64
		umbral  *float64
		sin     bool
	}{
		{"bajo el umbral", []float64{-8, -9, -10}, &umbral, true},
		{"sobre el umbral", []float64{-8, 1, -10}, &umbral, false},
		{"igual al umbral", []float64{-2.5, -9, -10}, &umbral, false},
		{"umbral apagado", []float64{-8, -9, -10}, nil, false},
	}
	for _, c := range casos {
		t.Run(c.nombre, func(t *testing.T) {
			ranker := rankerFunc(func(context.Context, string, []string) ([]float64, error) { return c.puntaje, nil })
			got, err := Nuevo(db, nil, Opciones{Reranker: ranker, RerankTopN: 3, UmbralReranker: c.umbral}).Buscar(context.Background(), Consulta{Texto: "general", K: 20})
			if err != nil || !got.Canales["reranker"].Usado {
				t.Fatal(got, err)
			}
			if got.SinCoincidencia != c.sin {
				t.Fatalf("SinCoincidencia=%v, esperado %v", got.SinCoincidencia, c.sin)
			}
			if got.Casos[0].PuntajeReranker == nil || got.Casos[3].PuntajeReranker != nil {
				t.Fatal("el puntaje solo debe estar en los casos reordenados")
			}
		})
	}
}

func TestUmbralNoAplicaSinReranker(t *testing.T) {
	db := reader(t, testfixture.Crear(t, 30))
	umbral := 100.0
	got, err := Nuevo(db, nil, Opciones{UmbralReranker: &umbral}).Buscar(context.Background(), Consulta{Texto: "general", K: 5})
	if err != nil || got.SinCoincidencia {
		t.Fatal(got.SinCoincidencia, err)
	}
}
