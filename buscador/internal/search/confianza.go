package search

import (
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
)

type Confianza struct {
	Nivel  string   `json:"nivel"`
	Motivo string   `json:"motivo"`
	Margen *float64 `json:"margen"`
}

var (
	fileURLRe = regexp.MustCompile(`(?i)file://[^\s"'<>]+`)
	pathRe    = regexp.MustCompile(`(?:^|[\s"'(=])(?:[A-Za-z]:\\|/|\.\.?/)[^\s"'<>(),;]+|(?:^|[\s"'(=])(?:[[:alnum:]_.-]+/)+[[:alnum:]_.-]+\.[[:alpha:]]+`)
	lineColRe = regexp.MustCompile(`:\d+:\d+\b`)
	spacesRe  = regexp.MustCompile(`\s+`)
)

func normalizarTextoBusqueda(text string) string {
	text = fileURLRe.ReplaceAllString(text, " ")
	text = lineColRe.ReplaceAllString(text, " ")
	text = pathRe.ReplaceAllString(text, " ")
	return strings.TrimSpace(spacesRe.ReplaceAllString(text, " "))
}

func confidenceThreshold(name string, fallback float64) float64 {
	v, err := strconv.ParseFloat(os.Getenv(name), 64)
	if err != nil || math.IsNaN(v) || math.IsInf(v, 0) {
		return fallback
	}
	return v
}

func calcularHayCaso(similitudTop1 *float64) bool {
	if similitudTop1 == nil {
		return false
	}
	minSim := confidenceThreshold("CASTOR_SIMILITUD_MIN", 0.62)
	return *similitudTop1 >= minSim
}

func calcularConfianza(result Resultado) Confianza {
	if len(result.Casos) == 0 {
		return Confianza{Nivel: "ninguna", Motivo: "sin resultados"}
	}
	first := result.Casos[0].Score
	if result.Casos[0].PuntajeReranker != nil {
		first = *result.Casos[0].PuntajeReranker
	}
	// El margen solo se calcula entre puntajes de la misma escala: si el
	// reranker puntuó solo parte de los casos (RerankTopN bajo), restar el
	// Score RRF del segundo al logit del primero mezclaría escalas.
	var margin *float64
	if len(result.Casos) > 1 {
		r0, r1 := result.Casos[0].PuntajeReranker, result.Casos[1].PuntajeReranker
		switch {
		case r0 != nil && r1 != nil:
			value := *r0 - *r1
			margin = &value
		case r0 == nil && r1 == nil:
			value := first - result.Casos[1].Score
			margin = &value
		}
	}
	if result.Orden != "reranker" && result.Orden != "votos" || result.Casos[0].PuntajeReranker == nil {
		minSim := confidenceThreshold("CASTOR_SIMILITUD_MIN", 0.62)
		if result.SimilitudTop1 != nil && *result.SimilitudTop1 < minSim {
			return Confianza{Nivel: "ninguna", Motivo: "sin caso parecido", Margen: margin}
		}
		return Confianza{Nivel: "baja", Motivo: "sin puntaje de reranker calibrado", Margen: margin}
	}
	if margin == nil {
		return Confianza{Nivel: "baja", Motivo: "sin margen calculable (un solo resultado o puntajes de distinta escala)", Margen: nil}
	}
	high := confidenceThreshold("CASTOR_CONFIANZA_ALTA", 4.22)
	medium := confidenceThreshold("CASTOR_CONFIANZA_MEDIA", 1.56)
	marginHigh := confidenceThreshold("CASTOR_CONFIANZA_MARGEN_ALTA", 1.0)
	marginMedium := confidenceThreshold("CASTOR_CONFIANZA_MARGEN_MEDIA", 0.1)
	switch {
	case first >= high && *margin >= marginHigh:
		return Confianza{Nivel: "alta", Motivo: "puntaje y margen superan los umbrales configurados", Margen: margin}
	case first > medium && *margin >= marginMedium:
		return Confianza{Nivel: "media", Motivo: "puntaje supera el máximo observado fuera de biblioteca y margen es suficiente", Margen: margin}
	default:
		return Confianza{Nivel: "baja", Motivo: "puntaje o margen insuficiente para los umbrales configurados", Margen: margin}
	}
}
