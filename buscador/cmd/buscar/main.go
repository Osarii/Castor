package main

import (
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"io"
	"log/slog"
	"os"
	"time"

	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
)

var version = "dev"

type config struct {
	Version                             bool
	KeepAlive                           string
	Path, Query, Base, Modelo, Reranker string
	K                                   int
	Disabled                            bool
	Timeout                             time.Duration
	Umbral                              *float64
}

func envOr(clave, defecto string) string {
	if v, ok := os.LookupEnv(clave); ok {
		return v
	}
	return defecto
}

func configuration(args []string) (config, error) {
	c := config{}
	flags := flag.NewFlagSet("buscar", flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	flags.StringVar(&c.Path, "db", "castor-busqueda.db", "Base local SQLite")
	flags.StringVar(&c.Query, "q", "", "Consulta")
	flags.IntVar(&c.K, "k", 5, "Resultados (1 a 20)")
	flags.StringVar(&c.Base, "ollama", ollama.DefaultBase, "URL base de Ollama")
	flags.StringVar(&c.Modelo, "modelo", "bge-m3", "Perfil de embeddings")
	flags.StringVar(&c.Reranker, "reranker", os.Getenv("CASTOR_RERANKER"), "URL del reranker; vacío lo desactiva")
	flags.BoolVar(&c.Version, "version", false, "Muestra la versión")
	flags.StringVar(&c.KeepAlive, "ollama-keep-alive", ollama.KeepAliveEnv(), "Permanencia en VRAM: duración de Go o -1")
	flags.BoolVar(&c.Disabled, "sin-semantica", false, "Desactiva el canal semántico")
	flags.DurationVar(&c.Timeout, "timeout", 5*time.Second, "Timeout total")
	umbral := flags.String("umbral-reranker", envOr("CASTOR_UMBRAL_RERANKER", search.UmbralPorOmision), "Puntaje mínimo del reranker para el primer resultado; off lo desactiva")
	if flags.Parse(args) != nil || flags.NArg() != 0 {
		return c, fmt.Errorf("flags inválidos")
	}
	u, err := search.ParseUmbral(*umbral)
	if err != nil {
		return c, err
	}
	c.Umbral = u
	return c, nil
}
func (c config) opcionesBusqueda() search.Opciones {
	return search.Opciones{Timeout: c.Timeout, Modelo: c.Modelo, StopWords: true, LexicoAndPrimero: true, RerankTopN: 30, RerankMaxRunas: 700, RerankTimeout: 3 * time.Second, UmbralReranker: c.Umbral}
}
func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	c, err := configuration(os.Args[1:])
	if err != nil {
		logger.Error("configuración inválida", "error", err.Error())
		os.Exit(1)
	}
	if c.Version {
		fmt.Println(version)
		return
	}
	if _, err := ollama.ParseKeepAlive(c.KeepAlive); err != nil {
		logger.Error("configuración inválida", "error", err.Error())
		os.Exit(1)
	}
	d, err := localdb.AbrirLectura(c.Path)
	if err != nil {
		logger.Error("búsqueda fallida", "error", err.Error())
		os.Exit(1)
	}
	defer d.Close()
	var embedder search.Embedder
	if !c.Disabled {
		client, err := ollama.New(c.Base, c.Modelo, c.Timeout, c.KeepAlive)
		if err != nil {
			logger.Error("configuración inválida", "error", err.Error())
			os.Exit(1)
		}
		embedder = client
	}
	options := c.opcionesBusqueda()
	if c.Reranker != "" {
		ranker, err := rerank.New(c.Reranker, 3*time.Second)
		if err != nil {
			logger.Error("configuración inválida", "error", err.Error())
			os.Exit(1)
		}
		options.Reranker = ranker
	}
	result, err := search.Nuevo(d, embedder, options).Buscar(context.Background(), search.Consulta{Texto: c.Query, K: c.K})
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
