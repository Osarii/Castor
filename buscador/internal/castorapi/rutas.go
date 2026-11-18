package castorapi

import (
	"encoding/json"
	"errors"
	"io"
	"mime"
	"net"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"orchestor/buscador/internal/api"
	"orchestor/buscador/internal/cuentas"
	"orchestor/buscador/internal/dispositivos"
	"orchestor/buscador/internal/proyectos"
	"orchestor/buscador/internal/sesiones"
)

const (
	maxBodySesion = 2 * 1024 * 1024
	maxBodyLatido = 16 * 1024
)

// Opciones configura el enrutador de las rutas de Castor (sesiones, proyectos y dispositivos).
type Opciones struct {
	Cuentas      *cuentas.Almacen
	Sesiones     *sesiones.Almacen
	Proyectos    *proyectos.Almacen
	Dispositivos *dispositivos.Almacen
	Fallback     http.Handler
	UmbralLatido time.Duration
}

type enrutador struct {
	cuentas      *cuentas.Almacen
	sesiones     *sesiones.Almacen
	proyectos    *proyectos.Almacen
	dispositivos *dispositivos.Almacen
	fallback     http.Handler
}

// Nuevo construye el http.Handler para las rutas de sesiones, proyectos y dispositivos.
// Si una solicitud no corresponde a estas rutas y Fallback no es nil, se delega a Fallback.
func Nuevo(opt Opciones) (http.Handler, error) {
	e := &enrutador{
		cuentas:      opt.Cuentas,
		sesiones:     opt.Sesiones,
		proyectos:    opt.Proyectos,
		dispositivos: opt.Dispositivos,
		fallback:     opt.Fallback,
	}
	if opt.Cuentas != nil && opt.Cuentas.DB() != nil {
		db := opt.Cuentas.DB()
		var err error
		if e.proyectos == nil {
			e.proyectos, err = proyectos.NuevoAlmacen(db)
			if err != nil {
				return nil, err
			}
		}
		if e.sesiones == nil {
			e.sesiones, err = sesiones.NuevoAlmacen(db, e.proyectos)
			if err != nil {
				return nil, err
			}
		}
		if e.dispositivos == nil {
			e.dispositivos, err = dispositivos.NuevoAlmacen(db, opt.UmbralLatido)
			if err != nil {
				return nil, err
			}
		}
	}
	return e, nil
}

// EsRutaCastor informa si la ruta HTTP pertenece al conjunto de endpoints de sesiones, proyectos o dispositivos.
func EsRutaCastor(ruta string) bool {
	return ruta == "/sesiones" || strings.HasPrefix(ruta, "/sesiones/") ||
		ruta == "/proyectos" || strings.HasPrefix(ruta, "/proyectos/") ||
		ruta == "/dispositivos" || strings.HasPrefix(ruta, "/dispositivos/")
}

func responderJSON(w http.ResponseWriter, status int, valor any) {
	datos, err := json.Marshal(valor)
	if err != nil {
		status = http.StatusInternalServerError
		datos = []byte(`{"error":"No se pudo preparar la respuesta"}`)
	}
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(status)
	_, _ = w.Write(append(datos, '\n'))
}

func responderError(w http.ResponseWriter, status int, msg string) {
	responderJSON(w, status, map[string]string{"error": msg})
}

func origenPermitido(origin string) bool {
	u, err := url.Parse(origin)
	if err != nil || u.Scheme != "http" || u.User != nil || u.Path != "" || u.RawPath != "" || u.RawQuery != "" || u.ForceQuery || u.Fragment != "" || strings.Contains(origin, "#") {
		return false
	}
	host := u.Hostname()
	if host != "localhost" && host != "127.0.0.1" && host != "::1" {
		return false
	}
	if u.Host == host || u.Host == "[::1]" {
		return true
	}
	_, port, err := net.SplitHostPort(u.Host)
	if err != nil || port == "" {
		return false
	}
	n, err := strconv.Atoi(port)
	return err == nil && n >= 0 && n <= 65535
}

func metodosParaRuta(ruta string) string {
	switch {
	case ruta == "/sesiones":
		return "GET, POST, OPTIONS"
	case strings.HasPrefix(ruta, "/sesiones/"):
		resto := strings.TrimPrefix(ruta, "/sesiones/")
		if resto == "" {
			return ""
		}
		partes := strings.Split(resto, "/")
		if len(partes) == 1 && partes[0] != "" {
			return "GET, OPTIONS"
		}
		if len(partes) == 2 && partes[0] != "" && (partes[1] == "aceptar" || partes[1] == "descartar") {
			return "POST, OPTIONS"
		}
		return ""
	case ruta == "/proyectos":
		return "GET, OPTIONS"
	case strings.HasPrefix(ruta, "/proyectos/"):
		id := strings.TrimPrefix(ruta, "/proyectos/")
		if id != "" && !strings.Contains(id, "/") {
			return "GET, OPTIONS"
		}
		return ""
	case ruta == "/dispositivos":
		return "GET, OPTIONS"
	case ruta == "/dispositivos/latido":
		return "POST, OPTIONS"
	default:
		return ""
	}
}

func metodoAdmitido(metodos, metodo string) bool {
	for _, m := range strings.Split(metodos, ", ") {
		if m == metodo {
			return true
		}
	}
	return false
}

func (e *enrutador) autenticar(w http.ResponseWriter, r *http.Request) (*cuentas.Usuario, bool) {
	if u := cuentas.UsuarioDesdeContexto(r.Context()); u != nil {
		return u, true
	}
	token := cuentas.ExtraerBearerToken(r.Header.Get("Authorization"))
	if token == "" {
		responderError(w, http.StatusUnauthorized, "Se requiere token de autenticación")
		return nil, false
	}
	if e.cuentas == nil {
		responderError(w, http.StatusUnauthorized, "Servicio de autenticación no disponible")
		return nil, false
	}
	u, err := e.cuentas.ObtenerUsuarioPorToken(r.Context(), token)
	if err != nil {
		if errors.Is(err, cuentas.ErrUsuarioRevocado) {
			responderError(w, http.StatusForbidden, "Usuario inactivo o revocado")
			return nil, false
		}
		responderError(w, http.StatusUnauthorized, "Token inválido")
		return nil, false
	}
	return u, true
}

func (e *enrutador) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	if !EsRutaCastor(r.URL.Path) {
		if e.fallback != nil {
			e.fallback.ServeHTTP(w, r)
			return
		}
		w.Header().Set("X-Content-Type-Options", "nosniff")
		w.Header().Set("Content-Security-Policy", api.CSP)
		w.Header().Set("Referrer-Policy", "no-referrer")
		responderError(w, http.StatusNotFound, "Ruta no encontrada")
		return
	}

	w.Header().Set("X-Content-Type-Options", "nosniff")
	w.Header().Set("Content-Security-Policy", api.CSP)
	w.Header().Set("Referrer-Policy", "no-referrer")
	w.Header().Add("Vary", "Origin")

	origin := r.Header.Get("Origin")
	permitido := origenPermitido(origin)
	if permitido {
		w.Header().Set("Access-Control-Allow-Origin", origin)
	}

	metodos := metodosParaRuta(r.URL.Path)
	if metodos == "" {
		responderError(w, http.StatusNotFound, "Ruta no encontrada")
		return
	}

	if r.Method == http.MethodOptions {
		w.Header().Set("Allow", metodos)
		if permitido {
			w.Header().Set("Access-Control-Allow-Methods", metodos)
			w.Header().Set("Access-Control-Allow-Headers", "Content-Type, Authorization")
		}
		w.WriteHeader(http.StatusNoContent)
		return
	}

	if !metodoAdmitido(metodos, r.Method) {
		w.Header().Set("Allow", metodos)
		responderError(w, http.StatusMethodNotAllowed, "Método no permitido")
		return
	}

	usuario, ok := e.autenticar(w, r)
	if !ok {
		return
	}

	switch {
	case r.URL.Path == "/sesiones":
		if r.Method == http.MethodPost {
			e.crearSesion(w, r, usuario.ID)
		} else {
			e.listarSesiones(w, r, usuario.ID)
		}
	case strings.HasPrefix(r.URL.Path, "/sesiones/"):
		e.subrutaSesiones(w, r, usuario.ID)
	case r.URL.Path == "/proyectos":
		e.listarProyectos(w, r, usuario.ID)
	case strings.HasPrefix(r.URL.Path, "/proyectos/"):
		id := strings.TrimPrefix(r.URL.Path, "/proyectos/")
		e.obtenerProyecto(w, r, usuario.ID, id)
	case r.URL.Path == "/dispositivos":
		e.listarDispositivos(w, r, usuario.ID)
	case r.URL.Path == "/dispositivos/latido":
		e.registrarLatido(w, r, usuario.ID)
	}
}

func leerCuerpoJSON(w http.ResponseWriter, r *http.Request, maxBytes int64) ([]byte, bool) {
	media, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || media != "application/json" {
		responderError(w, http.StatusUnsupportedMediaType, "Se requiere Content-Type application/json")
		return nil, false
	}
	cuerpo, err := io.ReadAll(http.MaxBytesReader(w, r.Body, maxBytes))
	if err != nil {
		var maxErr *http.MaxBytesError
		if errors.As(err, &maxErr) {
			responderError(w, http.StatusRequestEntityTooLarge, "El cuerpo supera el límite permitido")
		} else {
			responderError(w, http.StatusBadRequest, "No se pudo leer el cuerpo JSON")
		}
		return nil, false
	}
	return cuerpo, true
}

func (e *enrutador) crearSesion(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	cuerpo, ok := leerCuerpoJSON(w, r, maxBodySesion)
	if !ok {
		return
	}
	resumen, creada, err := e.sesiones.Registrar(r.Context(), usuarioID, cuerpo)
	if err != nil {
		if errors.Is(err, sesiones.ErrConflictoContenido) {
			responderError(w, http.StatusConflict, err.Error())
			return
		}
		responderError(w, http.StatusBadRequest, err.Error())
		return
	}
	status := http.StatusOK
	if creada {
		status = http.StatusCreated
	}
	responderJSON(w, status, resumen)
}

func (e *enrutador) listarSesiones(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	estado := r.URL.Query().Get("estado")
	lista, err := e.sesiones.Listar(r.Context(), usuarioID, estado)
	if err != nil {
		if errors.Is(err, sesiones.ErrEstadoInvalido) {
			responderError(w, http.StatusBadRequest, err.Error())
			return
		}
		responderError(w, http.StatusInternalServerError, "Error al listar sesiones")
		return
	}
	responderJSON(w, http.StatusOK, sesiones.ListadoSesiones{Sesiones: lista})
}

func (e *enrutador) subrutaSesiones(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	partes := strings.Split(strings.TrimPrefix(r.URL.Path, "/sesiones/"), "/")
	id := partes[0]
	if len(partes) == 1 {
		detalle, err := e.sesiones.ObtenerDetalle(r.Context(), usuarioID, id)
		if errors.Is(err, sesiones.ErrSesionNoEncontrada) {
			responderError(w, http.StatusNotFound, "Sesión no encontrada")
		} else if err != nil {
			responderError(w, http.StatusInternalServerError, "Error al obtener la sesión")
		} else {
			responderJSON(w, http.StatusOK, detalle)
		}
		return
	}

	var resumen *sesiones.SesionResumen
	var err error
	msgConflicto := "No se puede aceptar una sesión descartada"
	if partes[1] == "aceptar" {
		resumen, err = e.sesiones.Aceptar(r.Context(), usuarioID, id)
	} else {
		msgConflicto = "No se puede descartar una sesión ya aceptada"
		resumen, err = e.sesiones.Descartar(r.Context(), usuarioID, id)
	}
	switch {
	case errors.Is(err, sesiones.ErrSesionNoEncontrada):
		responderError(w, http.StatusNotFound, "Sesión no encontrada")
	case errors.Is(err, sesiones.ErrConflictoEstado):
		responderError(w, http.StatusConflict, msgConflicto)
	case err != nil:
		responderError(w, http.StatusInternalServerError, "Error al actualizar la sesión")
	default:
		responderJSON(w, http.StatusOK, resumen)
	}
}

func (e *enrutador) listarProyectos(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	lista, err := e.proyectos.Listar(r.Context(), usuarioID)
	if err != nil {
		responderError(w, http.StatusInternalServerError, "Error al listar proyectos")
		return
	}
	responderJSON(w, http.StatusOK, proyectos.ListadoProyectos{Proyectos: lista})
}

func (e *enrutador) obtenerProyecto(w http.ResponseWriter, r *http.Request, usuarioID int64, id string) {
	proy, err := e.proyectos.Obtener(r.Context(), usuarioID, id)
	if err != nil {
		if errors.Is(err, proyectos.ErrProyectoNoEncontrado) {
			responderError(w, http.StatusNotFound, "Proyecto no encontrado")
			return
		}
		responderError(w, http.StatusInternalServerError, "Error al obtener el proyecto")
		return
	}
	responderJSON(w, http.StatusOK, proy)
}

func (e *enrutador) listarDispositivos(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	lista, err := e.dispositivos.Listar(r.Context(), usuarioID)
	if err != nil {
		responderError(w, http.StatusInternalServerError, "Error al listar dispositivos")
		return
	}
	responderJSON(w, http.StatusOK, dispositivos.ListadoDispositivos{Dispositivos: lista})
}

func (e *enrutador) registrarLatido(w http.ResponseWriter, r *http.Request, usuarioID int64) {
	cuerpo, ok := leerCuerpoJSON(w, r, maxBodyLatido)
	if !ok {
		return
	}
	disp, err := e.dispositivos.RegistrarLatido(r.Context(), usuarioID, cuerpo)
	if err != nil {
		responderError(w, http.StatusBadRequest, err.Error())
		return
	}
	responderJSON(w, http.StatusOK, disp)
}
