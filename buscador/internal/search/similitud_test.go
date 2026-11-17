package search

import (
	"context"
	"math"
	"testing"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/testfixture"
)

func TestDistanciaACosenoFormulaYCasosReales(t *testing.T) {
	cases := []struct {
		name     string
		distance float64
		wantCos  float64
		epsilon  float64
	}{
		{
			name:     "vectores idénticos (distancia 0)",
			distance: 0.0,
			wantCos:  1.0,
			epsilon:  1e-9,
		},
		{
			name:     "umbral de calibración 0.62",
			distance: math.Sqrt(2.0 * (1.0 - 0.62)), // sqrt(0.76) ≈ 0.8717797887
			wantCos:  0.62,
			epsilon:  1e-9,
		},
		{
			name:     "caso real similitud 0.80 (3-4-5 normalizado)",
			distance: math.Sqrt(2.0 * (1.0 - 0.80)), // sqrt(0.40) ≈ 0.6324555320
			wantCos:  0.80,
			epsilon:  1e-9,
		},
		{
			name:     "ángulo 60 grados (cos 0.50, distancia 1.0)",
			distance: 1.0,
			wantCos:  0.50,
			epsilon:  1e-9,
		},
		{
			name:     "vectores ortogonales (distancia sqrt(2), cos 0.0)",
			distance: math.Sqrt(2.0),
			wantCos:  0.0,
			epsilon:  1e-9,
		},
		{
			name:     "vectores opuestos (distancia 2.0, cos -1.0)",
			distance: 2.0,
			wantCos:  -1.0,
			epsilon:  1e-9,
		},
		{
			name:     "acotamiento superior ante jitter numérico",
			distance: -0.1,
			wantCos:  1.0,
			epsilon:  1e-9,
		},
		{
			name:     "acotamiento inferior ante distancias mayores a 2",
			distance: 2.5,
			wantCos:  -1.0,
			epsilon:  1e-9,
		},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got := distanciaACoseno(tc.distance)
			if math.Abs(got-tc.wantCos) > tc.epsilon {
				t.Fatalf("distanciaACoseno(%v) = %v, want %v (diff=%v)", tc.distance, got, tc.wantCos, math.Abs(got-tc.wantCos))
			}
		})
	}
}

func TestConfianzaModoDegradadoSinReranker(t *testing.T) {
	// Sin resultados
	if c := calcularConfianza(Resultado{}); c.Nivel != "ninguna" || c.Motivo != "sin resultados" {
		t.Fatalf("esperaba ninguna por sin resultados, got %+v", c)
	}

	// Sin reranker, coseno top-1 por debajo del umbral por defecto (0.62)
	simBaja := 0.50
	rBaja := Resultado{
		Casos:         []Caso{{ID: 1, Score: 0.016}, {ID: 2, Score: 0.015}},
		SimilitudTop1: &simBaja,
	}
	cBaja := calcularConfianza(rBaja)
	if cBaja.Nivel != "ninguna" || cBaja.Motivo != "sin caso parecido" {
		t.Fatalf("esperaba nivel ninguna y motivo 'sin caso parecido', got %+v", cBaja)
	}
	if cBaja.Margen == nil || math.Abs(*cBaja.Margen-0.001) > 1e-9 {
		t.Fatalf("esperaba margen calculado, got %+v", cBaja.Margen)
	}

	// Justo en el umbral 0.62 -> baja con motivo sin puntaje de reranker calibrado
	simUmbral := 0.62
	rUmbral := Resultado{
		Casos:         []Caso{{ID: 1, Score: 0.016}},
		SimilitudTop1: &simUmbral,
	}
	cUmbral := calcularConfianza(rUmbral)
	if cUmbral.Nivel != "baja" || cUmbral.Motivo != "sin puntaje de reranker calibrado" {
		t.Fatalf("esperaba nivel baja en umbral 0.62, got %+v", cUmbral)
	}

	// Por encima del umbral (0.85) -> baja con motivo sin puntaje de reranker calibrado
	simAlta := 0.85
	rAlta := Resultado{
		Casos:         []Caso{{ID: 1, Score: 0.016}},
		SimilitudTop1: &simAlta,
	}
	cAlta := calcularConfianza(rAlta)
	if cAlta.Nivel != "baja" || cAlta.Motivo != "sin puntaje de reranker calibrado" {
		t.Fatalf("esperaba nivel baja sobre umbral, got %+v", cAlta)
	}

	// Similitud nil (canal semántico no disponible) -> conserva comportamiento previo "baja"
	rNil := Resultado{
		Casos:         []Caso{{ID: 1, Score: 0.016}},
		SimilitudTop1: nil,
	}
	cNil := calcularConfianza(rNil)
	if cNil.Nivel != "baja" || cNil.Motivo != "sin puntaje de reranker calibrado" {
		t.Fatalf("esperaba nivel baja con similitud nil, got %+v", cNil)
	}

	// Umbral configurable por variable de entorno CASTOR_SIMILITUD_MIN
	t.Run("Umbral configurable por CASTOR_SIMILITUD_MIN", func(t *testing.T) {
		t.Setenv("CASTOR_SIMILITUD_MIN", "0.75")
		simMed := 0.70
		r := Resultado{
			Casos:         []Caso{{ID: 1, Score: 0.016}},
			SimilitudTop1: &simMed,
		}
		c := calcularConfianza(r)
		if c.Nivel != "ninguna" || c.Motivo != "sin caso parecido" {
			t.Fatalf("esperaba ninguna con umbral 0.75 y sim 0.70, got %+v", c)
		}

		simSobre := 0.78
		r.SimilitudTop1 = &simSobre
		c = calcularConfianza(r)
		if c.Nivel != "baja" {
			t.Fatalf("esperaba baja con umbral 0.75 y sim 0.78, got %+v", c)
		}
	})

	// Variable de entorno inválida usa el fallback 0.62
	t.Run("Variable inválida usa fallback 0.62", func(t *testing.T) {
		t.Setenv("CASTOR_SIMILITUD_MIN", "not-a-number")
		simSub := 0.60
		r := Resultado{
			Casos:         []Caso{{ID: 1, Score: 0.016}},
			SimilitudTop1: &simSub,
		}
		c := calcularConfianza(r)
		if c.Nivel != "ninguna" || c.Motivo != "sin caso parecido" {
			t.Fatalf("esperaba fallback 0.62 con variable inválida, got %+v", c)
		}

		simOk := 0.65
		r.SimilitudTop1 = &simOk
		c = calcularConfianza(r)
		if c.Nivel != "baja" {
			t.Fatalf("esperaba baja con fallback 0.62 y sim 0.65, got %+v", c)
		}
	})

	// Con reranker activo, no cambia el comportamiento actual
	t.Run("Reranker activo no se ve afectado", func(t *testing.T) {
		simMuyBaja := 0.20
		rerankPuntaje1 := 5.0
		rerankPuntaje2 := 2.0
		rRerank := Resultado{
			Orden:         "reranker",
			Casos:         []Caso{{ID: 1, Score: 0.016, PuntajeReranker: &rerankPuntaje1}, {ID: 2, Score: 0.015, PuntajeReranker: &rerankPuntaje2}},
			SimilitudTop1: &simMuyBaja,
		}
		c := calcularConfianza(rRerank)
		if c.Nivel != "alta" {
			t.Fatalf("reranker activo con puntaje alto debe mantener confianza alta, got %+v", c)
		}
	})
}

func TestMotorSemanticoSimilitudTop1(t *testing.T) {
	path := testfixture.Crear(t, 30)
	d, err := localdb.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}

	// Creamos perfiles en casos_vec_bge_m3:
	// Caso 9: vector [1, 0, 0, ...]
	// Caso 10: vector [0.8, 0.6, 0, ...] (similitud 0.8 con caso 9)
	for id := 1; id <= 30; id++ {
		v := make([]float32, 1024)
		if id == 9 {
			v[0] = 1.0
		} else if id == 10 {
			v[0] = 0.8
			v[1] = 0.6
		} else {
			v[2] = 1.0 // ortogonal
		}
		blob, _ := vec.SerializeFloat32(v)
		if _, err := d.Exec("INSERT INTO casos_vec_bge_m3(rowid,embedding) VALUES(?,?)", id, blob); err != nil {
			t.Fatal(err)
		}
		if _, err := d.Exec("INSERT INTO embeddings_meta VALUES(?,'bge-m3','fixture',1024,'2026-11-04T00:00:00Z')", id); err != nil {
			t.Fatal(err)
		}
	}
	d.Close()

	// 1. Consulta cuya embedding es idéntico al caso 9 -> SimilitudTop1 debe ser 1.0
	embIdentico := embedderFunc(func(context.Context, string) ([]float32, error) {
		v := make([]float32, 1024)
		v[0] = 1.0
		return v, nil
	})
	motor := Nuevo(reader(t, path), embIdentico, Opciones{Modelo: "bge-m3"})
	res, err := motor.Buscar(context.Background(), Consulta{Texto: "consulta-caso-9", K: 5})
	if err != nil {
		t.Fatal(err)
	}
	if res.SimilitudTop1 == nil {
		t.Fatal("SimilitudTop1 no debe ser nil")
	}
	if math.Abs(*res.SimilitudTop1-1.0) > 1e-5 {
		t.Fatalf("SimilitudTop1 = %v, want 1.0", *res.SimilitudTop1)
	}
	if res.Confianza.Nivel != "baja" {
		t.Fatalf("Confianza esperada 'baja', got %q (%s)", res.Confianza.Nivel, res.Confianza.Motivo)
	}

	// 2. Consulta con vector ortogonal a casos 9 y 10, pero idéntico a otros (v[2]=1.0)
	// Si consultamos con v[3]=1.0 (ortogonal a TODOS los casos, distancia sqrt(2), coseno 0.0)
	embLejano := embedderFunc(func(context.Context, string) ([]float32, error) {
		v := make([]float32, 1024)
		v[3] = 1.0
		return v, nil
	})
	motorLejano := Nuevo(reader(t, path), embLejano, Opciones{Modelo: "bge-m3"})
	resLejano, err := motorLejano.Buscar(context.Background(), Consulta{Texto: "consulta-sin-relacion", K: 5})
	if err != nil {
		t.Fatal(err)
	}
	if resLejano.SimilitudTop1 == nil {
		t.Fatal("SimilitudTop1 no debe ser nil para consulta lejana")
	}
	if math.Abs(*resLejano.SimilitudTop1-0.0) > 1e-5 {
		t.Fatalf("SimilitudTop1 = %v, want 0.0", *resLejano.SimilitudTop1)
	}
	// Con coseno 0.0 (< 0.62), la confianza debe ser "ninguna" con motivo "sin caso parecido"
	if resLejano.Confianza.Nivel != "ninguna" || resLejano.Confianza.Motivo != "sin caso parecido" {
		t.Fatalf("esperaba ninguna / sin caso parecido, got %+v", resLejano.Confianza)
	}

	// 3. Consulta con embedder nil -> SimilitudTop1 es nil
	motorSinEmb := Nuevo(reader(t, path), nil, Opciones{Modelo: "bge-m3"})
	resSinEmb, err := motorSinEmb.Buscar(context.Background(), Consulta{Texto: "E0001", K: 5})
	if err != nil {
		t.Fatal(err)
	}
	if resSinEmb.SimilitudTop1 != nil {
		t.Fatalf("SimilitudTop1 debe ser nil sin embedder, got %v", *resSinEmb.SimilitudTop1)
	}
}
