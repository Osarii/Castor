package search

import (
	"context"
	"fmt"
)

// relaciones uses two batched queries regardless of the number of selected cases.
func (m *Motor) relaciones(ctx context.Context, cases []Caso) error {
	index := make(map[string]int, len(cases))
	args := make([]any, len(cases))
	for i, c := range cases {
		index[c.Fingerprint] = i
		args[i] = c.Fingerprint
	}
	rows, err := m.db.QueryContext(ctx, `SELECT rid,id,fingerprint,COALESCE(summary_sanitized,''),COALESCE(modules,''),
		COALESCE(run_id,''),COALESCE(confirmations,0),COALESCE(failures,0),COALESCE(origin,''),
		COALESCE(locally_reviewed,0),COALESCE(verified_by_runtime,0),COALESCE(created_at,''),COALESCE(updated_at,'')
		FROM soluciones WHERE fingerprint IN (`+placeholders(len(args))+`) ORDER BY
		(COALESCE(confirmations,0)-COALESCE(failures,0)) DESC,rid ASC`, args...)
	if err != nil {
		return fmt.Errorf("cargar soluciones: %w", err)
	}
	for rows.Next() {
		var s Solucion
		if err = rows.Scan(&s.RID, &s.ID, &s.Fingerprint, &s.Summary, &s.Modules, &s.RunID, &s.Confirmations, &s.Failures, &s.Origin, &s.LocallyReviewed, &s.VerifiedByRuntime, &s.CreatedAt, &s.UpdatedAt); err != nil {
			rows.Close()
			return err
		}
		i := index[s.Fingerprint]
		cases[i].Soluciones = append(cases[i].Soluciones, s)
	}
	err = rows.Err()
	rows.Close()
	if err != nil {
		return err
	}
	rows, err = m.db.QueryContext(ctx, `SELECT id,fingerprint,COALESCE(url,''),COALESCE(title,''),COALESCE(excerpt,''),
		COALESCE(source_type,''),COALESCE(retrieved_at,''),COALESCE(verified,0)
		FROM fuentes WHERE fingerprint IN (`+placeholders(len(args))+`) ORDER BY id`, args...)
	if err != nil {
		return fmt.Errorf("cargar fuentes: %w", err)
	}
	defer rows.Close()
	for rows.Next() {
		var f Fuente
		if err = rows.Scan(&f.ID, &f.Fingerprint, &f.URL, &f.Title, &f.Excerpt, &f.SourceType, &f.RetrievedAt, &f.Verified); err != nil {
			return err
		}
		i := index[f.Fingerprint]
		cases[i].Fuentes = append(cases[i].Fuentes, f)
	}
	return rows.Err()
}
