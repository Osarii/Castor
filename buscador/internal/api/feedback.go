package api

import (
	"bytes"
	"context"
	"crypto/rand"
	"database/sql"
	"encoding/hex"
	"encoding/json"
	"errors"
	"io"
	"mime"
	"net"
	"net/http"
	"net/url"
	"sort"
	"strconv"
	"strings"
	"sync"
	"time"

	"orchestor/buscador/internal/feedback"
	"orchestor/buscador/internal/search"
)

const cookieVotante = "castor_votante"

type limiteVotos struct {
	mu       sync.Mutex
	entradas map[string][]time.Time
}

func (l *limiteVotos) permitir(votante, ip string, ahora time.Time) int {
	l.mu.Lock()
	defer l.mu.Unlock()
	if l.entradas == nil {
		l.entradas = map[string][]time.Time{}
	}
	// Las entradas caducadas se eliminan para no conservar identidades ni IP indefinidamente.
	for key, hits := range l.entradas {
		n := 0
		for n < len(hits) && !hits[n].After(ahora.Add(-time.Minute)) {
			n++
		}
		if n == len(hits) {
			delete(l.entradas, key)
		} else {
			l.entradas[key] = hits[n:]
		}
	}
	keys := []string{"v:" + votante, "ip:" + ip}
	wait := time.Duration(0)
	for _, key := range keys {
		hits := l.entradas[key]
		if len(hits) >= 10 {
			d := hits[0].Add(time.Minute).Sub(ahora)
			if d > wait {
				wait = d
			}
		}
	}
	if wait > 0 {
		return int((wait + time.Second - 1) / time.Second)
	}
	for _, key := range keys {
		l.entradas[key] = append(l.entradas[key], ahora)
	}
	return 0
}
func origenPropio(r *http.Request) bool {
	origin := r.Header.Get("Origin")
	if origin == "" || allowedOrigin(origin) {
		return true
	}
	u, err := url.Parse(origin)
	scheme := "http"
	if r.TLS != nil {
		scheme = "https"
	}
	return err == nil && u.Scheme == scheme && u.Host == r.Host && u.User == nil && u.Path == "" && u.RawPath == "" && u.RawQuery == "" && !u.ForceQuery && u.Fragment == "" && !strings.Contains(origin, "#")
}
func (h *handler) feedback(w http.ResponseWriter, r *http.Request) {
	if !origenPropio(r) {
		jsonError(w, 403, "Origen no permitido")
		return
	}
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
		SolucionID  *string `json:"solucion_id"`
		Fingerprint *string `json:"fingerprint"`
		Funciono    *bool   `json:"funciono"`
	}
	decoder := json.NewDecoder(bytes.NewReader(body))
	decoder.DisallowUnknownFields()
	if decoder.Decode(&input) != nil || decoder.Decode(new(any)) != io.EOF || input.SolucionID == nil || strings.TrimSpace(*input.SolucionID) == "" || input.Fingerprint == nil || strings.TrimSpace(*input.Fingerprint) == "" || input.Funciono == nil {
		jsonError(w, 400, "Solicitud JSON inválida")
		return
	}
	select {
	case h.slots <- struct{}{}:
		defer func() { <-h.slots }()
	default:
		w.Header().Set("Retry-After", "1")
		jsonError(w, 503, "Hay demasiadas solicitudes en curso")
		return
	}
	if h.votos == nil || h.baseBusqueda == nil {
		jsonError(w, 503, "Los votos no están disponibles")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 5*time.Second)
	defer cancel()
	var base feedback.Contadores
	err = h.baseBusqueda.QueryRowContext(ctx, "SELECT COALESCE(confirmations,0),COALESCE(failures,0) FROM soluciones WHERE id=? AND fingerprint=?", *input.SolucionID, *input.Fingerprint).Scan(&base.Confirmations, &base.Failures)
	if errors.Is(err, sql.ErrNoRows) {
		jsonError(w, 404, "La solución no existe en ese caso")
		return
	}
	if err != nil {
		jsonError(w, 503, "La base de datos no está disponible")
		return
	}
	token := ""
	if cookie, err := r.Cookie(cookieVotante); err == nil && len(cookie.Value) == 32 {
		if _, err = hex.DecodeString(cookie.Value); err == nil {
			token = cookie.Value
		}
	}
	nueva := token == ""
	if nueva {
		random := make([]byte, 16)
		if _, err = rand.Read(random); err != nil {
			jsonError(w, 503, "Los votos no están disponibles")
			return
		}
		token = hex.EncodeToString(random)
	}
	hash := h.votos.Hash(token)
	ip, _, err := net.SplitHostPort(r.RemoteAddr)
	if err != nil {
		ip = r.RemoteAddr
	}
	if wait := h.limite.permitir(hash, ip, time.Now()); wait > 0 {
		w.Header().Set("Retry-After", strconv.Itoa(wait))
		jsonError(w, 429, "Demasiados votos; espere antes de volver a votar")
		return
	}
	local, err := h.votos.Registrar(ctx, *input.SolucionID, *input.Fingerprint, *input.Funciono, hash)
	if errors.Is(err, feedback.ErrRepetido) {
		jsonError(w, 409, "Ese votante ya votó por esa solución")
		return
	}
	if err != nil {
		jsonError(w, 503, "Los votos no están disponibles")
		return
	}
	if nueva {
		http.SetCookie(w, &http.Cookie{Name: cookieVotante, Value: token, Path: "/", HttpOnly: true, Secure: r.TLS != nil, SameSite: http.SameSiteStrictMode, MaxAge: 365 * 24 * 60 * 60, Expires: time.Now().UTC().Add(365 * 24 * time.Hour)})
	}
	jsonResponse(w, 200, struct {
		SolucionID    string `json:"solucion_id"`
		Confirmations int    `json:"confirmations"`
		Failures      int    `json:"failures"`
	}{*input.SolucionID, base.Confirmations + local.Confirmations, base.Failures + local.Failures})
}
func (h *handler) sumarVotos(ctx context.Context, result *search.Resultado) {
	if h.votos == nil {
		return
	}
	ids := []string{}
	for _, caso := range result.Casos {
		for _, solucion := range caso.Soluciones {
			ids = append(ids, solucion.ID)
		}
	}
	totals, err := h.votos.Totales(ctx, ids)
	if err != nil {
		h.log.Warn("No se pudieron leer los votos locales; se usan los contadores de la exportación")
		return
	}
	for i := range result.Casos {
		solutions := result.Casos[i].Soluciones
		for j := range solutions {
			c := totals[solutions[j].ID]
			solutions[j].Confirmations += c.Confirmations
			solutions[j].Failures += c.Failures
		}
		sort.SliceStable(solutions, func(i, j int) bool {
			a, b := solutions[i], solutions[j]
			if a.Confirmations-a.Failures == b.Confirmations-b.Failures {
				return a.RID < b.RID
			}
			return a.Confirmations-a.Failures > b.Confirmations-b.Failures
		})
	}
}
