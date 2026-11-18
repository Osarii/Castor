package search

import (
	"context"
	"database/sql"
	"embed"
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"regexp"
	"sort"
	"strings"
	"unicode"
	"unicode/utf8"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	"orchestor/buscador/internal/modelos"
)

const caseFields = "c.id,c.fingerprint,COALESCE(c.tool,''),COALESCE(c.error_class,''),COALESCE(c.error_code,''),COALESCE(c.message_normalized,''),COALESCE(c.example_sanitized,'')"

var codeToken = regexp.MustCompile(`[A-Za-z0-9_.-]+`)
var unixPath = regexp.MustCompile(`(/[A-Za-z0-9._~+-]+){2,}`)
var windowsPath = regexp.MustCompile(`(?i)[A-Z]:\\([^\\\s]+\\)*[^\\\s]+`)
var lineColumn = regexp.MustCompile(`:\d+(?::\d+)?\b`)
var standaloneLineColumn = regexp.MustCompile(`\b\d+:\d+\b`)
var hexAddress = regexp.MustCompile(`(?i)\b0x[0-9a-f]+\b`)
var uuid = regexp.MustCompile(`(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b`)
var quotedSingle = regexp.MustCompile(`'([^']+)'`)
var quotedDouble = regexp.MustCompile(`"([^"]+)"`)
var port = regexp.MustCompile(`:\d{2,5}\b`)

//go:embed sinonimos.json
var synonymFile embed.FS

var synonyms = func() map[string][]string {
	var out map[string][]string
	data, err := synonymFile.ReadFile("sinonimos.json")
	if err != nil || json.Unmarshal(data, &out) != nil {
		panic("invalid embedded sinonimos.json")
	}
	return out
}()

func normalizarConsulta(text string) string {
	text = windowsPath.ReplaceAllString(text, " ")
	text = unixPath.ReplaceAllString(text, " ")
	text = hexAddress.ReplaceAllString(text, " ")
	text = uuid.ReplaceAllString(text, " ")
	text = standaloneLineColumn.ReplaceAllString(text, " ")
	text = lineColumn.ReplaceAllString(text, " ")
	text = port.ReplaceAllString(text, " ")
	stripIdentifier := func(value string) string {
		inner := value[1 : len(value)-1]
		if strings.ContainsAny(inner, "_./\\") {
			return " "
		}
		return value
	}
	text = quotedSingle.ReplaceAllStringFunc(text, stripIdentifier)
	return quotedDouble.ReplaceAllStringFunc(text, stripIdentifier)
}

func codes(text string) []string {
	tokens := []string{}
	seen := map[string]bool{}
	for _, token := range codeToken.FindAllString(text, -1) {
		if len(token) < 3 || len(token) > 64 {
			continue
		}
		eligible := false
		for _, r := range token {
			if unicode.IsUpper(r) || unicode.IsDigit(r) {
				eligible = true
				break
			}
		}
		token = strings.ToLower(token)
		if eligible && !seen[token] {
			tokens = append(tokens, token)
			seen[token] = true
			if len(tokens) == 20 {
				break
			}
		}
	}
	return tokens
}
func matchText(text string) string {
	words := strings.FieldsFunc(text, func(r rune) bool { return !unicode.IsLetter(r) && !unicode.IsDigit(r) })
	terms := []string{}
	for _, word := range words {
		if utf8.RuneCountInString(word) < 2 {
			continue
		}
		terms = append(terms, `"`+strings.ReplaceAll(word, `"`, `""`)+`"`)
		if len(terms) == 32 {
			break
		}
	}
	return strings.Join(terms, " OR ")
}
func placeholders(n int) string { return strings.TrimSuffix(strings.Repeat("?,", n), ",") }

func readCases(ctx context.Context, conn *sql.Conn, query string, limit int, args ...any) ([]Caso, error) {
	rows, err := conn.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	result := []Caso{}
	seen := map[int64]bool{}
	for rows.Next() {
		var c Caso
		if err := rows.Scan(&c.ID, &c.Fingerprint, &c.Tool, &c.ErrorClass, &c.ErrorCode, &c.Mensaje, &c.Ejemplo); err != nil {
			return nil, err
		}
		if !seen[c.ID] {
			result = append(result, c)
			seen[c.ID] = true
		}
		if len(result) >= limit {
			break
		}
	}
	return result, rows.Err()
}

func distanciaACoseno(d float64) float64 {
	if d <= 0 {
		return 1.0
	}
	sim := 1.0 - (d*d)/2.0
	if sim > 1.0 {
		return 1.0
	}
	if sim < -1.0 {
		return -1.0
	}
	return sim
}

func readSemanticCases(ctx context.Context, conn *sql.Conn, query string, limit int, args ...any) ([]Caso, *float64, error) {
	rows, err := conn.QueryContext(ctx, query, args...)
	if err != nil {
		return nil, nil, err
	}
	defer rows.Close()
	result := []Caso{}
	seen := map[int64]bool{}
	var top1Cosine *float64
	for rows.Next() {
		var c Caso
		var distance float64
		if err := rows.Scan(&c.ID, &c.Fingerprint, &c.Tool, &c.ErrorClass, &c.ErrorCode, &c.Mensaje, &c.Ejemplo, &distance); err != nil {
			return nil, nil, err
		}
		if !seen[c.ID] {
			cos := distanciaACoseno(distance)
			c.Similitud = &cos
			if top1Cosine == nil {
				top1Val := cos
				top1Cosine = &top1Val
			}
			result = append(result, c)
			seen[c.ID] = true
		}
		if len(result) >= limit {
			break
		}
	}
	return result, top1Cosine, rows.Err()
}

func (m *Motor) exacto(ctx context.Context, conn *sql.Conn, text string) (salidaCanal, error) {
	tokens := codes(text)
	if len(tokens) == 0 {
		return salidaCanal{estado: EstadoCanal{Motivo: "sin códigos en la consulta"}}, nil
	}
	params := make([]any, 0, len(tokens)*2+1)
	for twice := 0; twice < 2; twice++ {
		for _, token := range tokens {
			params = append(params, token)
		}
	}
	params = append(params, m.opt.CandidatosPorCanal)
	query := "SELECT " + caseFields + " FROM casos c WHERE lower(c.error_code) IN (" + placeholders(len(tokens)) + ") OR lower(c.fingerprint) IN (" + placeholders(len(tokens)) + ") ORDER BY c.id LIMIT ?"
	cases, err := readCases(ctx, conn, query, m.opt.CandidatosPorCanal, params...)
	return salidaCanal{casos: cases, estado: EstadoCanal{Usado: true}}, err
}

func (m *Motor) lexico(ctx context.Context, conn *sql.Conn, text string) (salidaCanal, error) {
	if m.opt.LexicoNormalizar {
		text = normalizarConsulta(text)
	}
	queryText := text
	if m.opt.StopWords {
		text = sinStopWords(text)
	}
	match := matchText(text)
	if match == "" {
		return salidaCanal{estado: EstadoCanal{Motivo: "sin palabras en la consulta"}}, nil
	}
	passes := []string{}
	var expandedAnd, expandedOr string
	if m.opt.LexicoPrefijos || m.opt.LexicoSinonimos {
		expandedAnd, expandedOr = matchConExpansion(queryText, m.opt.LexicoPrefijos, m.opt.LexicoSinonimos, m.opt.StopWords)
		if m.opt.LexicoExpansionAnd && expandedAnd != "" {
			passes = append(passes, expandedAnd)
		}
	}
	if m.opt.LexicoAndPrimero {
		passes = append(passes, strings.ReplaceAll(match, " OR ", " AND "))
	}
	if expandedOr != "" {
		passes = append(passes, expandedOr)
	} else {
		passes = append(passes, match)
	}
	cases := []Caso{}
	seen := map[int64]bool{}
	for _, pass := range passes {
		ordered, err := m.lexicalPass(ctx, conn, pass)
		if err != nil {
			return salidaCanal{}, err
		}
		for _, c := range ordered {
			if !seen[c.ID] {
				cases = append(cases, c)
				seen[c.ID] = true
			}
			if len(cases) == m.opt.CandidatosPorCanal {
				break
			}
		}
		if len(cases) == m.opt.CandidatosPorCanal {
			break
		}
	}
	return salidaCanal{casos: cases, estado: EstadoCanal{Usado: true}}, nil
}
func matchConExpansion(text string, prefixes, withSynonyms, skipStopWords bool) (string, string) {
	words := strings.FieldsFunc(text, func(r rune) bool { return !unicode.IsLetter(r) && !unicode.IsDigit(r) })
	phrases := [][]string{}
	if withSynonyms {
		for phrase := range synonyms {
			if strings.ContainsRune(phrase, ' ') {
				phrases = append(phrases, strings.Fields(phrase))
			}
		}
		sort.Slice(phrases, func(i, j int) bool { return len(phrases[i]) > len(phrases[j]) })
	}
	groups := []string{}
	termsForOr := []string{}
	for i := 0; i < len(words); i++ {
		word := words[i]
		if withSynonyms {
			matched := false
			for _, phrase := range phrases {
				if i+len(phrase) > len(words) {
					continue
				}
				ok := true
				for j, part := range phrase {
					if !strings.EqualFold(words[i+j], part) {
						ok = false
						break
					}
				}
				if !ok {
					continue
				}
				terms := []string{}
				for _, original := range words[i : i+len(phrase)] {
					if !skipStopWords || !palabrasVacias[strings.ToLower(original)] {
						terms = append(terms, `"`+original+`"`)
					}
				}
				for _, synonym := range synonyms[strings.Join(phrase, " ")] {
					for _, alias := range strings.Fields(synonym) {
						terms = append(terms, `"`+alias+`"`)
					}
				}
				if len(terms) > 0 {
					groups = append(groups, "("+strings.Join(terms, " OR ")+")")
					termsForOr = append(termsForOr, terms...)
				}
				i += len(phrase) - 1
				matched = true
				break
			}
			if matched {
				continue
			}
		}
		if utf8.RuneCountInString(word) < 2 {
			continue
		}
		if skipStopWords && palabrasVacias[strings.ToLower(word)] {
			continue
		}
		terms := []string{`"` + word + `"`}
		if prefixes && utf8.RuneCountInString(word) >= 6 {
			terms = append(terms, `"`+word+`"*`)
		}
		if withSynonyms {
			for _, synonym := range synonyms[strings.ToLower(word)] {
				for _, alias := range strings.Fields(synonym) {
					terms = append(terms, `"`+alias+`"`)
				}
			}
		}
		groups = append(groups, "("+strings.Join(terms, " OR ")+")")
		termsForOr = append(termsForOr, terms...)
		if len(groups) == 32 {
			break
		}
	}
	return strings.Join(groups, " AND "), strings.Join(termsForOr, " OR ")
}

func (m *Motor) lexicalPass(ctx context.Context, conn *sql.Conn, match string) ([]Caso, error) {
	order := "bm25(casos_fts)"
	if m.opt.LexicoPesos {
		order = "bm25(casos_fts,5,0.2,2,0.2,1)"
	}
	cases, err := readCases(ctx, conn, "SELECT "+caseFields+" FROM casos_fts JOIN casos c ON c.id=casos_fts.rowid WHERE casos_fts MATCH ? ORDER BY "+order+",c.id LIMIT ?", m.opt.CandidatosPorCanal, match, m.opt.CandidatosPorCanal)
	if err != nil {
		return nil, err
	}
	var solutions []Caso
	if m.opt.LexicoSoluciones == nil || *m.opt.LexicoSoluciones {
		solutions, err = readCases(ctx, conn, "SELECT "+caseFields+" FROM soluciones_fts JOIN soluciones s ON s.rid=soluciones_fts.rowid JOIN casos c ON c.fingerprint=s.fingerprint WHERE soluciones_fts MATCH ? ORDER BY bm25(soluciones_fts),c.id,s.rid LIMIT ?", m.opt.CandidatosPorCanal, match, m.opt.CandidatosPorCanal*4)
		if err != nil {
			return nil, err
		}
	}
	// Cada lista BM25 aporta su mejor posición; se conserva el desempate histórico por id.
	type ranked struct {
		doc  Caso
		rank int
	}
	best := map[int64]ranked{}
	for _, list := range [][]Caso{cases, solutions} {
		for i, c := range list {
			old, exists := best[c.ID]
			if !exists || i+1 < old.rank {
				best[c.ID] = ranked{c, i + 1}
			}
		}
	}
	merged := make([]ranked, 0, len(best))
	for _, c := range best {
		merged = append(merged, c)
	}
	sort.Slice(merged, func(i, j int) bool {
		if merged[i].rank != merged[j].rank {
			return merged[i].rank < merged[j].rank
		}
		return merged[i].doc.ID < merged[j].doc.ID
	})
	cases = []Caso{}
	for _, c := range merged {
		cases = append(cases, c.doc)
	}
	return cases, nil
}

func (m *Motor) semantico(ctx context.Context, conn *sql.Conn, text string) (salidaCanal, error) {
	if m.emb == nil {
		return salidaCanal{estado: EstadoCanal{Motivo: "sin embedder"}}, nil
	}
	perfil, ok := modelos.Obtener(m.opt.Modelo)
	if !ok {
		return salidaCanal{estado: EstadoCanal{Motivo: "perfil de embeddings desconocido"}}, nil
	}
	vector, err := m.emb.EmbedQuery(ctx, text)
	if err != nil {
		motivo := "error del embedder"
		if errors.Is(err, context.DeadlineExceeded) {
			motivo = "timeout"
		}
		return salidaCanal{estado: EstadoCanal{Motivo: motivo}}, nil
	}
	nonzero := false
	if len(vector) != perfil.Dimension {
		return salidaCanal{estado: EstadoCanal{Motivo: "vector de consulta inválido"}}, nil
	}
	for _, n := range vector {
		if math.IsNaN(float64(n)) || math.IsInf(float64(n), 0) {
			return salidaCanal{estado: EstadoCanal{Motivo: "vector de consulta inválido"}}, nil
		}
		nonzero = nonzero || n != 0
	}
	if !nonzero {
		return salidaCanal{estado: EstadoCanal{Motivo: "vector de consulta inválido"}}, nil
	}
	var total, vectors, covered, other int
	err = conn.QueryRowContext(ctx, `SELECT (SELECT count(*) FROM casos),(SELECT count(*) FROM `+perfil.Tabla+`),
 (SELECT count(*) FROM embeddings_meta m JOIN `+perfil.Tabla+` v ON v.rowid=m.caso_id JOIN casos c ON c.id=m.caso_id WHERE m.modelo=? AND m.dimension=?),
 (SELECT count(*) FROM embeddings_meta WHERE modelo<>? AND dimension=?)`, m.opt.Modelo, perfil.Dimension, m.opt.Modelo, perfil.Dimension).Scan(&total, &vectors, &covered, &other)
	if err != nil {
		return salidaCanal{}, err
	}
	state := EstadoCanal{Usado: true}
	reasons := []string{}
	if vectors == 0 {
		reasons = append(reasons, perfil.Tabla+" vacía")
	}
	if other > 0 {
		reasons = append(reasons, "modelo distinto de "+m.opt.Modelo)
	}
	if covered < total || vectors < total {
		reasons = append(reasons, fmt.Sprintf("cobertura %d/%d", covered, total))
	}
	state.Motivo = strings.Join(reasons, "; ")
	if vectors == 0 {
		return salidaCanal{estado: state}, nil
	}
	blob, err := vec.SerializeFloat32(vector)
	if err != nil {
		return salidaCanal{estado: EstadoCanal{Motivo: "vector de consulta inválido"}}, nil
	}
	cases, top1Cosine, err := readSemanticCases(ctx, conn, "SELECT "+caseFields+`,nearest.distance FROM
		(SELECT rowid,distance FROM `+perfil.Tabla+` WHERE embedding MATCH ? AND k=?) AS nearest
		JOIN casos c ON c.id=nearest.rowid ORDER BY nearest.distance,c.id`, m.opt.CandidatosPorCanal, blob, m.opt.CandidatosPorCanal)
	return salidaCanal{casos: cases, estado: state, similitudTop1: top1Cosine}, err
}
