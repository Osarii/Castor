package main

import (
	"context"
	"flag"
	"log/slog"
	"os"
	"os/signal"

	"orchestor/buscador/internal/embeddings"
	"orchestor/buscador/internal/ollama"
)

func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	path := flag.String("db", "castor-busqueda.db", "Base local SQLite exportada")
	base := flag.String("ollama", ollama.DefaultBase, "URL base de Ollama")
	model := flag.String("modelo", ollama.DefaultModel, "Modelo descargado en Ollama")
	batch := flag.Int("lote", 32, "Casos por lote (1 a 256)")
	timeout := flag.Duration("timeout", ollama.DefaultTimeout, "Timeout por solicitud (por ejemplo 60s)")
	limit := flag.Int("limite", 0, "Máximo de casos a procesar (0 = sin límite)")
	flag.Parse()
	client, err := ollama.New(*base, *model, *timeout)
	if err != nil {
		logger.Error("generación fallida", "error", err.Error())
		os.Exit(1)
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	_, err = embeddings.Run(ctx, client, embeddings.Options{Path: *path, BatchSize: *batch, Limit: *limit}, logger)
	if err != nil {
		logger.Error("generación fallida", "error", err.Error())
		os.Exit(1)
	}
}
