package benchmark

import (
	"fmt"
	"strings"

	"orchestor/buscador/internal/search"
)

type Config struct {
	Nombre, Descripcion string
	Opciones            search.Opciones
	Rerank              bool
}

func Configuraciones(selection string) ([]Config, error) {
	names := []string{"base", "stop", "stop_and", "stop_and_sinsol", "pesos_10_1_1", "pesos_10_1_2", "bge", "bge_pesos_10_1_2", "stop_and_rerank", "bge_rerank", "lex_norm", "lex_pesos", "lex_prefijos", "lex_sinonimos", "lex_v2", "lex_exp_or", "lex_exp_andor"}
	descriptions := []string{"Ranking original 10/2/1", "Stopwords", "Stopwords + léxico AND primero", "Stopwords + AND, sin soluciones", "Stopwords + AND, pesos 10/1/1", "Stopwords + AND, pesos 10/1/2", "Stopwords + AND, bge-m3", "bge-m3, pesos 10/1/2", "Stopwords + AND + reranker", "bge-m3 + reranker", "stop_and + normalización de consulta", "stop_and + pesos BM25 por columna", "stop_and + prefijos largos en OR", "stop_and + sinónimos en OR", "stop_and + todas las opciones léxicas", "prefijos y sinónimos solo en OR", "prefijos y sinónimos en AND y OR"}
	if selection == "todas" {
		selection = strings.Join(names[:10], ",")
	}
	configs := []Config{}
	seen := map[string]bool{}
	for _, name := range strings.Split(selection, ",") {
		name = strings.TrimSpace(name)
		index := -1
		for i, n := range names {
			if name == n {
				index = i
				break
			}
		}
		if index < 0 || seen[name] {
			return nil, fmt.Errorf("configuración inválida o repetida: %s", name)
		}
		seen[name] = true
		opt := search.Opciones{Modelo: "nomic-embed-text"}
		if name != "base" {
			opt.StopWords = true
		}
		if name != "base" && name != "stop" {
			opt.LexicoAndPrimero = true
		}
		if name == "stop_and_sinsol" {
			enabled := false
			opt.LexicoSoluciones = &enabled
		}
		if strings.Contains(name, "pesos_10_1_") {
			semantic := float64(1)
			if strings.HasSuffix(name, "2") {
				semantic = 2
			}
			opt.Pesos = map[string]float64{"exacto": 10, "lexico": 1, "semantico": semantic}
		}
		if name == "lex_norm" || name == "lex_v2" {
			opt.LexicoNormalizar = true
		}
		if (strings.Contains(name, "pesos") && strings.HasPrefix(name, "lex_")) || name == "lex_v2" {
			opt.LexicoPesos = true
		}
		if name == "lex_prefijos" || name == "lex_v2" || name == "lex_exp_or" || name == "lex_exp_andor" {
			opt.LexicoPrefijos = true
		}
		if name == "lex_sinonimos" || name == "lex_v2" || name == "lex_exp_or" || name == "lex_exp_andor" {
			opt.LexicoSinonimos = true
		}
		if name == "lex_v2" || name == "lex_exp_andor" {
			opt.LexicoExpansionAnd = true
		}
		if strings.HasPrefix(name, "bge") {
			opt.Modelo = "bge-m3"
		}
		configs = append(configs, Config{name, descriptions[index], opt, strings.HasSuffix(name, "rerank")})
	}
	return configs, nil
}
