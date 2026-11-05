package embeddings

import (
	"context"
	"crypto/sha256"
	"database/sql"
	"fmt"
	"log/slog"
	"os"
	"time"

	vec "github.com/asg017/sqlite-vec-go-bindings/cgo"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/modelos"
	"orchestor/buscador/internal/ollama"
)

type Options struct {
	Path      string
	BatchSize int
	Limit     int
}

type Stats struct {
	Ready, Skipped, Failed, Total int
	Duration                      time.Duration
	Interrupted                   bool
}

type document struct {
	id         int64
	text, hash string
}

// Run observes cancellation between batches so an active batch can finish and commit.
func Run(ctx context.Context, client *ollama.Client, opt Options, logger *slog.Logger) (stats Stats, err error) {
	start := time.Now()
	defer func() {
		stats.Duration = time.Since(start)
		logger.Info("generación finalizada", "listos", stats.Ready, "omitidos", stats.Skipped,
			"fallidos", stats.Failed, "duracion_segundos", stats.Duration.Seconds(), "interrumpido", stats.Interrupted)
	}()
	if opt.BatchSize < 1 || opt.BatchSize > 256 || opt.Limit < 0 {
		return stats, fmt.Errorf("lote debe estar entre 1 y 256 y limite debe ser mayor o igual a 0")
	}
	if err = client.Ping(ctx); err != nil {
		return stats, err
	}
	if _, err = os.Stat(opt.Path); err != nil {
		return stats, fmt.Errorf("la base local debe existir: %w", err)
	}
	d, err := localdb.Abrir(opt.Path)
	if err != nil {
		return stats, err
	}
	defer d.Close()
	if _, err = d.Exec("PRAGMA foreign_keys=ON"); err != nil {
		return stats, err
	}
	pending, skipped, err := documents(d, client.Model())
	stats.Skipped = skipped
	if err != nil {
		return stats, err
	}
	if opt.Limit > 0 && len(pending) > opt.Limit {
		pending = pending[:opt.Limit]
	}
	stats.Total = len(pending)
	for offset, batchNumber := 0, 1; offset < len(pending); batchNumber++ {
		if ctx.Err() != nil {
			stats.Interrupted = true
			break
		}
		end := offset + opt.BatchSize
		if end > len(pending) {
			end = len(pending)
		}
		batch := pending[offset:end]
		texts := make([]string, len(batch))
		for i, doc := range batch {
			texts[i] = doc.text
		}
		batchStart := time.Now()
		vectors, batchErr := client.EmbedDocuments(context.WithoutCancel(ctx), texts)
		if batchErr == nil {
			batchErr = saveBatch(d, client.Model(), batch, vectors)
		}
		if batchErr != nil {
			stats.Failed = len(batch)
			err = fmt.Errorf("lote %d falló; %d casos listos: %w", batchNumber, stats.Ready, batchErr)
			break
		}
		stats.Ready += len(batch)
		logger.Info("lote completado", "numero", batchNumber, "casos_procesados", stats.Ready, "total", stats.Total,
			"casos_por_segundo", float64(len(batch))/time.Since(batchStart).Seconds())
		offset = end
	}
	stats.Interrupted = stats.Interrupted || ctx.Err() != nil
	if integrityErr := verify(d); integrityErr != nil {
		if err != nil {
			return stats, fmt.Errorf("%w; %v", err, integrityErr)
		}
		err = integrityErr
	}
	return stats, err
}

func documents(d *sql.DB, model string) ([]document, int, error) {
	rows, err := d.Query("SELECT c.id,c.embedding_text,m.modelo,m.texto_sha256 FROM casos c LEFT JOIN embeddings_meta m ON m.caso_id=c.id AND m.modelo=? ORDER BY c.id", model)
	if err != nil {
		return nil, 0, err
	}
	defer rows.Close()
	var pending []document
	skipped := 0
	for rows.Next() {
		var id int64
		var text, oldModel, oldHash sql.NullString
		if err := rows.Scan(&id, &text, &oldModel, &oldHash); err != nil {
			return nil, skipped, err
		}
		if !text.Valid || text.String == "" {
			skipped++
			continue
		}
		hash := fmt.Sprintf("%x", sha256.Sum256([]byte(text.String)))
		if !oldHash.Valid || oldHash.String != hash || oldModel.String != model {
			pending = append(pending, document{id: id, text: text.String, hash: hash})
		}
	}
	return pending, skipped, rows.Err()
}

func saveBatch(d *sql.DB, model string, docs []document, vectors [][]float32) error {
	perfil, ok := modelos.Obtener(model)
	if !ok {
		return fmt.Errorf("perfil de embeddings desconocido")
	}
	if len(docs) != len(vectors) {
		return fmt.Errorf("cantidad de vectores inválida")
	}
	tx, err := d.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	for i, doc := range docs {
		blob, err := vec.SerializeFloat32(vectors[i])
		if err != nil {
			return err
		}
		if _, err = tx.Exec("DELETE FROM "+perfil.Tabla+" WHERE rowid=?", doc.id); err != nil {
			return err
		}
		if _, err = tx.Exec("INSERT INTO "+perfil.Tabla+"(rowid,embedding) VALUES(?,?)", doc.id, blob); err != nil {
			return err
		}
		if _, err = tx.Exec(`INSERT INTO embeddings_meta(caso_id,modelo,texto_sha256,dimension,fecha_utc)
			VALUES(?,?,?,?,?) ON CONFLICT(caso_id,modelo) DO UPDATE SET
			texto_sha256=excluded.texto_sha256,dimension=excluded.dimension,fecha_utc=excluded.fecha_utc`,
			doc.id, model, doc.hash, perfil.Dimension, time.Now().UTC().Format(time.RFC3339Nano)); err != nil {
			return err
		}
	}
	return tx.Commit()
}

func verify(d *sql.DB) error {
	var orphans int
	if err := d.QueryRow("SELECT count(*) FROM embeddings_meta m LEFT JOIN casos c ON c.id=m.caso_id WHERE c.id IS NULL OR m.modelo NOT IN ('nomic-embed-text','bge-m3')").Scan(&orphans); err != nil {
		return err
	}
	if orphans != 0 {
		return fmt.Errorf("integridad de embeddings inválida: huérfanos=%d o modelos desconocidos", orphans)
	}
	for _, p := range modelos.Todos() {
		var vectors, metadata, unmatched int
		if err := d.QueryRow("SELECT count(*) FROM " + p.Tabla).Scan(&vectors); err != nil {
			return err
		}
		if err := d.QueryRow("SELECT count(*) FROM embeddings_meta WHERE modelo=?", p.Nombre).Scan(&metadata); err != nil {
			return err
		}
		if err := d.QueryRow("SELECT count(*) FROM "+p.Tabla+" v LEFT JOIN embeddings_meta m ON m.caso_id=v.rowid AND m.modelo=? WHERE m.caso_id IS NULL OR m.dimension<>?", p.Nombre, p.Dimension).Scan(&unmatched); err != nil {
			return err
		}
		if vectors != metadata || unmatched != 0 {
			return fmt.Errorf("integridad de embeddings inválida para %s: vectores=%d metadatos=%d sin_metadatos=%d", p.Nombre, vectors, metadata, unmatched)
		}
	}
	return nil
}
