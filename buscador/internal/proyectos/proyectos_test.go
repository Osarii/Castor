package proyectos

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	"orchestor/buscador/internal/contrato"
	"orchestor/buscador/internal/cuentas"
)

func abrirBasePrueba(t *testing.T) (*cuentas.Almacen, *Almacen) {
	t.Helper()
	ruta := filepath.Join(t.TempDir(), "test-proyectos.db")
	cAlmacen, err := cuentas.Abrir(ruta, nil)
	if err != nil {
		t.Fatalf("abrir cuentas: %v", err)
	}
	t.Cleanup(func() { _ = cAlmacen.Close() })

	pAlmacen, err := NuevoAlmacen(cAlmacen.DB())
	if err != nil {
		t.Fatalf("nuevo almacen proyectos: %v", err)
	}
	return cAlmacen, pAlmacen
}

func sesionEjemplo(t *testing.T) *contrato.SesionEntrevista {
	t.Helper()
	raw, err := os.ReadFile("../../api/contratos/sesion-entrevista.v1.ejemplo.json")
	if err != nil {
		t.Fatalf("leer ejemplo: %v", err)
	}
	s, err := contrato.DecodificarSesion(raw)
	if err != nil {
		t.Fatalf("decodificar ejemplo: %v", err)
	}
	return s
}

func TestCrearObtenerYListarProyectosPorCuenta(t *testing.T) {
	cAlmacen, pAlmacen := abrirBasePrueba(t)
	ctx := context.Background()

	_, h1, _ := cuentas.GenerarToken()
	_, h2, _ := cuentas.GenerarToken()
	u1, err := cAlmacen.CrearUsuario(ctx, "fde1", cuentas.RolProbador, h1)
	if err != nil {
		t.Fatal(err)
	}
	u2, err := cAlmacen.CrearUsuario(ctx, "fde2", cuentas.RolProbador, h2)
	if err != nil {
		t.Fatal(err)
	}

	fijo := time.Date(2026, 11, 17, 8, 30, 0, 0, time.UTC)
	pAlmacen.Ahora = func() time.Time { return fijo }

	s := sesionEjemplo(t)
	proy, err := pAlmacen.CrearDesdeSesion(ctx, u1.ID, s)
	if err != nil {
		t.Fatalf("CrearDesdeSesion falló: %v", err)
	}

	if proy.SesionID != s.ID || proy.Nombre != "Panadería La Espiga" || proy.DispositivoID != "pc" || proy.Dispositivo != "pc" {
		t.Fatalf("campos principales incorrectos: %+v", proy)
	}
	if proy.Iniciales != "PE" || proy.Estado != "nuevo" || proy.Creado != "2026-11-17T08:30:00Z" {
		t.Fatalf("metadatos visuales o fecha incorrectos: %+v", proy)
	}
	if proy.Cliente.Nombre != "Panadería La Espiga" || proy.Cliente.Rubro == nil || *proy.Cliente.Rubro != "Panadería y pastelería" {
		t.Fatalf("cliente no conservado: %+v", proy.Cliente)
	}
	if len(proy.Etapas) != 2 || len(proy.Tareas) != 1 {
		t.Fatalf("etapas o tareas inesperadas: %+v", proy)
	}

	// Idempotencia al volver a crear para la misma sesión y cuenta
	proy2, err := pAlmacen.CrearDesdeSesion(ctx, u1.ID, s)
	if err != nil || proy2.ID != proy.ID {
		t.Fatalf("creación repetida no fue idempotente: %+v %v", proy2, err)
	}

	// Obtener por ID para cuenta u1
	obtenido, err := pAlmacen.Obtener(ctx, u1.ID, proy.ID)
	if err != nil || obtenido.ID != proy.ID || obtenido.SesionID != s.ID {
		t.Fatalf("Obtener para u1 falló: %+v %v", obtenido, err)
	}

	// Aislamiento: cuenta u2 no puede ver el proyecto de u1
	if _, err := pAlmacen.Obtener(ctx, u2.ID, proy.ID); !errors.Is(err, ErrProyectoNoEncontrado) {
		t.Fatalf("u2 no debe ver el proyecto de u1, err=%v", err)
	}

	listaU1, err := pAlmacen.Listar(ctx, u1.ID)
	if err != nil || len(listaU1) != 1 {
		t.Fatalf("Listar u1 esperaba 1 proyecto, obtuvo %d (%v)", len(listaU1), err)
	}

	listaU2, err := pAlmacen.Listar(ctx, u2.ID)
	if err != nil || len(listaU2) != 0 {
		t.Fatalf("Listar u2 esperaba 0 proyectos, obtuvo %d (%v)", len(listaU2), err)
	}
}
