package search

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"errors"
	"fmt"
	"log/slog"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"

	"orchestor/buscador/internal/testfixture"
)

type votosFalsos map[string]VotosCaso

func (v votosFalsos) TotalesPorFingerprint(context.Context, []string) (map[string]VotosCaso, error) {
	return map[string]VotosCaso(v), nil
}

type votosFallan struct{}

func (votosFallan) TotalesPorFingerprint(context.Context, []string) (map[string]VotosCaso, error) {
	return nil, errors.New("base de votos corrupta")
}

func fingerprintN(n int) string { return fmt.Sprintf("fp-%02d", n) }

// armarCanales sustituye los tres canales por salidas fijas: el canal exacto
// devuelve la lista completa, el canal léxico una lista corta opcional, y el
// semántico se queda sin resultados.
func armarCanales(t *testing.T, opt Opciones, exacto, lexico []Caso) *Motor {
	t.Helper()
	db := reader(t, testfixture.Crear(t, 30))
	m := Nuevo(db, nil, opt)
	m.canales = [3]canal{
		func(context.Context, *sql.Conn, string) (salidaCanal, error) {
			return salidaCanal{casos: exacto, estado: EstadoCanal{Usado: true}}, nil
		},
		func(context.Context, *sql.Conn, string) (salidaCanal, error) {
			return salidaCanal{casos: lexico, estado: EstadoCanal{Usado: true}}, nil
		},
		func(context.Context, *sql.Conn, string) (salidaCanal, error) {
			return salidaCanal{}, nil
		},
	}
	return m
}

func buscarCanales(t *testing.T, m *Motor, k int) Resultado {
	t.Helper()
	result, err := m.Buscar(context.Background(), Consulta{Texto: "fix", K: k})
	if err != nil {
		t.Fatalf("buscar: %v", err)
	}
	return result
}

func orden(result Resultado) []int64 {
	out := []int64{}
	for _, c := range result.Casos {
		out = append(out, c.ID)
	}
	return out
}

func casosJSON(result Resultado) []byte {
	// El orden "byte a byte" se compara sobre los casos: la duración y las
	// marcas de tiempo de cada canal cambian entre corridas.
	data, _ := json.Marshal(struct {
		Casos []Caso `json:"casos"`
	}{result.Casos})
	return data
}

func igualesJSON(a, b Resultado) bool {
	return bytes.Equal(casosJSON(a), casosJSON(b))
}

func consecutivos(n int) []Caso {
	casos := []Caso{}
	for i := 1; i <= n; i++ {
		casos = append(casos, Caso{ID: int64(i), Fingerprint: fingerprintN(i)})
	}
	return casos
}

func indexDe(ids []int64, id int64) int {
	for i, v := range ids {
		if v == id {
			return i
		}
	}
	return -1
}

// Sin la variable CASTOR_VOTOS_RANKING (VotosActivar=false), el orden es
// idéntico byte a byte a la búsqueda sin proveedor de votos, con un fixture
// de 5 casos.
func TestVotosApagadoMismoOrden(t *testing.T) {
	base := buscarCanales(t, armarCanales(t, Opciones{}, consecutivos(5), nil), 20)
	copiaVotos := votosFalsos{fingerprintN(1): {Positivos: 20}, fingerprintN(2): {Positivos: 4}}
	apagado := armarCanales(t, Opciones{Votos: copiaVotos, VotosActivar: false, VotosAlfa: 0.2}, consecutivos(5), nil)
	encendido := armarCanales(t, Opciones{Votos: copiaVotos, VotosActivar: true, VotosAlfa: 0.2}, consecutivos(5), nil)
	if !igualesJSON(base, buscarCanales(t, apagado, 20)) {
		t.Fatalf("sin la variable el orden debe ser idéntico: base=%v apagado=%v", orden(base), orden(buscarCanales(t, apagado, 20)))
	}
	if igualesJSON(base, buscarCanales(t, encendido, 20)) {
		t.Fatal("con el ajuste encendido y votos suficientes el orden debía cambiar")
	}
	if estado := buscarCanales(t, encendido, 20).Canales["votos"]; !estado.Usado {
		t.Fatalf("canal votos incorrecto con ajuste activo: %+v", estado)
	}
	if estado := buscarCanales(t, apagado, 20).Canales["votos"]; estado != (EstadoCanal{}) {
		t.Fatalf("canal votos debe quedar vacío con el ajuste apagado: %+v", estado)
	}
}

func TestOrdenFinalVotosSoloSiCambia(t *testing.T) {
	conVotos := armarCanales(t, Opciones{Votos: votosFalsos{fingerprintN(5): {Positivos: 50}}, VotosActivar: true, VotosAlfa: 0.2}, consecutivos(5), nil)
	if got := buscarCanales(t, conVotos, 5).Orden; got != "votos" {
		t.Fatalf("orden=%q, quería votos cuando cambió el ranking", got)
	}
	sinEfecto := armarCanales(t, Opciones{Votos: votosFalsos{}, VotosActivar: true, VotosAlfa: 0.2}, consecutivos(5), nil)
	if got := buscarCanales(t, sinEfecto, 5).Orden; got != "rrf" {
		t.Fatalf("orden=%q, quería rrf sin cambios por votos", got)
	}
}

// Dos casos con el mismo puntaje RRF: el que tiene más votos positivos queda
// primero, y con menos de 3 votos el empate queda como lo deja RRF.
func TestVotosEmpate(t *testing.T) {
	// empate real: caso 1 rank 1 en el canal exacto y caso 2 rank 1 en el
	// canal léxico, ambos con score 1/61 y pesos iguales.
	base := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}}
	otro := []Caso{{ID: 2, Fingerprint: fingerprintN(2)}}
	opt := Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1}, VotosActivar: true, VotosAlfa: 0.2}
	if !reflect.DeepEqual(orden(buscarCanales(t, armarCanales(t, opt, base, otro), 2)), []int64{1, 2}) {
		t.Fatal("el caso base debe estar sin el proveedor de votos que filtra el orden")
	}
	opt.Votos = votosFalsos{fingerprintN(2): {Positivos: 10}}
	if !reflect.DeepEqual(orden(buscarCanales(t, armarCanales(t, opt, base, otro), 2)), []int64{2, 1}) {
		t.Fatal("con 10 votos positivos, el empate se resuelve a favor del votado")
	}
	opt.Votos = votosFalsos{fingerprintN(2): {Positivos: 1}}
	if !reflect.DeepEqual(orden(buscarCanales(t, armarCanales(t, opt, base, otro), 2)), []int64{1, 2}) {
		t.Fatal("con 1 voto (menos del mínimo) no debe reordenar")
	}
}

// Un caso con muchos votos positivos pero un RRF mucho bajo no sube al primer
// lugar: la cota del factor (máximo 1.25 con alfa 0.5) no lo permite.
func TestVotosCotaAlfa(t *testing.T) {
	votos := votosFalsos{fingerprintN(15): {Positivos: 99}}
	m := armarCanales(t, Opciones{Votos: votos, VotosActivar: true, VotosAlfa: 0.2}, consecutivos(20), nil)
	result := buscarCanales(t, m, 20)
	got := orden(result)
	if got[0] != 1 {
		t.Fatalf("99 votos no deben desplazar al líder (RRF 10/61 vs 10/(60+rank)): %v", got)
	}
	// el caso sí puede moverse un poco hacia arriba (de índice 14 a ~11),
	// pero nunca hasta el primer lugar.
	if pos := indexDe(got, 15); pos <= 0 || pos > 13 {
		t.Fatalf("posición del caso votado fuera de lo esperado: %d en %v", pos, got)
	}
}

// Con menos de 3 votos (MinVotosAjuste) no hay ajuste.
func TestVotosMinimo(t *testing.T) {
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}, {ID: 2, Fingerprint: fingerprintN(2)}}
	for _, muchos := range []VotosCaso{{Positivos: 1}, {Positivos: 2}, {Negativos: 2}} {
		votados := votosFalsos{fingerprintN(2): muchos}
		m := armarCanales(t, Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
			Votos: votados, VotosActivar: true, VotosAlfa: 0.5}, casos, nil)
		if !reflect.DeepEqual(orden(buscarCanales(t, m, 2)), []int64{1, 2}) {
			t.Fatalf("menos de 3 votos no debe reordenar (%+v)", muchos)
		}
	}
	// con 5 positivos sí reordena (con alfa 0.5 el factor llega casi a 1.18)
	m := armarCanales(t, Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
		Votos: votosFalsos{fingerprintN(2): {Positivos: 5}}, VotosActivar: true, VotosAlfa: 0.5}, casos, nil)
	if !reflect.DeepEqual(orden(buscarCanales(t, m, 2)), []int64{2, 1}) {
		t.Fatal("con 5 positivos el empate definido por votos sí debe reordenar")
	}
}

// Con votos.db ausente, bloqueada o corrupta (el proveedor falla), la búsqueda
// sigue y responde sin el ajuste, tal como la API devuelve 200.
func TestVotosFallan(t *testing.T) {
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}, {ID: 2, Fingerprint: fingerprintN(2)}, {ID: 3, Fingerprint: fingerprintN(3)}}
	m := armarCanales(t, Opciones{Votos: votosFallan{}, VotosActivar: true, VotosAlfa: 0.2}, casos, nil)
	result := buscarCanales(t, m, 3)
	if !reflect.DeepEqual(orden(result), []int64{1, 2, 3}) {
		t.Fatalf("la falla del proveedor no debe cambiar el orden: %v", orden(result))
	}
	estado := result.Canales["votos"]
	if estado.Usado || !strings.Contains(estado.Motivo, "votos no disponibles") {
		t.Fatalf("estado del canal votos incorrecto: %+v", estado)
	}
}

// α fuera de rango cae al valor por defecto y queda registrado en el log.
func TestAlfaFueraDeRango(t *testing.T) {
	bufo := &bytes.Buffer{}
	registrador := slog.New(slog.NewJSONHandler(bufo, nil))
	for _, enclosing := range []struct {
		raw    string
		alfa   float64
		alerta string
	}{
		{"-1", AlfaPorDefecto, "fuera de rango"},
		{"0.9", AlfaPorDefecto, "fuera de rango"},
		{"banana", AlfaPorDefecto, "inválido"},
		{"0.1", 0.1, ""},
	} {
		bufo.Reset()
		t.Setenv("CASTOR_VOTOS_RANKING", "1")
		t.Setenv("CASTOR_VOTOS_ALFA", enclosing.raw)
		activa, alfa := VotosRankingEntorno(registrador)
		if !activa {
			t.Fatalf("alfa %q con la variable en 1 debería activar el ajuste", enclosing.raw)
		}
		if alfa != enclosing.alfa {
			t.Fatalf("alfa %q: got %g want %g", enclosing.raw, alfa, enclosing.alfa)
		}
		if enclosing.alerta != "" && !strings.Contains(bufo.String(), enclosing.alerta) {
			t.Fatalf("falta el aviso en el log con alfa %q: %s", enclosing.raw, bufo.String())
		}
	}
	// sin las variables: apagado y alfa por defecto.
	os.Unsetenv("CASTOR_VOTOS_RANKING")
	os.Unsetenv("CASTOR_VOTOS_ALFA")
	activa, alfa := VotosRankingEntorno(registrador)
	if activa || alfa != AlfaPorDefecto {
		t.Fatalf("entorno vacío debe dejar el ajuste apagado con alfa por defecto: %v %g", activa, alfa)
	}
	// y Nuevo también normaliza alfa directo en Opciones (defensa en profundidad)
	if got := Nuevo(nil, nil, Opciones{VotosActivar: true, VotosAlfa: 7}).opt.VotosAlfa; got != AlfaPorDefecto {
		t.Fatalf("Nuevo no cae al alfa por defecto: %g", got)
	}
}

// Mutación «quitar el suavizado»: con 3 positivos y 0 negativos el factor debe
// ser exactamente 1 + α·((3+1)/(3+2) − 0.5) = 1.06, no el 1.1 del puntaje sin
// suavizar (positivos/total = 3/3 → factor 1 + 0.2·0.5).
func TestVotosFactorExactoSuavizado(t *testing.T) {
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}}
	opt := Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
		Votos: votosFalsos{fingerprintN(1): {Positivos: 3}}, VotosActivar: true, VotosAlfa: 0.2}
	result := buscarCanales(t, armarCanales(t, opt, casos, nil), 5)
	// RRF con un solo canal de peso 1 y rank 1: score = 1/61.
	base := 1.0 / 61.0
	deseado := base * (1 + 0.2*(4.0/5.0-0.5))
	sinSuavizar := base * (1 + 0.2*0.5)
	if got := result.Casos[0].Score; math.Abs(got-deseado) > 1e-12 {
		t.Fatalf("factor exacto (suavizado): got %g want %g", got, deseado)
	}
	if math.Abs(result.Casos[0].Score-sinSuavizar) < 5e-4 {
		t.Fatalf("el puntaje coincide con la mutación sin suavizar: %g", result.Casos[0].Score)
	}
}

// Con el reranker activo, dos casos con el mismo puntaje del reranker: el que
// tiene más votos positivos queda primero (antes el ajuste se lo llevaba el
// reordenado del reranker y los votos no hacían nada).
func TestVotosRerankerEmpate(t *testing.T) {
	iguales := rankerFunc(func(context.Context, string, []string) ([]float64, error) {
		return []float64{0, 0}, nil
	})
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}, {ID: 2, Fingerprint: fingerprintN(2)}}
	opt := Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
		Reranker: iguales, VotosActivar: true, VotosAlfa: 0.2}
	if !reflect.DeepEqual(orden(buscarCanales(t, armarCanales(t, opt, casos, nil), 2)), []int64{1, 2}) {
		t.Fatal("sin votos, el empate del reranker queda como lo deja RRF (ID asc)")
	}
	opt.Votos = votosFalsos{fingerprintN(2): {Positivos: 10}}
	if !reflect.DeepEqual(orden(buscarCanales(t, armarCanales(t, opt, casos, nil), 2)), []int64{2, 1}) {
		t.Fatal("con el reranker y 10 positivos, el votado debe ganar el empate")
	}
	if got := buscarCanales(t, armarCanales(t, opt, casos, nil), 2).Canales["votos"]; got.Motivo != "ajuste por votos (reranker)" || !got.Usado {
		t.Fatalf("estado del canal votos con reranker: %+v", got)
	}
}

// Con el reranker activo, un caso sin votos con puntaje del reranker mucho
// mayor (incluido un logit negativo en el votado) sigue primero.
func TestVotosRerankerLiderSinVotos(t *testing.T) {
	ranker := rankerFunc(func(_ context.Context, _ string, docs []string) ([]float64, error) {
		return []float64{2, -2}, nil // logits con signo: prueba la sigmoidal
	})
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}, {ID: 2, Fingerprint: fingerprintN(2)}}
	opt := Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
		Reranker: ranker, Votos: votosFalsos{fingerprintN(2): {Positivos: 99}}, VotosActivar: true, VotosAlfa: 0.2}
	result := buscarCanales(t, armarCanales(t, opt, casos, nil), 2)
	if !reflect.DeepEqual(orden(result), []int64{1, 2}) {
		t.Fatalf("99 votos no deben pasar al votado sobre un líder mucho mejor en el reranker: %v", orden(result))
	}
	// factor máximo con 99 positivos = 1 + 0.2·((100/102) − 0.5) ≈ 1.098; el
	// votado sube su p de 0.119 a ~0.131, sigue muy por debajo del líder.
	if got := result.Casos[1].Score; got > 0.5 {
		t.Fatalf("el puntaje del votado no quedara por debajo del líder: %g", got)
	}
}

// El ajuste se aplica UNA vez: el puntaje final del caso con votos es
// logit(sig(0)·factor) tras la primera aplicación, no tras una segunda.
func TestVotosRerankerNoDobleAjuste(t *testing.T) {
	iguales := rankerFunc(func(context.Context, string, []string) ([]float64, error) {
		return []float64{0, 0}, nil
	})
	casos := []Caso{{ID: 1, Fingerprint: fingerprintN(1)}, {ID: 2, Fingerprint: fingerprintN(2)}}
	opt := Opciones{Pesos: map[string]float64{"exacto": 1, "lexico": 1, "semantico": 1},
		Reranker: iguales, Votos: votosFalsos{fingerprintN(1): {Positivos: 3}}, VotosActivar: true, VotosAlfa: 0.2}
	result := buscarCanales(t, armarCanales(t, opt, casos, nil), 2)
	deseado := math.Log((1.06 / 2) / (1 - 1.06/2)) // una aplicación: sig(0)=0.5 × 1.06
	duplicado := math.Log(0.53 * 1.06 / (1 - 0.53*1.06))
	got := -1.0
	for _, c := range result.Casos {
		if c.ID == 1 {
			got = c.Score
		}
	}
	if math.Abs(got-deseado) > 1e-12 {
		t.Fatalf("ajuste simple: got %g want %g", got, deseado)
	}
	if math.Abs(got-duplicado) < 1e-6 {
		t.Fatalf("el puntaje parece doblemente ajustado: %g", got)
	}
	baseRRF := 1.0 / 62.0 // el caso 2 fue rank 2 en el canal exacto (peso 1, RRFK 60)
	if got2 := result.Casos[1].Score; math.Abs(got2-baseRRF) > 1e-12 {
		t.Fatalf("el caso sin votos debe conservar el puntaje RRF: %g", got2)
	}
}
