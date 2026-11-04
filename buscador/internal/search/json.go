package search

import (
	"encoding/json"
	"time"
)

func (r Resultado) MarshalJSON() ([]byte, error) {
	type plain Resultado
	return json.Marshal(struct {
		plain
		DuracionMS float64 `json:"duracion_ms"`
	}{plain(r), float64(r.Duracion) / float64(time.Millisecond)})
}

func (c EstadoCanal) MarshalJSON() ([]byte, error) {
	type plain EstadoCanal
	return json.Marshal(struct {
		plain
		DuracionMS float64 `json:"duracion_ms"`
	}{plain(c), float64(c.Duracion) / float64(time.Millisecond)})
}
