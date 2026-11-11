package benchmark

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

func (r Reporte) Escribir(dir string) error {
	if err := os.MkdirAll(dir, 0755); err != nil {
		return err
	}
	data, err := json.MarshalIndent(r, "", "  ")
	if err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "resultados.json"), append(data, '\n'), 0644); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(dir, "REPORTE.md"), []byte(r.Markdown()), 0644)
}
func cell(s string) string { return strings.NewReplacer("|", "\\|", "\n", " ", "\r", " ").Replace(s) }
func (r Reporte) Markdown() string {
	var b strings.Builder
	fmt.Fprintf(&b, "# Benchmark de Castor\n\nFecha UTC: %s. Esquema %d; %d casos; %d consultas; k=%d.\n\n", r.GeneradoUTC, r.Base.Esquema, r.Base.Casos, r.ConsultasTotal, r.K)
	b.WriteString("Métricas como fracciones. MRR sobre los primeros 10; cada búsqueda pide al menos 10 resultados. Latencia de Buscar completa, sin incluir los sondeos de disponibilidad; percentiles de rango más cercano sobre todas las repeticiones.\n\n")
	configs := append([]ResultadoConfig(nil), r.Configuraciones...)
	sort.SliceStable(configs, func(i, j int) bool {
		a, c := configs[i].Metricas, configs[j].Metricas
		if a == nil {
			return false
		}
		if c == nil {
			return true
		}
		if a.Hit3 != c.Hit3 {
			return a.Hit3 > c.Hit3
		}
		return a.MRR10 > c.MRR10
	})
	b.WriteString("| Configuración | Estado | Hit@1 | Hit@3 | Hit@5 | MRR@10 | p50 ms | p95 ms |\n|---|---|---:|---:|---:|---:|---:|---:|\n")
	var best *ResultadoConfig
	for i, c := range configs {
		if c.Metricas == nil {
			fmt.Fprintf(&b, "| %s | omitida: %s | — | — | — | — | — | — |\n", cell(c.Nombre), cell(c.Motivo))
			continue
		}
		if best == nil {
			best = &configs[i]
		}
		m := c.Metricas
		fmt.Fprintf(&b, "| %s | ok | %.4f | %.4f | %.4f | %.4f | %.2f | %.2f |\n", c.Nombre, m.Hit1, m.Hit3, m.Hit5, m.MRR10, m.P50MS, m.P95MS)
	}
	for _, c := range configs {
		if c.Metricas == nil {
			continue
		}
		fmt.Fprintf(&b, "\n## Desglose: %s\n\n| Dimensión | Grupo | n | Hit@1 | Hit@3 | Hit@5 | MRR@10 |\n|---|---|---:|---:|---:|---:|---:|\n", c.Nombre)
		for _, group := range []struct {
			name   string
			values map[string]Grupo
		}{{"idioma", c.PorIdioma}, {"tipo", c.PorTipo}} {
			keys := []string{}
			for k := range group.values {
				keys = append(keys, k)
			}
			sort.Strings(keys)
			for _, k := range keys {
				g := group.values[k]
				fmt.Fprintf(&b, "| %s | %s | %d | %.4f | %.4f | %.4f | %.4f |\n", group.name, k, g.N, g.Hit1, g.Hit3, g.Hit5, g.MRR10)
			}
		}
	}
	if best != nil {
		fmt.Fprintf(&b, "\n## Cinco peores consultas: %s\n\n| n | Consulta | Rango (0 = ausente en top 10) |\n|---:|---|---:|\n", best.Nombre)
		worst := append([]Detalle(nil), best.Consultas...)
		sort.SliceStable(worst, func(i, j int) bool {
			a, c := worst[i].Rango, worst[j].Rango
			if a == 0 {
				a = 11
			}
			if c == 0 {
				c = 11
			}
			return a > c
		})
		for _, d := range worst[:min(5, len(worst))] {
			fmt.Fprintf(&b, "| %d | %s | %d |\n", d.N, cell(d.Consulta), d.Rango)
		}
	}
	return b.String()
}
