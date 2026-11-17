package dispositivos

import (
	"context"
	"path/filepath"
	"testing"
	"time"

	"orchestor/buscador/internal/cuentas"
)

func abrirDispositivosPrueba(t *testing.T, umbral time.Duration) (*cuentas.Almacen, *Almacen) {
	t.Helper()
	ruta := filepath.Join(t.TempDir(), "test-dispositivos.db")
	cAlmacen, err := cuentas.Abrir(ruta, nil)
	if err != nil {
		t.Fatalf("abrir cuentas: %v", err)
	}
	t.Cleanup(func() { _ = cAlmacen.Close() })

	dAlmacen, err := NuevoAlmacen(cAlmacen.DB(), umbral)
	if err != nil {
		t.Fatalf("nuevo almacen dispositivos: %v", err)
	}
	return cAlmacen, dAlmacen
}

func TestLatidoVentanaEnLineaYAislamiento(t *testing.T) {
	cAlmacen, dAlmacen := abrirDispositivosPrueba(t, 120*time.Second)
	ctx := context.Background()

	_, h1, _ := cuentas.GenerarToken()
	_, h2, _ := cuentas.GenerarToken()
	u1, _ := cAlmacen.CrearUsuario(ctx, "fde1", cuentas.RolProbador, h1)
	u2, _ := cAlmacen.CrearUsuario(ctx, "fde2", cuentas.RolProbador, h2)

	reloj := time.Date(2026, 11, 17, 8, 29, 45, 0, time.UTC)
	dAlmacen.Ahora = func() time.Time { return reloj }

	// 1. Registrar latido inicial
	disp, err := dAlmacen.RegistrarLatido(ctx, u1.ID, []byte(`{"id":"pc","nombre":"PC Windows","sistema":"windows"}`))
	if err != nil {
		t.Fatalf("RegistrarLatido falló: %v", err)
	}
	if !disp.EnLinea || disp.UltimoLatido != "2026-11-17T08:29:45Z" {
		t.Fatalf("dispositivo recién registrado debe estar en línea: %+v", disp)
	}

	// 2. A los 119 segundos sigue en_linea = true
	reloj = reloj.Add(119 * time.Second)
	lista, err := dAlmacen.Listar(ctx, u1.ID)
	if err != nil || len(lista) != 1 || !lista[0].EnLinea {
		t.Fatalf("a los 119s debía seguir en_linea=true: %+v %v", lista, err)
	}

	// 3. A los 120 segundos exactos pasa a en_linea = false (< 120 s requerido)
	reloj = reloj.Add(1 * time.Second)
	lista, err = dAlmacen.Listar(ctx, u1.ID)
	if err != nil || len(lista) != 1 || lista[0].EnLinea {
		t.Fatalf("a los 120s debía estar en_linea=false: %+v %v", lista, err)
	}

	// 4. Nuevo latido actualiza nombre y vuelve a poner en_linea = true
	_, err = dAlmacen.RegistrarLatido(ctx, u1.ID, []byte(`{"id":"pc","nombre":"PC Oficina","sistema":"windows"}`))
	if err != nil {
		t.Fatalf("actualizar latido falló: %v", err)
	}
	lista, err = dAlmacen.Listar(ctx, u1.ID)
	if err != nil || len(lista) != 1 || !lista[0].EnLinea || lista[0].Nombre != "PC Oficina" {
		t.Fatalf("tras nuevo latido debía estar en línea y con nombre actualizado: %+v", lista)
	}

	// 5. Cuenta u2 no ve dispositivos de u1
	listaU2, err := dAlmacen.Listar(ctx, u2.ID)
	if err != nil || len(listaU2) != 0 {
		t.Fatalf("u2 no debe ver dispositivos de u1: %+v", listaU2)
	}

	// 6. Entradas inválidas
	invalidos := []string{
		`{`,
		`{"id":"","nombre":"PC","sistema":"windows"}`,
		`{"id":"pc","nombre":"   ","sistema":"windows"}`,
		`{"id":"pc","nombre":"PC","sistema":"linux"}`,
		`{"id":"pc","nombre":"PC","sistema":"windows","extra":1}`,
		`{"id":null,"nombre":"PC","sistema":"mac"}`,
	}
	for _, caso := range invalidos {
		if _, err := dAlmacen.RegistrarLatido(ctx, u1.ID, []byte(caso)); err == nil {
			t.Errorf("se esperaba error de validación para %s", caso)
		}
	}
}
