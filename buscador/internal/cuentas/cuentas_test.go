package cuentas

import (
	"context"
	"encoding/json"
	"io"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func discardLogger() *slog.Logger {
	return slog.New(slog.NewJSONHandler(io.Discard, nil))
}

func tempDB(t *testing.T) string {
	t.Helper()
	return filepath.Join(t.TempDir(), "test-cuentas.db")
}

func TestCryptoTokens(t *testing.T) {
	token, hash, err := GenerarToken()
	if err != nil {
		t.Fatalf("error al generar token: %v", err)
	}

	// Longitud de 32 bytes en hex = 64 caracteres (256 bits >= 128 bits requeridos)
	if len(token) != 64 {
		t.Fatalf("longitud de token esperada 64, recibida %d", len(token))
	}
	if len(hash) != 64 {
		t.Fatalf("longitud de hash esperada 64, recibida %d", len(hash))
	}

	// HashToken reproducible
	calculado := HashToken(token)
	if calculado != hash {
		t.Fatalf("hash discrepante: %s != %s", calculado, hash)
	}

	// Comparación en tiempo constante
	if !CompararHashes(hash, calculado) {
		t.Fatal("hashes idénticos no coincidieron")
	}
	if CompararHashes(hash, HashToken("otro-token")) {
		t.Fatal("hashes distintos coincidieron erróneamente")
	}

	// ExtraerBearerToken
	casos := []struct {
		encabezado string
		esperado   string
	}{
		{"Bearer miclave123", "miclave123"},
		{"bearer miclave123", "miclave123"},
		{"BEARER   espacios  ", "espacios"},
		{"Basic dXNlcjpwYXNz", ""},
		{"Bearer", ""},
		{"", ""},
	}
	for _, c := range casos {
		if got := ExtraerBearerToken(c.encabezado); got != c.esperado {
			t.Errorf("encabezado '%s': esperado '%s', obtenido '%s'", c.encabezado, c.esperado, got)
		}
	}
}

func TestMigracionIdempotente(t *testing.T) {
	ruta := tempDB(t)

	// Abrir primera vez: crea esquema
	almacen1, err := Abrir(ruta, discardLogger())
	if err != nil {
		t.Fatalf("primera apertura falló: %v", err)
	}
	u, err := almacen1.CrearUsuario(context.Background(), "ana", RolAdmin, HashToken("token1"))
	if err != nil || u.Nombre != "ana" {
		t.Fatalf("crear usuario falló: %v", err)
	}
	if err := almacen1.Close(); err != nil {
		t.Fatalf("cierre falló: %v", err)
	}

	// Abrir segunda vez en el mismo archivo: migración no debe fallar ni borrar datos
	almacen2, err := Abrir(ruta, discardLogger())
	if err != nil {
		t.Fatalf("segunda apertura falló: %v", err)
	}
	defer almacen2.Close()

	recuperado, err := almacen2.ObtenerUsuarioPorNombre(context.Background(), "ana")
	if err != nil || recuperado.ID != u.ID || recuperado.Nombre != "ana" || recuperado.Rol != RolAdmin {
		t.Fatalf("usuario no preservado tras reapertura: %+v %v", recuperado, err)
	}

	count, err := almacen2.ContarUsuarios(context.Background())
	if err != nil || count != 1 {
		t.Fatalf("conteo inesperado: %d, err: %v", count, err)
	}
}

func TestGestionUsuarios(t *testing.T) {
	almacen, err := Abrir(tempDB(t), discardLogger())
	if err != nil {
		t.Fatal(err)
	}
	defer almacen.Close()
	ctx := context.Background()

	tokenPlano, hash, err := GenerarToken()
	if err != nil {
		t.Fatal(err)
	}

	// 1. Crear usuario probador
	u, err := almacen.CrearUsuario(ctx, "carlos", RolProbador, hash)
	if err != nil {
		t.Fatalf("crear carlos falló: %v", err)
	}
	if u.Nombre != "carlos" || u.Rol != RolProbador || !u.Activo {
		t.Fatalf("datos de usuario inválidos: %+v", u)
	}

	// 2. Intentar duplicado
	if _, err := almacen.CrearUsuario(ctx, "carlos", RolAdmin, HashToken("otro")); err != ErrUsuarioExiste {
		t.Fatalf("se esperaba ErrUsuarioExiste, se obtuvo: %v", err)
	}

	// 3. Rol inválido
	if _, err := almacen.CrearUsuario(ctx, "invalido", Rol("superuser"), HashToken("otro")); err != ErrRolInvalido {
		t.Fatalf("se esperaba ErrRolInvalido, se obtuvo: %v", err)
	}

	// 4. Nombre vacío
	if _, err := almacen.CrearUsuario(ctx, "  ", RolProbador, HashToken("otro")); err != ErrNombreInvalido {
		t.Fatalf("se esperaba ErrNombreInvalido, se obtuvo: %v", err)
	}

	// 5. Autenticación con token válido
	auth, err := almacen.ObtenerUsuarioPorToken(ctx, tokenPlano)
	if err != nil || auth.ID != u.ID {
		t.Fatalf("obtener usuario por token válido falló: %+v %v", auth, err)
	}

	// 6. Token incorrecto
	if _, err := almacen.ObtenerUsuarioPorToken(ctx, "token-falso-hex"); err != ErrTokenInvalido {
		t.Fatalf("se esperaba ErrTokenInvalido, se obtuvo: %v", err)
	}

	// 7. Listar
	lista, err := almacen.ListarUsuarios(ctx)
	if err != nil || len(lista) != 1 || lista[0].Nombre != "carlos" {
		t.Fatalf("listar falló: %+v %v", lista, err)
	}

	// 8. Revocar usuario
	if err := almacen.RevocarUsuario(ctx, "carlos"); err != nil {
		t.Fatalf("revocar falló: %v", err)
	}
	revocado, err := almacen.ObtenerUsuarioPorToken(ctx, tokenPlano)
	if err != ErrUsuarioRevocado {
		t.Fatalf("se esperaba ErrUsuarioRevocado, se obtuvo: %v", err)
	}
	if revocado == nil || revocado.Activo {
		t.Fatalf("usuario revocado no devuelto correctamente: %+v", revocado)
	}

	// Revocar usuario inexistente
	if err := almacen.RevocarUsuario(ctx, "fantasma"); err != ErrUsuarioNoExiste {
		t.Fatalf("se esperaba ErrUsuarioNoExiste, se obtuvo: %v", err)
	}

	// 9. Rotar token
	nuevoToken, nuevoHash, _ := GenerarToken()
	if err := almacen.RotarToken(ctx, "carlos", nuevoHash); err != nil {
		t.Fatalf("rotar token falló: %v", err)
	}

	// Token anterior ya no debe funcionar
	if _, err := almacen.ObtenerUsuarioPorToken(ctx, tokenPlano); err != ErrTokenInvalido {
		t.Fatalf("token antiguo aún funciona tras rotación: %v", err)
	}

	// Nuevo token debe estar activo
	activo, err := almacen.ObtenerUsuarioPorToken(ctx, nuevoToken)
	if err != nil || !activo.Activo {
		t.Fatalf("nuevo token tras rotación falló: %+v %v", activo, err)
	}

	// Rotar inexistente
	if err := almacen.RotarToken(ctx, "fantasma", nuevoHash); err != ErrUsuarioNoExiste {
		t.Fatalf("se esperaba ErrUsuarioNoExiste, se obtuvo: %v", err)
	}
}

func TestMiddlewareAutenticacion(t *testing.T) {
	almacen, err := Abrir(tempDB(t), discardLogger())
	if err != nil {
		t.Fatal(err)
	}
	defer almacen.Close()
	ctx := context.Background()

	tokenValido, hashValido, _ := GenerarToken()
	tokenRevocado, hashRevocado, _ := GenerarToken()

	u1, _ := almacen.CrearUsuario(ctx, "pedro", RolProbador, hashValido)
	u2, _ := almacen.CrearUsuario(ctx, "luis", RolProbador, hashRevocado)
	_ = almacen.RevocarUsuario(ctx, "luis")

	dummyHandler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/health":
			w.WriteHeader(200)
			io.WriteString(w, `{"estado":"ok","version":"dev"}`)
		case "/search":
			u := UsuarioDesdeContexto(r.Context())
			if r.Header.Get("Authorization") != "" && u == nil {
				t.Error("usuario no presente en contexto de /search con token")
			}
			w.WriteHeader(200)
			io.WriteString(w, `{"resultados":[]}`)
		default:
			w.WriteHeader(404)
		}
	})

	mw := Middleware(almacen, ConfigMiddleware{
		ModoCompatibilidad: false,
		Logger:             discardLogger(),
	})(dummyHandler)

	// 1. /health abierto sin encabezado Authorization
	reqHealth := httptest.NewRequest("GET", "/health", nil)
	recHealth := httptest.NewRecorder()
	mw.ServeHTTP(recHealth, reqHealth)
	if recHealth.Code != 200 {
		t.Fatalf("/health esperaba 200, obtuvo %d", recHealth.Code)
	}

	// 2. /search sin token -> 401
	reqSinToken := httptest.NewRequest("POST", "/search", strings.NewReader(`{"texto":"prueba"}`))
	reqSinToken.Header.Set("Content-Type", "application/json")
	recSinToken := httptest.NewRecorder()
	mw.ServeHTTP(recSinToken, reqSinToken)
	if recSinToken.Code != 401 {
		t.Fatalf("esperado 401 sin token, obtenido %d", recSinToken.Code)
	}
	var errBody map[string]string
	json.NewDecoder(recSinToken.Body).Decode(&errBody)
	if errBody["error"] == "" {
		t.Fatalf("se esperaba mensaje de error JSON en 401: %+v", errBody)
	}

	// 3. /search con token inválido -> 401
	reqTokenInvalido := httptest.NewRequest("POST", "/search", strings.NewReader(`{"texto":"prueba"}`))
	reqTokenInvalido.Header.Set("Content-Type", "application/json")
	reqTokenInvalido.Header.Set("Authorization", "Bearer token-completamente-falso")
	recTokenInvalido := httptest.NewRecorder()
	mw.ServeHTTP(recTokenInvalido, reqTokenInvalido)
	if recTokenInvalido.Code != 401 {
		t.Fatalf("esperado 401 con token inválido, obtenido %d", recTokenInvalido.Code)
	}

	// 4. /search con token revocado -> 403
	reqRevocado := httptest.NewRequest("POST", "/search", strings.NewReader(`{"texto":"prueba"}`))
	reqRevocado.Header.Set("Content-Type", "application/json")
	reqRevocado.Header.Set("Authorization", "Bearer "+tokenRevocado)
	reqRevocado.Header.Set("X-Weir-Prueba", "prueba-revocado")
	recRevocado := httptest.NewRecorder()
	mw.ServeHTTP(recRevocado, reqRevocado)
	if recRevocado.Code != 403 {
		t.Fatalf("esperado 403 con usuario revocado, obtenido %d", recRevocado.Code)
	}

	// 5. /search con token válido -> 200
	reqValido := httptest.NewRequest("POST", "/search", strings.NewReader(`{"texto":"buscador semantico", "k": 5}`))
	reqValido.Header.Set("Content-Type", "application/json")
	reqValido.Header.Set("Authorization", "Bearer "+tokenValido)
	reqValido.Header.Set("X-Weir-Prueba", "suite-integracion-alpha")
	recValido := httptest.NewRecorder()
	mw.ServeHTTP(recValido, reqValido)
	if recValido.Code != 200 {
		t.Fatalf("esperado 200 con token válido, obtenido %d", recValido.Code)
	}

	// 6. Modo compatibilidad: sin token se permite cuando ModoCompatibilidad=true
	mwCompat := Middleware(almacen, ConfigMiddleware{
		ModoCompatibilidad: true,
		Logger:             discardLogger(),
	})(dummyHandler)

	reqCompat := httptest.NewRequest("POST", "/search", strings.NewReader(`{"texto":"libre"}`))
	recCompat := httptest.NewRecorder()
	mwCompat.ServeHTTP(recCompat, reqCompat)
	if recCompat.Code != 200 {
		t.Fatalf("modo compatibilidad debía permitir petición sin token, obtenido: %d", recCompat.Code)
	}

	// Esperar que el trabajador asíncrono guarde los registros
	almacen.Flush()

	// Comprobar registros guardados
	regs, err := almacen.ListarRegistros(ctx, FiltroRegistros{})
	if err != nil {
		t.Fatalf("listar registros: %v", err)
	}
	if len(regs) < 2 {
		t.Fatalf("se esperaban al menos 2 registros (éxito y revocado), obtenidos %d", len(regs))
	}

	// Verificar registro del token válido
	var regExito *Registro
	for i := range regs {
		if regs[i].Prueba == "suite-integracion-alpha" {
			regExito = &regs[i]
			break
		}
	}
	if regExito == nil {
		t.Fatal("no se encontró registro con prueba 'suite-integracion-alpha'")
	}
	if regExito.Usuario != "pedro" || regExito.UsuarioID == nil || *regExito.UsuarioID != u1.ID {
		t.Fatalf("usuario incorrecto en registro: %+v", regExito)
	}
	if regExito.Endpoint != "/search" || regExito.Metodo != "POST" || regExito.Estado != 200 {
		t.Fatalf("metadatos de registro incorrectos: %+v", regExito)
	}
	if regExito.LatenciaMS <= 0 {
		t.Fatalf("latencia_ms debe ser positiva, obtenida %f", regExito.LatenciaMS)
	}
	if regExito.Resumen != "buscador semantico" {
		t.Fatalf("resumen esperado 'buscador semantico', obtenido '%s'", regExito.Resumen)
	}

	// Verificar registro del usuario revocado
	var regRevocado *Registro
	for i := range regs {
		if regs[i].Prueba == "prueba-revocado" {
			regRevocado = &regs[i]
			break
		}
	}
	if regRevocado == nil {
		t.Fatal("no se encontró registro con prueba 'prueba-revocado'")
	}
	if regRevocado.Usuario != "luis" || regRevocado.Estado != 403 || regRevocado.UsuarioID == nil || *regRevocado.UsuarioID != u2.ID {
		t.Fatalf("registro revocado incorrecto: %+v", regRevocado)
	}

	// Comprobar actualización de ultimo_uso
	recuperado, err := almacen.ObtenerUsuarioPorNombre(ctx, "pedro")
	if err != nil || recuperado.UltimoUso == nil {
		t.Fatalf("ultimo_uso no actualizado para pedro: %+v %v", recuperado, err)
	}
}

func TestResumenYFiltros(t *testing.T) {
	almacen, err := Abrir(tempDB(t), discardLogger())
	if err != nil {
		t.Fatal(err)
	}
	defer almacen.Close()
	ctx := context.Background()

	t1, h1, _ := GenerarToken()
	t2, h2, _ := GenerarToken()

	u1, _ := almacen.CrearUsuario(ctx, "maria", RolProbador, h1)
	u2, _ := almacen.CrearUsuario(ctx, "juan", RolProbador, h2)
	_ = t1
	_ = t2

	ahora := time.Now().UTC()
	// Insertar registros para maria (3 pruebas, 1 fallo)
	almacen.guardarRegistroDirecto(Registro{
		UsuarioID:  &u1.ID,
		Momento:    ahora.Add(-10 * time.Minute),
		Endpoint:   "/search",
		Metodo:     "POST",
		Estado:     200,
		LatenciaMS: 15.5,
		Bytes:      120,
		Resumen:    "consulta 1",
		Prueba:     "suite-1",
	})
	almacen.guardarRegistroDirecto(Registro{
		UsuarioID:  &u1.ID,
		Momento:    ahora.Add(-5 * time.Minute),
		Endpoint:   "/search",
		Metodo:     "POST",
		Estado:     500,
		LatenciaMS: 24.5,
		Bytes:      50,
		Resumen:    "consulta fallida",
		Prueba:     "suite-1",
	})
	almacen.guardarRegistroDirecto(Registro{
		UsuarioID:  &u1.ID,
		Momento:    ahora.Add(-1 * time.Minute),
		Endpoint:   "/feedback",
		Metodo:     "POST",
		Estado:     200,
		LatenciaMS: 8.0,
		Bytes:      10,
		Resumen:    "feedback",
		Prueba:     "suite-2",
	})

	// Insertar registros para juan (1 prueba, 0 fallos)
	almacen.guardarRegistroDirecto(Registro{
		UsuarioID:  &u2.ID,
		Momento:    ahora.Add(-2 * time.Minute),
		Endpoint:   "/search",
		Metodo:     "POST",
		Estado:     200,
		LatenciaMS: 12.0,
		Bytes:      90,
		Resumen:    "juan busqueda",
		Prueba:     "suite-juan",
	})

	// 1. Resumen global
	resumen, err := almacen.Resumen(ctx, FiltroRegistros{})
	if err != nil {
		t.Fatalf("error al calcular resumen: %v", err)
	}
	if len(resumen) != 2 {
		t.Fatalf("se esperaban 2 usuarios en resumen, obtenidos %d", len(resumen))
	}

	// Maria debe ir primero por total de pruebas (3 vs 1)
	if resumen[0].Usuario != "maria" || resumen[0].TotalPruebas != 3 || resumen[0].Fallos != 1 {
		t.Fatalf("resumen maria incorrecto: %+v", resumen[0])
	}
	mediaEsperada := (15.5 + 24.5 + 8.0) / 3.0
	if diff := resumen[0].LatenciaMediaMS - mediaEsperada; diff > 0.01 || diff < -0.01 {
		t.Fatalf("latencia media maria incorrecta: %f != %f", resumen[0].LatenciaMediaMS, mediaEsperada)
	}

	if resumen[1].Usuario != "juan" || resumen[1].TotalPruebas != 1 || resumen[1].Fallos != 0 {
		t.Fatalf("resumen juan incorrecto: %+v", resumen[1])
	}

	// 2. Filtro por usuario
	regsMaria, err := almacen.ListarRegistros(ctx, FiltroRegistros{Usuario: "maria"})
	if err != nil || len(regsMaria) != 3 {
		t.Fatalf("filtro por usuario maria falló: %d registros, err %v", len(regsMaria), err)
	}

	// 3. Filtro por fecha desde
	desde := ahora.Add(-3 * time.Minute)
	regsRecientes, err := almacen.ListarRegistros(ctx, FiltroRegistros{Desde: &desde})
	if err != nil || len(regsRecientes) != 2 {
		t.Fatalf("filtro desde falló: esperados 2 registros recientes, obtenidos %d", len(regsRecientes))
	}
}
