package sesiones

import (
	"context"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	"orchestor/buscador/internal/cuentas"
	"orchestor/buscador/internal/proyectos"
)

func abrirAlmacenesPrueba(t *testing.T) (*cuentas.Almacen, *Almacen, *proyectos.Almacen) {
	t.Helper()
	ruta := filepath.Join(t.TempDir(), "test-sesiones.db")
	cAlmacen, err := cuentas.Abrir(ruta, nil)
	if err != nil {
		t.Fatalf("abrir cuentas: %v", err)
	}
	t.Cleanup(func() { _ = cAlmacen.Close() })

	pAlmacen, err := proyectos.NuevoAlmacen(cAlmacen.DB())
	if err != nil {
		t.Fatalf("nuevo almacen proyectos: %v", err)
	}
	sAlmacen, err := NuevoAlmacen(cAlmacen.DB(), pAlmacen)
	if err != nil {
		t.Fatalf("nuevo almacen sesiones: %v", err)
	}
	return cAlmacen, sAlmacen, pAlmacen
}

func leerEjemploRaw(t *testing.T) []byte {
	t.Helper()
	raw, err := os.ReadFile("../../api/contratos/sesion-entrevista.v1.ejemplo.json")
	if err != nil {
		t.Fatalf("leer ejemplo: %v", err)
	}
	return raw
}

func TestCicloDeVidaSesionesEIdempotencia(t *testing.T) {
	cAlmacen, sAlmacen, pAlmacen := abrirAlmacenesPrueba(t)
	ctx := context.Background()

	_, h1, _ := cuentas.GenerarToken()
	_, h2, _ := cuentas.GenerarToken()
	u1, _ := cAlmacen.CrearUsuario(ctx, "fde1", cuentas.RolProbador, h1)
	u2, _ := cAlmacen.CrearUsuario(ctx, "fde2", cuentas.RolProbador, h2)

	fijo := time.Date(2026, 11, 17, 8, 27, 5, 0, time.UTC)
	sAlmacen.Ahora = func() time.Time { return fijo }

	raw := leerEjemploRaw(t)

	// 1. Registro nuevo -> creada=true
	res, creada, err := sAlmacen.Registrar(ctx, u1.ID, raw)
	if err != nil || !creada {
		t.Fatalf("esperaba sesión nueva creada=true, err=%v", err)
	}
	if res.Estado != EstadoPendiente || res.Hallazgos != 7 || res.Contradicciones != 1 {
		t.Fatalf("resumen inesperado: %+v", res)
	}
	if res.PorTipo.Requisito != 1 || res.PorTipo.Contradiccion != 1 || res.PorTipo.PreguntaPendiente != 1 {
		t.Fatalf("conteo por_tipo inesperado: %+v", res.PorTipo)
	}

	// 2. Reenvío idéntico -> creada=false (idempotente)
	res2, creada2, err := sAlmacen.Registrar(ctx, u1.ID, raw)
	if err != nil || creada2 {
		t.Fatalf("esperaba idempotencia creada=false, obtuvo creada=%v err=%v", creada2, err)
	}
	if res2.ID != res.ID || res2.Hallazgos != 7 {
		t.Fatalf("resumen en reenvío idempotente cambió: %+v", res2)
	}

	// 3. Reenvío con mismo ID pero distinto contenido -> ErrConflictoContenido
	var mapa map[string]any
	_ = json.Unmarshal(raw, &mapa)
	mapa["cliente"].(map[string]any)["nombre"] = "Otro Cliente Distinto"
	rawDistinto, _ := json.Marshal(mapa)
	if _, _, err := sAlmacen.Registrar(ctx, u1.ID, rawDistinto); !errors.Is(err, ErrConflictoContenido) {
		t.Fatalf("esperaba ErrConflictoContenido, obtuvo %v", err)
	}

	// 4. Bandeja de entrada (estado=pendiente)
	pendientes, err := sAlmacen.Listar(ctx, u1.ID, "pendiente")
	if err != nil || len(pendientes) != 1 {
		t.Fatalf("esperaba 1 sesión pendiente, obtuvo %d (%v)", len(pendientes), err)
	}

	// Filtro inválido
	if _, err := sAlmacen.Listar(ctx, u1.ID, "desconocido"); !errors.Is(err, ErrEstadoInvalido) {
		t.Fatalf("esperaba ErrEstadoInvalido, obtuvo %v", err)
	}

	// 5. Privacidad entre cuentas: u2 no ve la sesión de u1
	listaU2, err := sAlmacen.Listar(ctx, u2.ID, "")
	if err != nil || len(listaU2) != 0 {
		t.Fatalf("u2 no debe ver sesiones de u1: %+v", listaU2)
	}
	if _, err := sAlmacen.ObtenerDetalle(ctx, u2.ID, res.ID); !errors.Is(err, ErrSesionNoEncontrada) {
		t.Fatalf("u2 no debe obtener detalle de u1: %v", err)
	}

	// 6. Detalle antes de aceptar -> proyecto_id nil
	detalle, err := sAlmacen.ObtenerDetalle(ctx, u1.ID, res.ID)
	if err != nil {
		t.Fatalf("ObtenerDetalle falló: %v", err)
	}
	if detalle.Estado != EstadoPendiente || detalle.ProyectoID != nil || detalle.Recibida != "2026-11-17T08:27:05Z" {
		t.Fatalf("metadatos de detalle inesperados: %+v", detalle)
	}

	// 7. Aceptar sesión -> crea proyecto y pasa a aceptada
	aceptada, err := sAlmacen.Aceptar(ctx, u1.ID, res.ID)
	if err != nil || aceptada.Estado != EstadoAceptada {
		t.Fatalf("Aceptar falló: %+v %v", aceptada, err)
	}

	detalleAceptada, err := sAlmacen.ObtenerDetalle(ctx, u1.ID, res.ID)
	if err != nil || detalleAceptada.ProyectoID == nil {
		t.Fatalf("detalle tras aceptar debe incluir proyecto_id: %+v %v", detalleAceptada, err)
	}

	proy, err := pAlmacen.Obtener(ctx, u1.ID, *detalleAceptada.ProyectoID)
	if err != nil || proy.SesionID != res.ID {
		t.Fatalf("proyecto creado no coincide: %+v %v", proy, err)
	}

	// 8. Intentar descartar una sesión ya aceptada -> ErrConflictoEstado
	if _, err := sAlmacen.Descartar(ctx, u1.ID, res.ID); !errors.Is(err, ErrConflictoEstado) {
		t.Fatalf("descartar sesión aceptada debía dar ErrConflictoEstado, dio %v", err)
	}

	// 9. Registrar otra sesión para u2 y descartarla
	if _, _, err := sAlmacen.Registrar(ctx, u2.ID, raw); err != nil {
		t.Fatalf("u2 registrar: %v", err)
	}
	desc, err := sAlmacen.Descartar(ctx, u2.ID, res.ID)
	if err != nil || desc.Estado != EstadoDescartada {
		t.Fatalf("Descartar para u2 falló: %+v %v", desc, err)
	}
	if _, err := sAlmacen.Aceptar(ctx, u2.ID, res.ID); !errors.Is(err, ErrConflictoEstado) {
		t.Fatalf("aceptar sesión descartada debía dar ErrConflictoEstado, dio %v", err)
	}
}
