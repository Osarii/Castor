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
	"sync"
	"syscall"
	"time"

	"orchestor/buscador"
	"orchestor/buscador/internal/api"
	"orchestor/buscador/internal/castorapi"
	"orchestor/buscador/internal/cuentas"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/feedback"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
	"orchestor/buscador/internal/search"
	"orchestor/buscador/internal/vision"
)

var version = "dev"

type config struct {
	VisionTimeout           time.Duration
	VotosDB                 string
	Version                 bool
	KeepAlive, VisionModelo string
	DB, Ollama, Listen      string
	Modelo, Reranker        string
	SinSemantica            bool
	MaxConcurrentes         int
	Umbral                  *float64
	CuentasDB               string
	Auth                    string
}

func esLoopback(host string) bool {
	if host == "localhost" {
		return true
	}
	ip := net.ParseIP(host)
	return ip != nil && ip.IsLoopback()
}

func configuration(args []string) (config, error) {
	env := func(name, fallback string) string {
		if value := os.Getenv(name); value != "" {
			return value
		}
		return fallback
	}
	c := config{VotosDB: os.Getenv("CASTOR_VOTOS_DB")}
	flags := flag.NewFlagSet("servidor", flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	flags.StringVar(&c.DB, "db", env("CASTOR_DB", "castor-busqueda.db"), "Base local SQLite")
	flags.StringVar(&c.Ollama, "ollama", env("CASTOR_OLLAMA", ollama.DefaultBase), "URL de Ollama")
	flags.StringVar(&c.Listen, "escuchar", env("CASTOR_ESCUCHAR", "127.0.0.1:8080"), "Dirección local")
	flags.StringVar(&c.Modelo, "modelo", "bge-m3", "Perfil de embeddings")
	flags.StringVar(&c.Reranker, "reranker", os.Getenv("CASTOR_RERANKER"), "URL del reranker; vacío lo desactiva")
	flags.StringVar(&c.CuentasDB, "cuentas-db", env("CASTOR_CUENTAS_DB", "castor-cuentas.db"), "Base local SQLite de cuentas y registros")
	flags.StringVar(&c.Auth, "auth", env("CASTOR_AUTH", "on"), "Modo de autenticación: on u off")
	visionModel := vision.DefaultModel
	if value, ok := os.LookupEnv("CASTOR_VISION_MODELO"); ok {
		visionModel = value
	}
	flags.StringVar(&c.VisionModelo, "vision-modelo", visionModel, "Modelo de visión; vacío desactiva capturas")
	flags.StringVar(&c.KeepAlive, "ollama-keep-alive", ollama.KeepAliveEnv(), "Permanencia en VRAM: duración de Go o -1")
	flags.BoolVar(&c.Version, "version", false, "Muestra la versión")
	flags.BoolVar(&c.SinSemantica, "sin-semantica", false, "Desactiva búsqueda semántica")
	flags.IntVar(&c.MaxConcurrentes, "max-concurrentes", 16, "Búsquedas simultáneas")
	umbral := flags.String("umbral-reranker", envOr("CASTOR_UMBRAL_RERANKER", search.UmbralPorOmision), "Puntaje mínimo del reranker para el primer resultado; off lo desactiva")
	if flags.Parse(args) != nil || flags.NArg() != 0 {
		return c, fmt.Errorf("flags inválidos")
	}
	if c.Version {
		return c, nil
	}
	visionTimeout, _, err := vision.Entorno()
	if err != nil {
		return c, err
	}
	c.VisionTimeout = visionTimeout
	if _, err := ollama.ParseKeepAlive(c.KeepAlive); err != nil {
		return c, err
	}
	host, port, err := net.SplitHostPort(c.Listen)
	n, portErr := strconv.Atoi(port)
	if err != nil || portErr != nil || n < 0 || n > 65535 {
		return c, fmt.Errorf("escuchar debe tener un host y un puerto válido")
	}
	ip := net.ParseIP(host)
	if host != "localhost" && ip == nil {
		return c, fmt.Errorf("escuchar debe usar localhost o una IP válida y un puerto válido")
	}
	isLoop := esLoopback(host)
	if !isLoop && c.Auth == "off" {
		return c, fmt.Errorf("CASTOR_AUTH=off no está permitido fuera de loopback (%s)", c.Listen)
	}
	if c.MaxConcurrentes < 1 {
		return c, fmt.Errorf("max-concurrentes debe ser mayor que cero")
	}
	u, err := search.ParseUmbral(*umbral)
	if err != nil {
		return c, err
	}
	c.Umbral = u
	return c, nil
}
func (c config) opcionesBusqueda() search.Opciones {
	return search.Opciones{Timeout: 5 * time.Second, Modelo: c.Modelo, StopWords: true, LexicoAndPrimero: true, RerankTopN: 30, RerankMaxRunas: 700, RerankTimeout: 3 * time.Second, UmbralReranker: c.Umbral}
}
func httpServer(address string, handler http.Handler, visionTimeout time.Duration) *http.Server {
	writeTimeout := max(45*time.Second, visionTimeout+15*time.Second)
	return &http.Server{Addr: address, Handler: handler, ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout: 10 * time.Second, WriteTimeout: writeTimeout, IdleTimeout: 60 * time.Second}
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
	if c.VisionTimeout == 0 {
		c.VisionTimeout = vision.DefaultTimeout
	}
	client, err := ollama.New(c.Ollama, c.Modelo, 5*time.Second, c.KeepAlive)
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
	var visionClient *vision.Client
	if c.VisionModelo != "" {
		visionClient, err = vision.New(c.Ollama, c.VisionModelo, c.VisionTimeout, c.KeepAlive)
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
	// El ajuste por votos (B11) queda apagado salvo CASTOR_VOTOS_RANKING=1.
	// La base de votos se abre antes de crear el motor: si falla, el ajuste
	// ni arranca y en /health lo dice el bloque feedback.
	votosActivar, votosAlfa := search.VotosRankingEntorno(logger)
	var votosStore *feedback.Almacen
	if c.VotosDB != "" {
		votosStore, err = feedback.Abrir(c.VotosDB)
		if err != nil {
			logger.Warn("No se pudo abrir la base de votos; feedback deshabilitado")
			votosStore = nil
		} else {
			defer votosStore.Close()
		}
	}
	if votosActivar && votosStore == nil {
		logger.Warn("El ajuste de ranking por votos queda desactivado porque la base de votos no está disponible")
		votosActivar = false
	}
	options := c.opcionesBusqueda()
	healthOptions := api.OpcionesSalud{Version: version, Modelo: c.Modelo, RerankerURL: c.Reranker}
	if ranker != nil {
		options.Reranker = ranker
		healthOptions.PingReranker = ranker.Ping
	}
	if visionClient != nil {
		healthOptions.VisionURL = c.Ollama
		healthOptions.VisionModelo = c.VisionModelo
		healthOptions.PingVision = visionClient.Ping
	}
	handlerOptions := api.Opciones{MaxConcurrentes: c.MaxConcurrentes, Logger: logger}
	if visionClient != nil {
		handlerOptions.Vision = visionClient
	}
	if votosStore != nil {
		handlerOptions.Votos = votosStore
		handlerOptions.BaseBusqueda = db
	}
	if votosActivar {
		options.Votos = votosStore
		options.VotosActivar = true
		options.VotosAlfa = votosAlfa
		handlerOptions.RankingVotos = true
	}
	static, err := fs.Sub(buscador.Archivos, "web/dist")
	if err != nil {
		return err
	}
	handlerOptions.Estaticos = static
	motor := search.Nuevo(db, emb, options)
	salud := api.NuevaSalud(db, c.Ollama, func(ctx context.Context) (bool, bool) {
		err := client.Ping(ctx)
		return err == nil || errors.Is(err, ollama.ErrModeloNoDescargado), err == nil
	}, healthOptions)
	handler := api.Nuevo(motor, salud, handlerOptions)
	host, _, _ := net.SplitHostPort(c.Listen)
	isLoop := esLoopback(host)
	if c.CuentasDB != "" {
		cuentasStore, err := cuentas.Abrir(c.CuentasDB, logger)
		if err != nil {
			return fmt.Errorf("abrir base de cuentas: %w", err)
		}
		defer cuentasStore.Close()

		userCount, err := cuentasStore.ContarUsuarios(ctx)
		if err != nil {
			return fmt.Errorf("contar usuarios: %w", err)
		}
		activeCount, err := cuentasStore.ContarUsuariosActivos(ctx)
		if err != nil {
			return fmt.Errorf("contar usuarios activos: %w", err)
		}

		if !isLoop && activeCount == 0 {
			return fmt.Errorf("se requiere al menos una cuenta de usuario activa para escuchar fuera de loopback (%s); cree una con 'castor-cuentas crear <nombre>'", c.Listen)
		}

		modoCompat := false
		if isLoop && c.Auth == "off" && userCount == 0 {
			modoCompat = true
		}

		handler, err = castorapi.Nuevo(castorapi.Opciones{
			Cuentas:  cuentasStore,
			Fallback: handler,
		})
		if err != nil {
			return fmt.Errorf("inicializar rutas de castor: %w", err)
		}

		handler = cuentas.Middleware(cuentasStore, cuentas.ConfigMiddleware{
			ModoCompatibilidad: modoCompat,
			ExcluirRutas:       []string{"/health"},
			Logger:             logger,
		})(handler)
	}
	listener, err := net.Listen("tcp", c.Listen)
	if err != nil {
		return err
	}
	defer listener.Close()
	logger.Info("configuración efectiva", "db", c.DB, "ollama", c.Ollama, "escuchar", listener.Addr().String(),
		"modelo", c.Modelo, "reranker", c.Reranker, "vision_modelo", c.VisionModelo, "ollama_keep_alive", c.KeepAlive, "version", version, "stopwords", true, "lexico_and_primero", true, "sin_semantica", c.SinSemantica, "max_concurrentes", c.MaxConcurrentes, "votos_ranking", handlerOptions.RankingVotos)
	background, cancel := context.WithCancel(ctx)
	var tasks sync.WaitGroup
	tasks.Add(2)
	go func() {
		defer tasks.Done()
		state := salud(background)
		state.Feedback.Disponible = handlerOptions.Votos.Disponible(background)
		state.Feedback.Ranking = handlerOptions.RankingVotos && state.Feedback.Disponible
		logger.Info("salud inicial", "salud", state)
	}()
	go func() { defer tasks.Done(); warmup(background, emb, ranker, logger) }()
	defer func() { cancel(); tasks.Wait() }()
	return serve(ctx, httpServer(c.Listen, handler, c.VisionTimeout), listener)
}
func warmup(ctx context.Context, emb search.Embedder, ranker *rerank.Client, logger *slog.Logger) {
	logResult := func(kind string, start time.Time, err error) {
		state := "ok"
		if err != nil {
			state = "falló"
		}
		logger.Info("calentamiento", "canal", kind, "estado", state, "dur_ms", float64(time.Since(start))/float64(time.Millisecond))
	}
	if emb != nil {
		timed, cancel := context.WithTimeout(ctx, 5*time.Second)
		start := time.Now()
		_, err := emb.EmbedQuery(timed, "warmup")
		cancel()
		logResult("embeddings", start, err)
	}
	if ranker != nil {
		timed, cancel := context.WithTimeout(ctx, 3*time.Second)
		start := time.Now()
		_, err := ranker.Rerank(timed, "warmup", []string{"warmup"})
		cancel()
		logResult("reranker", start, err)
	}
}
func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	cfg, err := configuration(os.Args[1:])
	if err != nil {
		logger.Error("configuración inválida", "error", err.Error())
		os.Exit(1)
	}
	if cfg.Version {
		fmt.Println(version)
		return
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	if err := run(ctx, cfg, logger); err != nil {
		logger.Error("servidor detenido por un error", "error", err.Error())
		os.Exit(1)
	}
}

func envOr(clave, defecto string) string {
	if v, ok := os.LookupEnv(clave); ok {
		return v
	}
	return defecto
}
