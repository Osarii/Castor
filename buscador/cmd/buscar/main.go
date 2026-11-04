package main

import (
	"context"
	"encoding/json"
	"flag"
	"log/slog"
	"os"
	"time"

	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/search"
)

func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	path := flag.String("db", "castor-busqueda.db", "Base local SQLite")
	query := flag.String("q", "", "Consulta")
	k := flag.Int("k", 5, "Resultados (1 a 20)")
	base := flag.String("ollama", ollama.DefaultBase, "URL base de Ollama")
	disabled := flag.Bool("sin-semantica", false, "Desactiva el canal semántico")
	timeout := flag.Duration("timeout", 5*time.Second, "Timeout total")
	flag.Parse()
	d, err := localdb.AbrirLectura(*path)
	if err != nil {
		logger.Error("búsqueda fallida", "error", err.Error())
		os.Exit(1)
	}
	defer d.Close()
	var embedder search.Embedder
	if !*disabled {
		client, err := ollama.New(*base, ollama.DefaultModel, *timeout)
		if err != nil {
			logger.Error("configuración inválida", "error", err.Error())
			os.Exit(1)
		}
		embedder = client
	}
	result, err := search.Nuevo(d, embedder, search.Opciones{Timeout: *timeout}).Buscar(context.Background(), search.Consulta{Texto: *query, K: *k})
	if err != nil {
		logger.Error("búsqueda fallida", "error", err.Error())
		os.Exit(1)
	}
	encoder := json.NewEncoder(os.Stdout)
	encoder.SetIndent("", "  ")
	if err := encoder.Encode(result); err != nil {
		logger.Error("escribir resultado", "error", err.Error())
		os.Exit(1)
	}
	logger.Info("búsqueda completada", "resultados", len(result.Casos), "duracion", result.Duracion.String())
}
