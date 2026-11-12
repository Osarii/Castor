package search

import (
	"fmt"
	"math"
	"strconv"
	"strings"
)

// UmbralPorOmision es el puntaje mínimo del reranker (bge-reranker-v2-m3) para el primer resultado.
// Con 30 consultas con respuesta y 24 sin ella conserva 30/30 y rechaza 21/24; subirlo a 0 rechaza 23/24
// pero pierde 3 consultas con respuesta.
const UmbralPorOmision = "-2.5"

// ParseUmbral interpreta el valor de -umbral-reranker o CASTOR_UMBRAL_RERANKER.
// Vacío, "off" o "no" desactivan el umbral y devuelven nil.
func ParseUmbral(valor string) (*float64, error) {
	v := strings.ToLower(strings.TrimSpace(valor))
	if v == "" || v == "off" || v == "no" {
		return nil, nil
	}
	n, err := strconv.ParseFloat(v, 64)
	if err != nil || math.IsNaN(n) || math.IsInf(n, 0) || n < -50 || n > 50 {
		return nil, fmt.Errorf("umbral del reranker inválido: use un número entre -50 y 50, o off")
	}
	return &n, nil
}
