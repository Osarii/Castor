package benchmark

import (
	"database/sql"
	"fmt"
	"io"
	"math/rand"
	"regexp"

	"gopkg.in/yaml.v3"
)

var pastedPath = regexp.MustCompile(`(?i)(?:[A-Z]:\\[^\\\s]+(?:\\[^\\\s]+)*|(?:/[A-Za-z0-9._~+-]+){2,})`)
var pastedLine = regexp.MustCompile(`:\d+(?::\d+)?\b|\b\d+:\d+\b`)
var pastedHex = regexp.MustCompile(`(?i)\b0x[0-9a-f]+\b`)
var pastedName = regexp.MustCompile(`'[^']*_[^']*'|"[^"]*_[^"]*"`)

func ConsultasPegadas(db *sql.DB, seed int64, count int) ([]Consulta, error) {
	rows, err := db.Query(`SELECT fingerprint, example_sanitized FROM casos WHERE example_sanitized <> '' ORDER BY id`)
	if err != nil {
		return nil, err
	}
	type example struct{ fingerprint, text string }
	var eligible []example
	for rows.Next() {
		var e example
		if err := rows.Scan(&e.fingerprint, &e.text); err != nil {
			rows.Close()
			return nil, err
		}
		if pastedPath.MatchString(e.text) || pastedLine.MatchString(e.text) || pastedHex.MatchString(e.text) {
			eligible = append(eligible, e)
		}
	}
	if err := rows.Close(); err != nil {
		return nil, err
	}
	if err := rows.Err(); err != nil {
		return nil, err
	}
	if count < 1 || len(eligible) < count {
		return nil, fmt.Errorf("hay %d ejemplos con rutas/líneas/hex; se solicitaron %d", len(eligible), count)
	}
	rng := rand.New(rand.NewSource(seed))
	rng.Shuffle(len(eligible), func(i, j int) { eligible[i], eligible[j] = eligible[j], eligible[i] })
	queries := make([]Consulta, count)
	for i, e := range eligible[:count] {
		queries[i] = Consulta{N: i + 1, Texto: mutatePastedExample(e.text, i+1), Idioma: "en", Tipo: "pegada", Esperado: e.fingerprint, Origen: "generada"}
	}
	return queries, nil
}

func mutatePastedExample(text string, n int) string {
	replacer := func(pattern *regexp.Regexp, replacement string) { text = pattern.ReplaceAllString(text, replacement) }
	replacer(pastedPath, fmt.Sprintf("/tmp/b10-case-%03d/src/changed.go", n))
	replacer(pastedLine, fmt.Sprintf(":%d:%d", 7000+n, 80+n))
	replacer(pastedHex, fmt.Sprintf("0xdead%04x", n))
	replacer(pastedName, fmt.Sprintf("'b10_user_%03d'", n))
	return text
}

func EscribirConsultas(w io.Writer, queries []Consulta) error {
	return yaml.NewEncoder(w).Encode(struct {
		Consultas []Consulta `yaml:"consultas"`
	}{queries})
}
