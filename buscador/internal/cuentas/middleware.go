package cuentas

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"strings"
	"time"
	"unicode/utf8"
)

type contextKey string

const usuarioKey contextKey = "cuentas_usuario"

// UsuarioDesdeContexto recupera el usuario autenticado desde el contexto de la petición, si existe.
func UsuarioDesdeContexto(ctx context.Context) *Usuario {
	if u, ok := ctx.Value(usuarioKey).(*Usuario); ok {
		return u
	}
	return nil
}

// ConfigMiddleware contiene las opciones de configuración para el middleware de autenticación y registro.
type ConfigMiddleware struct {
	ModoCompatibilidad bool
	ExcluirRutas       []string
	Logger             *slog.Logger
}

type responseCapture struct {
	http.ResponseWriter
	status int
	bytes  int64
}

func (w *responseCapture) WriteHeader(status int) {
	if w.status == 0 {
		w.status = status
		w.ResponseWriter.WriteHeader(status)
	}
}

func (w *responseCapture) Write(b []byte) (int, error) {
	if w.status == 0 {
		w.status = http.StatusOK
	}
	n, err := w.ResponseWriter.Write(b)
	w.bytes += int64(n)
	return n, err
}

func jsonError(w http.ResponseWriter, status int, msg string) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": msg})
}

func extraerResumen(r *http.Request) string {
	switch r.URL.Path {
	case "/search":
		if r.Body == nil {
			return ""
		}
		bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 16*1024))
		if err != nil {
			return ""
		}
		r.Body = io.NopCloser(bytes.NewReader(bodyBytes))

		var payload struct {
			Texto string `json:"texto"`
		}
		if json.Unmarshal(bodyBytes, &payload) == nil && payload.Texto != "" {
			return sanitizarResumen(payload.Texto, 60)
		}
		return ""

	case "/imagen/texto":
		contentType := r.Header.Get("Content-Type")
		if contentType == "" {
			contentType = "desconocido"
		}
		return fmt.Sprintf("[imagen %s]", contentType)

	case "/feedback":
		if r.Body == nil {
			return ""
		}
		bodyBytes, err := io.ReadAll(io.LimitReader(r.Body, 4*1024))
		if err != nil {
			return ""
		}
		r.Body = io.NopCloser(bytes.NewReader(bodyBytes))

		var payload struct {
			SolucionID string `json:"solucion_id"`
			Funciono   bool   `json:"funciono"`
		}
		if json.Unmarshal(bodyBytes, &payload) == nil && payload.SolucionID != "" {
			return fmt.Sprintf("solucion=%s funciono=%t", sanitizarResumen(payload.SolucionID, 30), payload.Funciono)
		}
		return ""

	default:
		if q := r.URL.Query().Get("q"); q != "" {
			return sanitizarResumen(q, 60)
		}
		return ""
	}
}

func sanitizarResumen(texto string, maxRunas int) string {
	// Reemplazar saltos de línea y tabulaciones con espacios
	limpio := strings.Map(func(r rune) rune {
		if r == '\n' || r == '\r' || r == '\t' {
			return ' '
		}
		if r < 32 {
			return -1
		}
		return r
	}, texto)
	limpio = strings.TrimSpace(limpio)

	if utf8.RuneCountInString(limpio) <= maxRunas {
		return limpio
	}

	runas := []rune(limpio)
	if len(runas) > maxRunas-3 {
		return string(runas[:maxRunas-3]) + "..."
	}
	return string(runas[:maxRunas])
}

// Middleware crea el middleware HTTP que valida el token Bearer y registra cada petición de forma asíncrona.
func Middleware(almacen *Almacen, cfg ConfigMiddleware) func(http.Handler) http.Handler {
	rutasExcluidas := make(map[string]bool)
	for _, ruta := range cfg.ExcluirRutas {
		rutasExcluidas[ruta] = true
	}
	// /health nunca requiere autenticación
	rutasExcluidas["/health"] = true

	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(writer http.ResponseWriter, r *http.Request) {
			// Solicitudes OPTIONS para CORS preflight no requieren autenticación
			if r.Method == http.MethodOptions {
				next.ServeHTTP(writer, r)
				return
			}

			// Rutas públicas como /health no requieren autenticación ni registro obligatorio
			if rutasExcluidas[r.URL.Path] {
				next.ServeHTTP(writer, r)
				return
			}

			// Extraer header X-Weir-Prueba opcional
			prueba := sanitizarResumen(r.Header.Get("X-Weir-Prueba"), 128)

			token := ExtraerBearerToken(r.Header.Get("Authorization"))
			var usuario *Usuario

			if token == "" {
				if cfg.ModoCompatibilidad {
					// Modo compatibilidad: se permite continuar sin usuario autenticado
				} else {
					jsonError(writer, http.StatusUnauthorized, "Se requiere token de autenticación")
					return
				}
			} else {
				if almacen == nil {
					jsonError(writer, http.StatusInternalServerError, "Servicio de autenticación no disponible")
					return
				}

				u, err := almacen.ObtenerUsuarioPorToken(r.Context(), token)
				if err != nil {
					if errors.Is(err, ErrTokenInvalido) {
						jsonError(writer, http.StatusUnauthorized, "Token inválido")
						return
					}
					if errors.Is(err, ErrUsuarioRevocado) {
						if u != nil {
							// Registrar intento con usuario revocado
							ahora := time.Now().UTC()
							almacen.RegistrarAsync(Registro{
								UsuarioID:  &u.ID,
								Momento:    ahora,
								Endpoint:   r.URL.Path,
								Metodo:     r.Method,
								Estado:     http.StatusForbidden,
								LatenciaMS: 0,
								Bytes:      0,
								Resumen:    "acceso denegado: cuenta revocada",
								Prueba:     prueba,
							})
						}
						jsonError(writer, http.StatusForbidden, "Usuario inactivo o revocado")
						return
					}
					jsonError(writer, http.StatusInternalServerError, "Error interno al verificar credenciales")
					return
				}
				usuario = u
				r = r.WithContext(context.WithValue(r.Context(), usuarioKey, usuario))
			}

			resumen := extraerResumen(r)
			rw := &responseCapture{ResponseWriter: writer}
			start := time.Now()

			next.ServeHTTP(rw, r)

			latencia := float64(time.Since(start)) / float64(time.Millisecond)
			status := rw.status
			if status == 0 {
				status = http.StatusOK
			}

			// Registro automático asíncrono para peticiones autenticadas
			if almacen != nil && usuario != nil {
				almacen.RegistrarAsync(Registro{
					UsuarioID:  &usuario.ID,
					Momento:    start.UTC(),
					Endpoint:   r.URL.Path,
					Metodo:     r.Method,
					Estado:     status,
					LatenciaMS: latencia,
					Bytes:      rw.bytes,
					Resumen:    resumen,
					Prueba:     prueba,
				})
			}
		})
	}
}
