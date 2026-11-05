package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"io"
	"io/fs"
	"log/slog"
	"net"
	"net/http"
	"os"
	"os/signal"
	"strconv"
	"syscall"
	"time"

	"orchestor/buscador"
	"orchestor/buscador/internal/api"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
)

type config struct {
	DB, Ollama, Listen string
	Modelo, Reranker   string
	SinSemantica       bool
	MaxConcurrentes    int
}

func configuration(args []string) (config, error) {
	env := func(name, fallback string) string {
		if value := os.Getenv(name); value != "" {
			return value
		}
		return fallback
	}
	c := config{}
	flags := flag.NewFlagSet("servidor", flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	flags.StringVar(&c.DB, "db", env("CASTOR_DB", "castor-busqueda.db"), "Base local SQLite")
	flags.StringVar(&c.Ollama, "ollama", env("CASTOR_OLLAMA", ollama.DefaultBase), "URL de Ollama")
	flags.StringVar(&c.Listen, "escuchar", env("CASTOR_ESCUCHAR", "127.0.0.1:8080"), "Dirección local")
	flags.StringVar(&c.Modelo, "modelo", "bge-m3", "Perfil de embeddings")
	flags.StringVar(&c.Reranker, "reranker", os.Getenv("CASTOR_RERANKER"), "URL del reranker; vacío lo desactiva")
	flags.BoolVar(&c.SinSemantica, "sin-semantica", false, "Desactiva búsqueda semántica")
	flags.IntVar(&c.MaxConcurrentes, "max-concurrentes", 16, "Búsquedas simultáneas")
	if flags.Parse(args) != nil || flags.NArg() != 0 {
		return c, fmt.Errorf("flags inválidos")
	}
	host, port, err := net.SplitHostPort(c.Listen)
	n, portErr := strconv.Atoi(port)
	if err != nil || portErr != nil || n < 0 || n > 65535 || (host != "localhost" && host != "127.0.0.1" && host != "::1") {
		return c, fmt.Errorf("escuchar debe usar localhost, 127.0.0.1 o [::1] y un puerto válido")
	}
	if c.MaxConcurrentes < 1 {
		return c, fmt.Errorf("max-concurrentes debe ser mayor que cero")
	}
	return c, nil
}
func (c config) opcionesBusqueda() search.Opciones {
	return search.Opciones{Timeout: 5 * time.Second, Modelo: c.Modelo, StopWords: true, LexicoAndPrimero: true, RerankTopN: 30, RerankMaxRunas: 700, RerankTimeout: 3 * time.Second}
}
func httpServer(address string, handler http.Handler) *http.Server {
	return &http.Server{Addr: address, Handler: handler, ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout: 10 * time.Second, WriteTimeout: 15 * time.Second, IdleTimeout: 60 * time.Second}
}
func serve(ctx context.Context, server *http.Server, listener net.Listener) error {
	done := make(chan error, 1)
	go func() {
		err := server.Serve(listener)
		if errors.Is(err, http.ErrServerClosed) {
			err = nil
		}
		done <- err
	}()
	select {
	case err := <-done:
		return err
	case <-ctx.Done():
		shutdown, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		err := server.Shutdown(shutdown)
		if err != nil {
			server.Close()
		}
		serveErr := <-done
		if err != nil {
			return err
		}
		return serveErr
	}
}
func run(ctx context.Context, c config, logger *slog.Logger) error {
	client, err := ollama.New(c.Ollama, c.Modelo, 5*time.Second)
	if err != nil {
		return err
	}
	var ranker *rerank.Client
	if c.Reranker != "" {
		ranker, err = rerank.New(c.Reranker, 3*time.Second)
		if err != nil {
			return err
		}
	}
	db, err := localdb.AbrirLectura(c.DB)
	if err != nil {
		return err
	}
	defer db.Close()
	var emb search.Embedder
	if !c.SinSemantica {
		emb = client
	}
	options := c.opcionesBusqueda()
	healthOptions := api.OpcionesSalud{Modelo: c.Modelo, RerankerURL: c.Reranker}
	if ranker != nil {
		options.Reranker = ranker
		healthOptions.PingReranker = ranker.Ping
	}
	motor := search.Nuevo(db, emb, options)
	salud := api.NuevaSalud(db, c.Ollama, func(ctx context.Context) (bool, bool) {
		err := client.Ping(ctx)
		return err == nil || errors.Is(err, ollama.ErrModeloNoDescargado), err == nil
	}, healthOptions)
	static, err := fs.Sub(buscador.Archivos, "web/dist")
	if err != nil {
		return err
	}
	handler := api.Nuevo(motor, salud, api.Opciones{MaxConcurrentes: c.MaxConcurrentes, Logger: logger, Estaticos: static})
	listener, err := net.Listen("tcp", c.Listen)
	if err != nil {
		return err
	}
	defer listener.Close()
	logger.Info("configuración efectiva", "db", c.DB, "ollama", c.Ollama, "escuchar", listener.Addr().String(),
		"modelo", c.Modelo, "reranker", c.Reranker, "stopwords", true, "lexico_and_primero", true, "sin_semantica", c.SinSemantica, "max_concurrentes", c.MaxConcurrentes)
	logger.Info("salud inicial", "salud", salud(ctx))
	return serve(ctx, httpServer(c.Listen, handler), listener)
}
func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	cfg, err := configuration(os.Args[1:])
	if err != nil {
		logger.Error("configuración inválida", "error", err.Error())
		os.Exit(1)
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	if err := run(ctx, cfg, logger); err != nil {
		logger.Error("servidor detenido por un error", "error", err.Error())
		os.Exit(1)
	}
}
