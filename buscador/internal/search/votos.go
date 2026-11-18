package search

import (
	"context"
	"log/slog"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
	"time"
)

// MinVotosAjuste es el mínimo de votos (positivos + negativos) que necesita
// un caso (fingerprint) para participar en el ajuste por votos. Con menos,
// una muestra tan pequeña no dice nada y el caso queda igual.
const MinVotosAjuste = 3

// TiempoEsperaVotos acota la espera de la consulta a votos.db: la base usa
// busy_timeout=3000, así que con votos.db bloqueada cada búsqueda podría
// esperar hasta 3 segundos. La lectura del ranking debe vencer antes y la
// búsqueda seguir sin el ajuste.
const TiempoEsperaVotos = 150 * time.Millisecond

const (
	// AlfaPorDefecto controla cuánto pueden mover los votos un puntaje RRF.
	AlfaPorDefecto = 0.2
	// AlfaMaximo acota el factor: con 0.5 el peor factor es 0.75 y el mejor 1.25.
	// Así los votos reordenan casos con puntajes parecidos, pero nunca elevan
	// un caso irrelevante (mucho peor en RRF) al primer lugar.
	AlfaMaximo = 0.5
)

// VotosCaso son los votos locales registrados para un caso (fingerprint).
type VotosCaso struct {
	Positivos int
	Negativos int
}

// VotosRanking provee los votos, con una sola consulta por búsqueda y
// agrupada por fingerprint. Una implementación que devuelve error (base
// ausente, bloqueada o corrupta) nunca debe tumbar la búsqueda.
type VotosRanking interface {
	TotalesPorFingerprint(context.Context, []string) (map[string]VotosCaso, error)
}

// ajustarPorVotos aplica el ajuste acotado de votos, una sola vez por
// búsqueda y por caso:
//
//	puntaje = (positivos + 1) / (positivos + negativos + 2)   // suavizado, 0.5 sin votos
//	factor  = 1 + alfa*(puntaje - 0.5)                        // acotado a [1−α/2, 1+α/2]
//
// La base sobre la que se aplica el factor depende de si el reranker corrió:
//
//   - Reranker usado: se aplica sobre el puntaje del reranker, después del
//     reranker (así los votos no se pierden cuando el reranker reordena todo).
//   - Reranker sin usar (apagado, falla, timeout): se aplica sobre el puntaje
//     RRF de toda la lista, como antes.
//
// Nunca agrega casos y, si el proveedor falla o no responde a tiempo, deja el
// resultado intacto.
func (m *Motor) ajustarPorVotos(ctx context.Context, result *Resultado) {
	estado := EstadoCanal{}
	defer func() { result.Canales["votos"] = estado }()
	// Espera acotada: si votos.db está bloqueada, no cuelga la búsqueda.
	votosCtx, cancel := context.WithTimeout(ctx, TiempoEsperaVotos)
	defer cancel()
	totales, err := m.totales(votosCtx, result)
	if err != nil {
		estado.Motivo = "votos no disponibles"
		return
	}
	if state := result.Canales["reranker"]; state.Usado {
		estado.Usado, estado.Motivo = m.ajustarReranker(totales, result)
	} else {
		estado.Usado, estado.Motivo = m.ajustarRRF(totales, result)
	}
	estado.Resultados = len(result.Casos)
}

func (m *Motor) totales(ctx context.Context, result *Resultado) (map[string]VotosCaso, error) {
	fingerprints := make([]string, 0, len(result.Casos))
	for _, caso := range result.Casos {
		if caso.Fingerprint != "" {
			fingerprints = append(fingerprints, caso.Fingerprint)
		}
	}
	return m.opt.Votos.TotalesPorFingerprint(ctx, fingerprints)
}

// factores calcula el factor acotado de cada caso. Devuelve el mapa de
// fingerprints con al menos MinVotosAjuste votos y su factor.
func factores(totales map[string]VotosCaso, alfa float64) map[string]float64 {
	out := map[string]float64{}
	for fp, conteo := range totales {
		total := conteo.Positivos + conteo.Negativos
		if total < MinVotosAjuste {
			continue
		}
		puntaje := (float64(conteo.Positivos) + 1) / (float64(total) + 2)
		out[fp] = 1 + alfa*(puntaje-0.5)
	}
	return out
}

// ajustarRRF multiplica el puntaje RRF por el factor y reordena toda la lista
// con el criterio determinista de RRF: score descendente, empate → ID ascendente.
func (m *Motor) ajustarRRF(totales map[string]VotosCaso, result *Resultado) (bool, string) {
	factor := factores(totales, m.opt.VotosAlfa)
	for i := range result.Casos {
		if f, ok := factor[result.Casos[i].Fingerprint]; ok {
			result.Casos[i].Score *= f
		}
	}
	sort.Slice(result.Casos, func(i, j int) bool {
		if result.Casos[i].Score != result.Casos[j].Score {
			return result.Casos[i].Score > result.Casos[j].Score
		}
		return result.Casos[i].ID < result.Casos[j].ID
	})
	return true, "ajuste por votos"
}

// ajustarReranker aplica el factor sobre el puntaje del reranker (solo el
// bloque que el reranker reordenó) y reordena ese bloque. Algunos rerankers
// devuelven logits, que pueden ser negativos: multiplicar un puntaje negativo
// por un factor > 1 lo empeora y por un factor < 1 lo mejora, invirtiendo el
// sentido del ajuste. Se normaliza con la sigmoidal: p = sig(score) ∈ (0,1),
// p' = clamp(p·factor) y score' = logit(p'). Así el factor conserva siempre el
// sentido (más votos positivos → más arriba) y su efecto queda acotado —
// con |logit| grande la sigmoidal satura y el ajuste no mueve nada, igual
// que en el camino RRF los casos muy separados no se cruzan.
func (m *Motor) ajustarReranker(totales map[string]VotosCaso, result *Resultado) (bool, string) {
	factor := factores(totales, m.opt.VotosAlfa)
	n := min(len(result.puntajesReranker), len(result.Casos))
	salieron := false
	for i := 0; i < n; i++ {
		f, ok := factor[result.Casos[i].Fingerprint]
		if !ok {
			continue
		}
		result.Casos[i].Score = logitLimitado(sigmoid(result.puntajesReranker[i]) * f)
		salieron = true
	}
	if !salieron {
		// Nadie participó: el orden del reranker se queda como está.
		return true, "ajuste por votos (sin efecto)"
	}
	bloque := result.Casos[:n]
	sort.SliceStable(bloque, func(i, j int) bool {
		if bloque[i].Score != bloque[j].Score {
			return bloque[i].Score > bloque[j].Score
		}
		return bloque[i].ID < bloque[j].ID
	})
	return true, "ajuste por votos (reranker)"
}

func sigmoid(s float64) float64 {
	if s < -30 {
		s = -30
	} else if s > 30 {
		s = 30
	}
	return 1 / (1 + math.Exp(-s))
}

func logitLimitado(p float64) float64 {
	const limite = 1e-9
	p = min(max(p, limite), 1-limite)
	return math.Log(p / (1 - p))
}

// VotosRankingEntorno lee las variables de entorno del ajuste y registra en
// el log toda desviación: CASTOR_VOTOS_RANKING activa el ajuste (1 o true)
// y CASTOR_VOTOS_ALFA fija alfa en [0, 0.5]; fuera de rango o mal escrita
// cae al valor por defecto y lo anota.
func VotosRankingEntorno(log *slog.Logger) (activa bool, alfa float64) {
	if log == nil {
		log = slog.Default()
	}
	alfa = AlfaPorDefecto
	if raw := strings.TrimSpace(os.Getenv("CASTOR_VOTOS_RANKING")); raw == "1" || raw == "true" {
		activa = true
	}
	config := os.Getenv("CASTOR_VOTOS_ALFA")
	if valor, err := strconv.ParseFloat(strings.TrimSpace(config), 64); err == nil {
		if valor >= 0 && valor <= AlfaMaximo && !math.IsNaN(valor) && !math.IsInf(valor, 0) {
			alfa = valor
		} else {
			log.Warn("CASTOR_VOTOS_ALFA fuera de rango; se usa el valor por defecto", "valor", config, "rango", "0 a 0.5", "alfa", alfa)
		}
	} else if strings.TrimSpace(config) != "" {
		log.Warn("CASTOR_VOTOS_ALFA inválido; se usa el valor por defecto", "valor", config, "alfa", alfa)
	}
	return activa, alfa
}
