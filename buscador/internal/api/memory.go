package api

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"mime"
	"net/http"
	"strings"
	"time"
	"unicode/utf8"
)

func (h *handler) memoria(w http.ResponseWriter, r *http.Request) {
	media, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || media != "application/json" {
		jsonError(w, 415, "Se requiere Content-Type application/json")
		return
	}
	var input struct {
		Agrupar    bool     `json:"agrupar"`
		Consulta   string   `json:"consulta"`
		Documentos []string `json:"documentos"`
	}
	decoder := json.NewDecoder(http.MaxBytesReader(w, r.Body, 128*1024))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&input); err != nil {
		var large *http.MaxBytesError
		if errors.As(err, &large) {
			jsonError(w, 413, "El cuerpo supera los 128 KB")
		} else {
			jsonError(w, 400, "Solicitud JSON inválida")
		}
		return
	}
	if decoder.Decode(new(any)) != io.EOF || !textoMemoriaValido(input.Consulta) ||
		len(input.Documentos) == 0 || len(input.Documentos) > 20 {
		jsonError(w, 400, "Indique una consulta y entre 1 y 20 documentos")
		return
	}
	for _, document := range input.Documentos {
		if !textoMemoriaValido(document) {
			jsonError(w, 400, "Cada texto debe tener entre 1 y 2000 caracteres")
			return
		}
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
		jsonError(w, 503, "El motor semántico no está disponible")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), 5*time.Second)
	defer cancel()
	orden, err := h.motor.OrdenarMemoria(ctx, input.Consulta, input.Documentos, input.Agrupar)
	if err != nil {
		jsonError(w, 503, "El motor semántico no está disponible")
		return
	}
	jsonResponse(w, 200, struct {
		Orden []int `json:"orden"`
	}{orden})
}

func textoMemoriaValido(text string) bool {
	return strings.TrimSpace(text) != "" && utf8.RuneCountInString(text) <= 2000
}
