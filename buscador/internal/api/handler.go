package api

import (
	"bytes"
	"context"
	"crypto/sha256"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"log/slog"
	"mime"
	"net"
	"net/http"
	"net/url"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/feedback"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/vision"
	"os"
	"path"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
	"unicode/utf8"
)

const CSP = "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'"

type LectorImagen interface {
	Extraer(context.Context, []byte) (vision.Resultado, error)
}
type Opciones struct {
	Votos           *feedback.Almacen
	BaseBusqueda    *sql.DB
	Vision          LectorImagen
	MaxConcurrentes int
	Logger          *slog.Logger
	Estaticos       fs.FS
	// RankingVotos refleja que el ajuste de ranking por votos quedó activo
	// en el motor; se reporta en /health dentro del bloque feedback.
	RankingVotos bool
}
type handler struct {
	votos        *feedback.Almacen
	baseBusqueda *sql.DB
	limite       limiteVotos
	motor        *search.Motor
	salud        SaludFunc
	log          *slog.Logger
	slots        chan struct{}
	static       fs.FS
	files        http.Handler
	sequence     atomic.Uint64
	vision       LectorImagen
	visionSlots  chan struct{}
	rankingVotos bool
}
type responseWriter struct {
	http.ResponseWriter
	status int
}

func (w *responseWriter) WriteHeader(status int) {
	if w.status == 0 {
		w.status = status
		w.ResponseWriter.WriteHeader(status)
	}
}
func (w *responseWriter) Write(b []byte) (int, error) {
	if w.status == 0 {
		w.WriteHeader(200)
	}
	return w.ResponseWriter.Write(b)
}

type requestInfo struct {
	k, results, length int
	hash               string
	channels           []string
	imageBytes         int
	imageType          string
	width, height      int
}

func Nuevo(motor *search.Motor, salud SaludFunc, opt Opciones) http.Handler {
	if opt.MaxConcurrentes <= 0 {
		opt.MaxConcurrentes = 16
	}
	if opt.Logger == nil {
		opt.Logger = slog.New(slog.NewJSONHandler(os.Stderr, nil))
	}
	h := &handler{votos: opt.Votos, baseBusqueda: opt.BaseBusqueda, motor: motor, salud: salud, log: opt.Logger, slots: make(chan struct{}, opt.MaxConcurrentes), static: opt.Estaticos, vision: opt.Vision, visionSlots: make(chan struct{}, 2), rankingVotos: opt.RankingVotos}
	if opt.Estaticos != nil {
		h.files = http.FileServer(http.FS(opt.Estaticos))
	}
	return h
}
func jsonResponse(w http.ResponseWriter, status int, value any) {
	data, err := json.Marshal(value)
	if err != nil {
		status = 500
		data = []byte(`{"error":"No se pudo preparar la respuesta"}`)
	}
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(status)
	_, _ = w.Write(append(data, '\n'))
}
func jsonError(w http.ResponseWriter, status int, message string) {
	jsonResponse(w, status, map[string]string{"error": message})
}
func (h *handler) ServeHTTP(writer http.ResponseWriter, r *http.Request) {
	start := time.Now()
	w := &responseWriter{ResponseWriter: writer}
	emptyHash := sha256.Sum256(nil)
	info := requestInfo{channels: []string{}, hash: fmt.Sprintf("%x", emptyHash)[:12]}
	id := fmt.Sprintf("%x-%x", start.UnixNano(), h.sequence.Add(1))
	w.Header().Set("X-Content-Type-Options", "nosniff")
	w.Header().Set("Content-Security-Policy", CSP)
	w.Header().Set("Referrer-Policy", "no-referrer")
	w.Header().Set("X-Request-ID", id)
	w.Header().Add("Vary", "Origin")
	origin := r.Header.Get("Origin")
	allowed := allowedOrigin(origin)
	if allowed {
		w.Header().Set("Access-Control-Allow-Origin", origin)
	}
	defer func() {
		if recover() != nil && w.status == 0 {
			jsonError(w, 500, "Error interno del servidor")
		}
		status := w.status
		if status == 0 {
			status = 200
		}
		if r.URL.Path == "/imagen/texto" {
			h.log.Info("request", "metodo", r.Method, "ruta", r.URL.Path, "estado", status, "dur_ms", float64(time.Since(start))/float64(time.Millisecond), "request_id", id, "imagen_bytes", info.imageBytes, "imagen_tipo", info.imageType, "imagen_ancho", info.width, "imagen_alto", info.height)
			return
		}
		h.log.Info("request", "metodo", r.Method, "ruta", r.URL.Path, "estado", status,
			"dur_ms", float64(time.Since(start))/float64(time.Millisecond), "k", info.k,
			"resultados", info.results, "canales_usados", info.channels, "request_id", id,
			"texto_largo", info.length, "texto_sha256", info.hash)
	}()
	methods := ""
	switch r.URL.Path {
	case "/search", "/imagen/texto", "/feedback":
		methods = "POST, OPTIONS"
	case "/health":
		methods = "GET, OPTIONS"
	default:
		name := strings.TrimPrefix(path.Clean(r.URL.Path), "/")
		if r.URL.Path == "/" {
			name = "index.html"
		}
		if h.static != nil && (r.URL.Path == "/" || r.URL.Path == "/"+name) {
			if stat, err := fs.Stat(h.static, name); err == nil && !stat.IsDir() {
				methods = "GET, HEAD, OPTIONS"
			}
		}
	}
	if methods == "" {
		jsonError(w, 404, "Ruta no encontrada")
		return
	}
	if r.Method == http.MethodOptions {
		w.Header().Set("Allow", methods)
		if allowed {
			w.Header().Set("Access-Control-Allow-Methods", methods)
			w.Header().Set("Access-Control-Allow-Headers", "Content-Type")
		}
		w.WriteHeader(http.StatusNoContent)
		return
	}
	valid := false
	for _, method := range strings.Split(methods, ", ") {
		if method == r.Method {
			valid = true
		}
	}
	if !valid {
		w.Header().Set("Allow", methods)
		jsonError(w, 405, "Método no permitido")
		return
	}
	switch r.URL.Path {
	case "/feedback":
		h.feedback(w, r)
	case "/search":
		h.search(w, r, &info)
	case "/imagen/texto":
		h.imagenTexto(w, r, &info)
	case "/health":
		state := Salud{Estado: "error", Version: Version, Base: BaseSalud{Esquema: localdb.SchemaVersion, Cobertura: "0/0"}}
		if h.salud != nil {
			state = h.salud(r.Context())
		}
		state.Feedback.Disponible = h.votos.Disponible(r.Context())
		state.Feedback.Ranking = h.rankingVotos && state.Feedback.Disponible
		status := 200
		if state.Estado == "error" {
			status = 503
		}
		jsonResponse(w, status, state)
	default:
		h.files.ServeHTTP(w, r)
	}
}
func (h *handler) search(w http.ResponseWriter, r *http.Request, info *requestInfo) {
	media, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || media != "application/json" {
		jsonError(w, 415, "Se requiere Content-Type application/json")
		return
	}
	body, err := io.ReadAll(http.MaxBytesReader(w, r.Body, 16*1024))
	if err != nil {
		var large *http.MaxBytesError
		if errors.As(err, &large) {
			jsonError(w, 413, "El cuerpo supera los 16 KB")
		} else {
			jsonError(w, 400, "No se pudo leer el JSON")
		}
		return
	}
	var input struct {
		Texto string          `json:"texto"`
		K     json.RawMessage `json:"k"`
	}
	decoder := json.NewDecoder(bytes.NewReader(body))
	decoder.DisallowUnknownFields()
	if decoder.Decode(&input) != nil || decoder.Decode(new(any)) != io.EOF {
		jsonError(w, 400, "Solicitud JSON inválida")
		return
	}
	info.length = utf8.RuneCountInString(input.Texto)
	sum := sha256.Sum256([]byte(input.Texto))
	info.hash = fmt.Sprintf("%x", sum)[:12]
	if len(input.K) > 0 {
		if bytes.Equal(bytes.TrimSpace(input.K), []byte("null")) || json.Unmarshal(input.K, &info.k) != nil {
			jsonError(w, 400, "Solicitud JSON inválida")
			return
		}
	}
	if info.k == 0 {
		info.k = 5
	}
	if info.k < 1 {
		info.k = 1
	}
	if info.k > 20 {
		info.k = 20
	}
	if strings.TrimSpace(input.Texto) == "" || info.length > 2000 {
		jsonError(w, 400, "La consulta debe tener entre 1 y 2000 caracteres")
		return
	}
	select {
	case h.slots <- struct{}{}:
		defer func() { <-h.slots }()
	default:
		w.Header().Set("Retry-After", "1")
		jsonError(w, 503, "Hay demasiadas búsquedas en curso")
		return
	}
	if h.motor == nil {
		jsonError(w, 503, "La base de datos no está disponible")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 5*time.Second)
	defer cancel()
	result, err := h.motor.Buscar(ctx, search.Consulta{Texto: input.Texto, K: info.k})
	if err != nil {
		switch {
		case errors.Is(err, search.ErrConsultaInvalida):
			jsonError(w, 400, "La consulta debe tener entre 1 y 2000 caracteres")
		case errors.Is(err, search.ErrBaseDatos):
			jsonError(w, 503, "La base de datos no está disponible")
		default:
			jsonError(w, 500, "Error interno de búsqueda")
		}
		return
	}
	h.sumarVotos(ctx, &result)
	info.results = len(result.Casos)
	for _, name := range []string{"exacto", "lexico", "semantico", "reranker"} {
		if result.Canales[name].Usado {
			info.channels = append(info.channels, name)
		}
	}
	jsonResponse(w, 200, result)
}
func allowedOrigin(origin string) bool {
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
