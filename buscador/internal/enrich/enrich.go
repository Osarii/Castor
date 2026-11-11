package enrich

import (
	"bufio"
	"context"
	"database/sql"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"sort"
	"strings"

	localdb "orchestor/buscador/internal/db"
)

const separador = " | ES: "

type Stats struct {
	Enriquecidos    int      `json:"enriquecidos"`
	SinDescripcion  int      `json:"sin_descripcion"`
	Desconocidos    []string `json:"fingerprints_desconocidos"`
	LineasInvalidas int      `json:"lineas_invalidas"`
}
type descripcion struct {
	Fingerprint string `json:"fingerprint"`
	ES          string `json:"es"`
	Modelo      string `json:"modelo"`
}

func Run(ctx context.Context, path, jsonl string) (Stats, error) {
	stats := Stats{Desconocidos: []string{}}
	file, err := os.Open(jsonl)
	if err != nil {
		return stats, fmt.Errorf("abrir descripciones: %w", err)
	}
	defer file.Close()
	descriptions := map[string]string{}
	reader := bufio.NewReader(file)
	for {
		if err := ctx.Err(); err != nil {
			return stats, err
		}
		line, err := reader.ReadBytes('\n')
		if err != nil && err != io.EOF {
			return stats, fmt.Errorf("leer descripciones: %w", err)
		}
		if len(line) > 0 {
			var d descripcion
			if json.Unmarshal(line, &d) != nil || strings.TrimSpace(d.Fingerprint) == "" || strings.TrimSpace(d.ES) == "" {
				stats.LineasInvalidas++
			} else {
				descriptions[d.Fingerprint] = d.ES
			}
		}
		if err == io.EOF {
			break
		}
	}
	if _, err := os.Stat(path); err != nil {
		return stats, fmt.Errorf("la base local debe existir: %w", err)
	}
	db, err := localdb.Abrir(path)
	if err != nil {
		return stats, err
	}
	defer db.Close()
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return stats, err
	}
	defer tx.Rollback()
	rows, err := tx.QueryContext(ctx, "SELECT id,fingerprint,embedding_text FROM casos ORDER BY id")
	if err != nil {
		return stats, err
	}
	type cambio struct {
		id   int64
		text string
	}
	changes := []cambio{}
	known := map[string]bool{}
	enriched, missing := 0, 0
	for rows.Next() {
		var id int64
		var fp string
		var old sql.NullString
		if err := rows.Scan(&id, &fp, &old); err != nil {
			rows.Close()
			return stats, err
		}
		es, ok := descriptions[fp]
		if !ok {
			missing++
			continue
		}
		known[fp] = true
		enriched++
		original, _, _ := strings.Cut(old.String, separador)
		text := original + separador + es
		if text != old.String || !old.Valid {
			changes = append(changes, cambio{id, text})
		}
	}
	err = rows.Err()
	rows.Close()
	if err != nil {
		return stats, err
	}
	for _, c := range changes {
		if _, err := tx.ExecContext(ctx, "UPDATE casos SET embedding_text=? WHERE id=?", c.text, c.id); err != nil {
			return stats, fmt.Errorf("enriquecer casos: %w", err)
		}
	}
	if err := tx.Commit(); err != nil {
		return stats, err
	}
	stats.Enriquecidos, stats.SinDescripcion = enriched, missing
	for fp := range descriptions {
		if !known[fp] {
			stats.Desconocidos = append(stats.Desconocidos, fp)
		}
	}
	sort.Strings(stats.Desconocidos)
	return stats, nil
}
