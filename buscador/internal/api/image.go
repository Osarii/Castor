package api

import (
	"bytes"
	"context"
	"errors"
	_ "golang.org/x/image/webp"
	"image"
	_ "image/jpeg"
	_ "image/png"
	"io"
	"mime"
	"net/http"
	"orchestor/buscador/internal/vision"
	"time"
)

const MaxImagenBytes = 5 * 1024 * 1024
const margenMultipart = 64 * 1024

func imagenError(w http.ResponseWriter, err error) {
	var large *http.MaxBytesError
	if errors.As(err, &large) {
		jsonError(w, 413, "La imagen supera los 5 MB")
	} else {
		jsonError(w, 400, "Formulario de imagen inválido")
	}
}
func (h *handler) imagenTexto(w http.ResponseWriter, r *http.Request, info *requestInfo) {
	start := time.Now()
	media, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
	if err != nil || media != "multipart/form-data" {
		jsonError(w, 415, "Se requiere multipart/form-data con una imagen PNG, JPEG o WebP")
		return
	}
	if h.vision == nil {
		jsonError(w, 503, "La lectura de capturas no está disponible")
		return
	}
	select {
	case h.visionSlots <- struct{}{}:
		defer func() { <-h.visionSlots }()
	default:
		w.Header().Set("Retry-After", "5")
		jsonError(w, 503, "Hay demasiadas capturas en lectura")
		return
	}
	r.Body = http.MaxBytesReader(w, r.Body, MaxImagenBytes+margenMultipart)
	reader, err := r.MultipartReader()
	if err != nil {
		imagenError(w, err)
		return
	}
	part, err := reader.NextPart()
	if err != nil {
		imagenError(w, err)
		return
	}
	if part.FormName() != "imagen" {
		jsonError(w, 400, "Se requiere un único campo imagen")
		return
	}
	data, err := io.ReadAll(io.LimitReader(part, MaxImagenBytes+1))
	info.imageBytes = len(data)
	if err != nil {
		imagenError(w, err)
		return
	}
	if len(data) > MaxImagenBytes {
		jsonError(w, 413, "La imagen supera los 5 MB")
		return
	}
	if _, err = reader.NextPart(); err != io.EOF {
		if err != nil {
			imagenError(w, err)
		} else {
			jsonError(w, 400, "Se requiere un único campo imagen")
		}
		return
	}
	if _, err = io.Copy(io.Discard, r.Body); err != nil {
		imagenError(w, err)
		return
	}
	if len(data) == 0 {
		jsonError(w, 400, "La imagen está vacía o corrupta")
		return
	}
	info.imageType = http.DetectContentType(data)
	switch info.imageType {
	case "image/png", "image/jpeg", "image/webp":
	default:
		jsonError(w, 415, "Sólo se aceptan imágenes PNG, JPEG o WebP")
		return
	}
	config, _, err := image.DecodeConfig(bytes.NewReader(data))
	if err != nil {
		jsonError(w, 400, "La imagen está corrupta")
		return
	}
	info.width, info.height = config.Width, config.Height
	if config.Width < 1 || config.Height < 1 || config.Width > 4096 || config.Height > 4096 {
		jsonError(w, 400, "La imagen debe medir como máximo 4096 por 4096 píxeles")
		return
	}
	// DecodeConfig sólo lee cabeceras; la decodificación acotada detecta datos truncados.
	if _, _, err := image.Decode(bytes.NewReader(data)); err != nil {
		jsonError(w, 400, "La imagen está corrupta")
		return
	}
	ctx, cancel := context.WithTimeout(r.Context(), vision.DefaultTimeout)
	defer cancel()
	result, err := h.vision.Extraer(ctx, data)
	if err != nil {
		if errors.Is(err, context.DeadlineExceeded) || ctx.Err() != nil {
			jsonError(w, 504, "La lectura de la captura superó el tiempo de espera")
		} else {
			jsonError(w, 503, "El modelo de visión no está disponible")
		}
		return
	}
	result.DuracionMS = float64(time.Since(start)) / float64(time.Millisecond)
	jsonResponse(w, 200, result)
}
