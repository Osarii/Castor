package castorapi

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"orchestor/buscador/internal/cuentas"
	"orchestor/buscador/internal/dispositivos"
	"orchestor/buscador/internal/proyectos"
	"orchestor/buscador/internal/sesiones"
)

type entornoPrueba struct {
	handler      http.Handler
	token1       string
	token2       string
	dispositivos *dispositivos.Almacen
}

func prepararEntorno(t *testing.T) *entornoPrueba {
	t.Helper()
	ruta := filepath.Join(t.TempDir(), "test-castorapi.db")
	cAlmacen, err := cuentas.Abrir(ruta, nil)
	if err != nil {
		t.Fatalf("abrir cuentas: %v", err)
	}
	t.Cleanup(func() { _ = cAlmacen.Close() })

	ctx := context.Background()
	tok1, hash1, _ := cuentas.GenerarToken()
	tok2, hash2, _ := cuentas.GenerarToken()
	if _, err := cAlmacen.CrearUsuario(ctx, "cuenta1", cuentas.RolProbador, hash1); err != nil {
		t.Fatal(err)
	}
	if _, err := cAlmacen.CrearUsuario(ctx, "cuenta2", cuentas.RolProbador, hash2); err != nil {
		t.Fatal(err)
	}

	pAlmacen, err := proyectos.NuevoAlmacen(cAlmacen.DB())
	if err != nil {
		t.Fatal(err)
	}
	sAlmacen, err := sesiones.NuevoAlmacen(cAlmacen.DB(), pAlmacen)
	if err != nil {
		t.Fatal(err)
	}
	dAlmacen, err := dispositivos.NuevoAlmacen(cAlmacen.DB(), 120*time.Second)
	if err != nil {
		t.Fatal(err)
	}

	h, err := Nuevo(Opciones{
		Cuentas:      cAlmacen,
		Sesiones:     sAlmacen,
		Proyectos:    pAlmacen,
		Dispositivos: dAlmacen,
	})
	if err != nil {
		t.Fatal(err)
	}

	mw := cuentas.Middleware(cAlmacen, cuentas.ConfigMiddleware{ModoCompatibilidad: false})(h)
	return &entornoPrueba{
		handler:      mw,
		token1:       tok1,
		token2:       tok2,
		dispositivos: dAlmacen,
	}
}

func peticion(h http.Handler, metodo, ruta, token, cuerpo string) *httptest.ResponseRecorder {
	req := httptest.NewRequest(metodo, ruta, strings.NewReader(cuerpo))
	if cuerpo != "" {
		req.Header.Set("Content-Type", "application/json")
	}
	if token != "" {
		req.Header.Set("Authorization", "Bearer "+token)
	}
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, req)
	return rec
}

func cargarEjemploJSON(t *testing.T) string {
	t.Helper()
	raw, err := os.ReadFile("../../api/contratos/sesion-entrevista.v1.ejemplo.json")
	if err != nil {
		t.Fatalf("leer ejemplo: %v", err)
	}
	return string(raw)
}

func TestSesionesProyectosRutasCompletas(t *testing.T) {
	env := prepararEntorno(t)
	ejemplo := cargarEjemploJSON(t)
	const idEjemplo = "550e8400-e29b-41d4-a716-446655440000"

	// 1. Sin token (401) en todas las rutas de sesiones y proyectos
	rutasAuth := []struct{ metodo, ruta, cuerpo string }{
		{"POST", "/sesiones", ejemplo},
		{"GET", "/sesiones", ""},
		{"GET", "/sesiones?estado=pendiente", ""},
		{"GET", "/sesiones/" + idEjemplo, ""},
		{"POST", "/sesiones/" + idEjemplo + "/aceptar", ""},
		{"POST", "/sesiones/" + idEjemplo + "/descartar", ""},
		{"GET", "/proyectos", ""},
		{"GET", "/proyectos/proy-" + idEjemplo, ""},
	}
	for _, tc := range rutasAuth {
		w := peticion(env.handler, tc.metodo, tc.ruta, "", tc.cuerpo)
		if w.Code != http.StatusUnauthorized {
			t.Fatalf("%s %s sin token: esperado 401, obtenido %d (%s)", tc.metodo, tc.ruta, w.Code, w.Body.String())
		}
	}

	// 2. Entrada no válida en POST /sesiones (400)
	for _, invalido := range []string{`{`, `{"formato":"castor.sesion/v1"}`, `{"fde":"x"}`} {
		w := peticion(env.handler, "POST", "/sesiones", env.token1, invalido)
		if w.Code != http.StatusBadRequest {
			t.Fatalf("POST /sesiones inválido debía dar 400, obtuvo %d: %s", w.Code, w.Body.String())
		}
		var errResp map[string]string
		if err := json.Unmarshal(w.Body.Bytes(), &errResp); err != nil || errResp["error"] == "" {
			t.Fatalf("respuesta 400 sin campo error válido: %s", w.Body.String())
		}
	}

	// 3. POST /sesiones exitoso (201) e idempotente (200)
	wCreate := peticion(env.handler, "POST", "/sesiones", env.token1, ejemplo)
	if wCreate.Code != http.StatusCreated {
		t.Fatalf("POST /sesiones primera vez: esperado 201, obtenido %d (%s)", wCreate.Code, wCreate.Body.String())
	}
	var resCreada sesiones.SesionResumen
	if err := json.Unmarshal(wCreate.Body.Bytes(), &resCreada); err != nil {
		t.Fatal(err)
	}
	if resCreada.ID != idEjemplo || resCreada.Hallazgos != 7 || resCreada.Contradicciones != 1 || resCreada.Estado != sesiones.EstadoPendiente {
		t.Fatalf("SesionResumen en 201 incorrecta: %+v", resCreada)
	}

	wIdem := peticion(env.handler, "POST", "/sesiones", env.token1, ejemplo)
	if wIdem.Code != http.StatusOK {
		t.Fatalf("POST /sesiones reenvío idempotente: esperado 200, obtenido %d (%s)", wIdem.Code, wIdem.Body.String())
	}

	// 4. GET /sesiones?estado=pendiente (bandeja de entrada)
	wBandeja := peticion(env.handler, "GET", "/sesiones?estado=pendiente", env.token1, "")
	if wBandeja.Code != http.StatusOK {
		t.Fatalf("GET /sesiones?estado=pendiente: esperado 200, obtenido %d", wBandeja.Code)
	}
	var listado sesiones.ListadoSesiones
	if err := json.Unmarshal(wBandeja.Body.Bytes(), &listado); err != nil || len(listado.Sesiones) != 1 {
		t.Fatalf("listado de sesiones inesperado: %+v %v", listado, err)
	}

	// Filtro de estado inválido -> 400
	if wBad := peticion(env.handler, "GET", "/sesiones?estado=invalido", env.token1, ""); wBad.Code != http.StatusBadRequest {
		t.Fatalf("GET /sesiones?estado=invalido debía dar 400, obtuvo %d", wBad.Code)
	}

	// 5. Aislamiento entre cuentas: token2 no ve la sesión de token1 (404 / lista vacía)
	wBandeja2 := peticion(env.handler, "GET", "/sesiones?estado=pendiente", env.token2, "")
	var listado2 sesiones.ListadoSesiones
	_ = json.Unmarshal(wBandeja2.Body.Bytes(), &listado2)
	if len(listado2.Sesiones) != 0 {
		t.Fatalf("fuga entre cuentas en GET /sesiones: %+v", listado2)
	}
	for _, accion := range []struct{ m, r string }{
		{"GET", "/sesiones/" + idEjemplo},
		{"POST", "/sesiones/" + idEjemplo + "/aceptar"},
		{"POST", "/sesiones/" + idEjemplo + "/descartar"},
	} {
		w := peticion(env.handler, accion.m, accion.r, env.token2, "")
		if w.Code != http.StatusNotFound {
			t.Fatalf("%s %s con token de otra cuenta debía dar 404, obtuvo %d", accion.m, accion.r, w.Code)
		}
	}

	// 6. GET /sesiones/{id} antes de aceptar
	wDetalle := peticion(env.handler, "GET", "/sesiones/"+idEjemplo, env.token1, "")
	if wDetalle.Code != http.StatusOK {
		t.Fatalf("GET /sesiones/{id}: esperado 200, obtenido %d", wDetalle.Code)
	}
	var detalle sesiones.DetalleSesion
	if err := json.Unmarshal(wDetalle.Body.Bytes(), &detalle); err != nil {
		t.Fatal(err)
	}
	if detalle.Estado != sesiones.EstadoPendiente || detalle.ProyectoID != nil || detalle.Recibida == "" || len(detalle.Sesion) == 0 {
		t.Fatalf("detalle de sesión incorrecto: %+v", detalle)
	}

	// 7. POST /sesiones/{id}/aceptar -> crea el proyecto y actualiza estado
	wAceptar := peticion(env.handler, "POST", "/sesiones/"+idEjemplo+"/aceptar", env.token1, "")
	if wAceptar.Code != http.StatusOK {
		t.Fatalf("POST /sesiones/{id}/aceptar: esperado 200, obtenido %d (%s)", wAceptar.Code, wAceptar.Body.String())
	}
	var resAceptada sesiones.SesionResumen
	_ = json.Unmarshal(wAceptar.Body.Bytes(), &resAceptada)
	if resAceptada.Estado != sesiones.EstadoAceptada {
		t.Fatalf("estado tras aceptar debía ser aceptada: %+v", resAceptada)
	}

	// Idempotencia de POST /sesiones/{id}/aceptar
	if wAceptar2 := peticion(env.handler, "POST", "/sesiones/"+idEjemplo+"/aceptar", env.token1, ""); wAceptar2.Code != http.StatusOK {
		t.Fatalf("segundo aceptar idempotente debía dar 200, dio %d", wAceptar2.Code)
	}

	// GET /sesiones/{id} ahora muestra proyecto_id
	wDetalle2 := peticion(env.handler, "GET", "/sesiones/"+idEjemplo, env.token1, "")
	_ = json.Unmarshal(wDetalle2.Body.Bytes(), &detalle)
	if detalle.ProyectoID == nil || *detalle.ProyectoID == "" {
		t.Fatalf("proyecto_id debía estar poblado tras aceptar: %+v", detalle)
	}
	proyID := *detalle.ProyectoID

	// 8. GET /proyectos y GET /proyectos/{id}
	wProys := peticion(env.handler, "GET", "/proyectos", env.token1, "")
	if wProys.Code != http.StatusOK {
		t.Fatalf("GET /proyectos: esperado 200, obtenido %d", wProys.Code)
	}
	var listaProys proyectos.ListadoProyectos
	if err := json.Unmarshal(wProys.Body.Bytes(), &listaProys); err != nil || len(listaProys.Proyectos) != 1 {
		t.Fatalf("GET /proyectos inesperado: %+v %v", listaProys, err)
	}

	wProy := peticion(env.handler, "GET", "/proyectos/"+proyID, env.token1, "")
	if wProy.Code != http.StatusOK {
		t.Fatalf("GET /proyectos/{id}: esperado 200, obtenido %d", wProy.Code)
	}
	var proy proyectos.Proyecto
	if err := json.Unmarshal(wProy.Body.Bytes(), &proy); err != nil {
		t.Fatal(err)
	}
	if proy.ID != proyID || proy.SesionID != idEjemplo || proy.Nombre != "Panadería La Espiga" || proy.DispositivoID != "pc" || proy.Creado == "" {
		t.Fatalf("campos de proyecto incorrectos: %+v", proy)
	}

	// Otra cuenta no puede ver el proyecto (404 en detalle y vacío en listado)
	if wOtra := peticion(env.handler, "GET", "/proyectos/"+proyID, env.token2, ""); wOtra.Code != http.StatusNotFound {
		t.Fatalf("GET /proyectos/{id} desde otra cuenta debía dar 404, obtuvo %d", wOtra.Code)
	}
	wProysOtra := peticion(env.handler, "GET", "/proyectos", env.token2, "")
	var listaProysOtra proyectos.ListadoProyectos
	_ = json.Unmarshal(wProysOtra.Body.Bytes(), &listaProysOtra)
	if len(listaProysOtra.Proyectos) != 0 {
		t.Fatalf("fuga de proyectos entre cuentas: %+v", listaProysOtra)
	}

	// 9. POST /sesiones/{id}/descartar en cuenta 2
	_ = peticion(env.handler, "POST", "/sesiones", env.token2, ejemplo)
	wDesc := peticion(env.handler, "POST", "/sesiones/"+idEjemplo+"/descartar", env.token2, "")
	if wDesc.Code != http.StatusOK {
		t.Fatalf("POST /sesiones/{id}/descartar: esperado 200, obtenido %d (%s)", wDesc.Code, wDesc.Body.String())
	}
	var resDesc sesiones.SesionResumen
	_ = json.Unmarshal(wDesc.Body.Bytes(), &resDesc)
	if resDesc.Estado != sesiones.EstadoDescartada {
		t.Fatalf("esperaba estado descartada, obtuvo %+v", resDesc)
	}
	// Intentar aceptar una sesión descartada -> 409
	if wConf := peticion(env.handler, "POST", "/sesiones/"+idEjemplo+"/aceptar", env.token2, ""); wConf.Code != http.StatusConflict {
		t.Fatalf("aceptar sesión descartada debía dar 409, obtuvo %d", wConf.Code)
	}
}

func TestDispositivosRutasCompletas(t *testing.T) {
	env := prepararEntorno(t)
	ahora := time.Date(2026, 11, 17, 9, 0, 0, 0, time.UTC)
	env.dispositivos.Ahora = func() time.Time { return ahora }

	// 1. Sin token (401)
	if w := peticion(env.handler, "POST", "/dispositivos/latido", "", `{"id":"pc","nombre":"PC","sistema":"windows"}`); w.Code != http.StatusUnauthorized {
		t.Fatalf("POST /dispositivos/latido sin token: esperado 401, obtenido %d", w.Code)
	}
	if w := peticion(env.handler, "GET", "/dispositivos", "", ""); w.Code != http.StatusUnauthorized {
		t.Fatalf("GET /dispositivos sin token: esperado 401, obtenido %d", w.Code)
	}

	// 2. Entrada no válida (400)
	for _, bad := range []string{`{`, `{"id":"","nombre":"PC","sistema":"windows"}`, `{"id":"pc","nombre":"PC","sistema":"linux"}`} {
		if w := peticion(env.handler, "POST", "/dispositivos/latido", env.token1, bad); w.Code != http.StatusBadRequest {
			t.Fatalf("POST /dispositivos/latido inválido (%s) debía dar 400, obtuvo %d", bad, w.Code)
		}
	}

	// 3. Registro e idempotencia/actualización de latido (200)
	w1 := peticion(env.handler, "POST", "/dispositivos/latido", env.token1, `{"id":"pc","nombre":"PC Windows","sistema":"windows"}`)
	if w1.Code != http.StatusOK {
		t.Fatalf("POST /dispositivos/latido: esperado 200, obtenido %d (%s)", w1.Code, w1.Body.String())
	}
	var disp dispositivos.Dispositivo
	if err := json.Unmarshal(w1.Body.Bytes(), &disp); err != nil || !disp.EnLinea || disp.ID != "pc" {
		t.Fatalf("respuesta de latido inesperada: %+v %v", disp, err)
	}

	// Reenvío a los 60 s actualiza el latido
	ahora = ahora.Add(60 * time.Second)
	w2 := peticion(env.handler, "POST", "/dispositivos/latido", env.token1, `{"id":"pc","nombre":"PC Windows","sistema":"windows"}`)
	if w2.Code != http.StatusOK {
		t.Fatalf("segundo latido debía dar 200, obtuvo %d", w2.Code)
	}

	// 4. GET /dispositivos dentro de los 120 s -> en_linea: true
	ahora = ahora.Add(119 * time.Second)
	wList := peticion(env.handler, "GET", "/dispositivos", env.token1, "")
	if wList.Code != http.StatusOK {
		t.Fatalf("GET /dispositivos: esperado 200, obtenido %d", wList.Code)
	}
	var listado dispositivos.ListadoDispositivos
	if err := json.Unmarshal(wList.Body.Bytes(), &listado); err != nil || len(listado.Dispositivos) != 1 || !listado.Dispositivos[0].EnLinea {
		t.Fatalf("esperaba dispositivo en_linea=true a los 119s: %+v %v", listado, err)
	}

	// A los 121 s del último latido -> en_linea: false
	ahora = ahora.Add(2 * time.Second)
	wListOff := peticion(env.handler, "GET", "/dispositivos", env.token1, "")
	_ = json.Unmarshal(wListOff.Body.Bytes(), &listado)
	if len(listado.Dispositivos) != 1 || listado.Dispositivos[0].EnLinea {
		t.Fatalf("esperaba dispositivo en_linea=false tras 121s: %+v", listado)
	}

	// 5. Aislamiento entre cuentas: cuenta 2 no ve dispositivos de cuenta 1
	wListOtra := peticion(env.handler, "GET", "/dispositivos", env.token2, "")
	var listadoOtra dispositivos.ListadoDispositivos
	_ = json.Unmarshal(wListOtra.Body.Bytes(), &listadoOtra)
	if len(listadoOtra.Dispositivos) != 0 {
		t.Fatalf("fuga de dispositivos entre cuentas: %+v", listadoOtra)
	}
}
