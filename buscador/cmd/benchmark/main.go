package main

import (
	"context"
	"flag"
	"log/slog"
	"os"
	"os/signal"
	"path/filepath"
	"syscall"

	"orchestor/buscador/internal/benchmark"
	localdb "orchestor/buscador/internal/db"
	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/rerank"
)

func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stderr, nil))
	path := flag.String("db", "castor-busqueda.db", "Base local de solo lectura")
	queries := flag.String("consultas", "benchmark/consultas-v1.yaml", "Consultas etiquetadas YAML")
	ollamaURL := flag.String("ollama", ollama.DefaultBase, "URL base de Ollama")
	rerankerURL := flag.String("reranker", rerank.DefaultURL, "URL del endpoint /v1/rerank")
	output := flag.String("salida", "benchmark/salida", "Carpeta de resultados")
	k := flag.Int("k", 5, "Top k (1 a 20; se recuperan al menos 10 para MRR)")
	repetitions := flag.Int("repeticiones", 3, "Repeticiones por consulta para latencia")
	selection := flag.String("configs", "todas", "Nombres separados por comas o todas")
	includeReview := flag.Bool("incluir-revisar", false, "Incluye consultas marcadas revisar: true")
	soloLexico := flag.Bool("solo-lexico", false, "Ejecuta exacto + léxico sin Ollama ni vectores")
	keepAlive := flag.String("ollama-keep-alive", ollama.KeepAliveEnv(), "Permanencia en VRAM: duración de Go o -1")
	generatePasted := flag.String("generar-pegadas", "", "Genera consultas pegadas YAML con semilla fija y sale")
	flag.Parse()
	if _, err := ollama.ParseKeepAlive(*keepAlive); err != nil {
		logger.Error("configuración inválida", "error", err.Error())
		os.Exit(1)
	}
	run := func() error {
		configs, err := benchmark.Configuraciones(*selection)
		if err != nil {
			return err
		}
		consultas, err := benchmark.LeerConsultas(*queries)
		if err != nil {
			return err
		}
		db, err := localdb.AbrirLectura(*path)
		if err != nil {
			return err
		}
		defer db.Close()
		if *generatePasted != "" {
			consultas, err := benchmark.ConsultasPegadas(db, 20261105, 60)
			if err != nil {
				return err
			}
			if err := os.MkdirAll(filepath.Dir(*generatePasted), 0755); err != nil {
				return err
			}
			file, err := os.Create(*generatePasted)
			if err != nil {
				return err
			}
			defer file.Close()
			return benchmark.EscribirConsultas(file, consultas)
		}
		ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
		defer stop()
		report, err := benchmark.Run(ctx, db, consultas, benchmark.Opciones{Ollama: *ollamaURL, Reranker: *rerankerURL, K: *k, Repeticiones: *repetitions, Configs: configs, IncluirRevisar: *includeReview, KeepAlive: *keepAlive, SoloLexico: *soloLexico})
		if err != nil {
			return err
		}
		if err := report.Escribir(*output); err != nil {
			return err
		}
		for _, config := range report.Configuraciones {
			logger.Info("configuración finalizada", "nombre", config.Nombre, "estado", config.Estado, "motivo", config.Motivo)
		}
		return nil
	}
	if err := run(); err != nil {
		logger.Error("benchmark fallido", "error", err.Error())
		os.Exit(1)
	}
}
