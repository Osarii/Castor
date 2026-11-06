package feedback

import (
	"context"
	"path/filepath"
	"testing"
	"time"

	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/testfixture"
)

// incrustadorFijo devuelve el vector de consulta que casa con los embeddings
// del fixture (v[1]=1), con lo que el canal semántico encuentra casos siempre.
type incrustadorFijo struct{}

func (incrustadorFijo) EmbedQuery(context.Context, string) ([]float32, error) {
	v := make([]float32, 768)
	v[1] = 1
	return v, nil
}

// Con votos.db bloqueada (su única conexión del pool no se libera, como
// cuando sqlite la tiene bloqueada), la consulta de ranking debe cortar por
// TiempoEsperaVotos (150 ms) y la búsqueda completa responde bien sin el
// ajuste, en vez de esperar los 3000 ms de busy_timeout por búsqueda.
func TestBusquedaConVotosBloqueados(t *testing.T) {
	if search.TiempoEsperaVotos != 150*time.Millisecond {
		t.Fatalf("la espera de votos cambió: %v", search.TiempoEsperaVotos)
	}
	path := testfixture.Crear(t, 30)
	db, err := localdb.AbrirLectura(path)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	fixtureFingerprint := "0000000000000000000000000000000000000000000000000000000000000001"

	a, err := Abrir(filepath.Join(t.TempDir(), "votos.db"))
	if err != nil {
		t.Fatal(err)
	}
	defer a.Close()
	ctx := context.Background()
	for _, votante := range []string{"v1", "v2", "v3"} {
		if _, err := a.Registrar(ctx, "s1", fixtureFingerprint, true, a.Hash(votante)); err != nil {
			t.Fatal(err)
		}
	}
	// Bloqueo: la tienda tiene MaxOpenConns(1); una conexión retenida deja la
	// base inaccesible para cualquier consulta nueva hasta soltarla.
	sostenida, err := a.db.Conn(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { sostenida.Close() })

	principio := time.Now()
	motor := search.Nuevo(db, incrustadorFijo{}, search.Opciones{Votos: a, VotosActivar: true, VotosAlfa: 0.2})
	result, err := motor.Buscar(ctx, search.Consulta{Texto: "TS2307", K: 5})
	transcurrido := time.Since(principio)
	if err != nil {
		t.Fatalf("la búsqueda con votos bloqueados debe responder: %v", err)
	}
	if len(result.Casos) == 0 {
		t.Fatal("la búsqueda debía encontrar casos en el fixture")
	}
	if estado := result.Canales["votos"]; estado.Usado || estado.Motivo != "votos no disponibles" {
		t.Fatalf("estado del canal votos con base bloqueada: %+v", estado)
	}
	if transcurrido < search.TiempoEsperaVotos {
		t.Fatalf("cortó antes de la espera configurada: %v", transcurrido)
	}
	if transcurrido > search.TiempoEsperaVotos+750*time.Millisecond {
		t.Fatalf("la búsqueda tardó demasiado con votos.db bloqueada: %v", transcurrido)
	}
	// Sin bloqueo, la misma consulta aplica el ajuste (3 positivos: factor 1.06).
	if err := sostenida.Close(); err != nil {
		t.Fatal(err)
	}
	result, err = motor.Buscar(ctx, search.Consulta{Texto: "TS2307", K: 5})
	if err != nil {
		t.Fatal(err)
	}
	if estado := result.Canales["votos"]; !estado.Usado || estado.Motivo != "ajuste por votos" {
		t.Fatalf("sin bloqueo el ajuste debe aplicarse: %+v", estado)
	}
}
