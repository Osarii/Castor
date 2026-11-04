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
	ctx, cancel := context.WithCancel(context.Background())
	interrupts := make(chan os.Signal, 2)
	signal.Notify(interrupts, os.Interrupt)
	defer signal.Stop(interrupts)
	defer cancel()
	finished := make(chan struct{})
	go func() {
		select {
		case <-interrupts:
			cancel()
		case <-finished:
			return
		}
		select {
		case <-interrupts:
			os.Exit(130)
		case <-finished:
			return
		}
	}()
	stats, err := embeddings.Run(ctx, client, embeddings.Options{Path: *path, BatchSize: *batch, Limit: *limit}, logger)
	close(finished)
	if err != nil {
		logger.Error("generación fallida", "error", err.Error())
	}
	if stats.Interrupted || ctx.Err() != nil {
		os.Exit(130)
	}
	if err != nil {
		os.Exit(1)
	}
}
