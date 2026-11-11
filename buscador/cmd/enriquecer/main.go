package main

import (
	"context"
	"flag"
	"fmt"
	"log/slog"
	"orchestor/buscador/internal/enrich"
	"os"
	"os/signal"
	"syscall"
)

var version = "dev"

func main() {
	path := flag.String("db", "castor-busqueda.db", "Base local existente")
	descriptions := flag.String("descripciones", "datos/descripciones-es.jsonl", "Descripciones ES en JSONL")
	showVersion := flag.Bool("version", false, "Muestra la versión")
	flag.Parse()
	if *showVersion {
		fmt.Println(version)
		return
	}
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	stats, err := enrich.Run(ctx, *path, *descriptions)
	if err != nil {
		logger.Error("enriquecimiento fallido", "error", err.Error())
		os.Exit(1)
	}
	logger.Info("enriquecimiento finalizado", "enriquecidos", stats.Enriquecidos, "sin_descripcion", stats.SinDescripcion, "fingerprints_desconocidos", stats.Desconocidos, "lineas_invalidas", stats.LineasInvalidas)
}
