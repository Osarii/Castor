package main

import (
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"log/slog"
	"os"
	"time"

	"orchestor/buscador/internal/exporter"
)

type config struct {
	MCPServers map[string]struct {
		ServerURL string            `json:"serverUrl"`
		Headers   map[string]string `json:"headers"`
	} `json:"mcpServers"`
}

var version = "dev"

func main() {
	salida := flag.String("salida", "castor-busqueda.db", "Ruta de salida SQLite")
	force := flag.Bool("forzar", false, "Reemplaza una base existente")
	mcp := flag.String("mcp-config", "", "Ruta de configuración MCP (por defecto ~/.gemini/config/mcp_config.json)")
	showVersion := flag.Bool("version", false, "Muestra la versión")
	flag.Parse()
	if *showVersion {
		fmt.Println(version)
		return
	}
	slog.SetDefault(slog.New(slog.NewJSONHandler(os.Stderr, nil)))
	if *mcp == "" {
		home, e := os.UserHomeDir()
		if e != nil {
			fatal("no se pudo resolver el directorio de usuario")
			return
		}
		*mcp = home + "/.gemini/config/mcp_config.json"
	}
	data, e := os.ReadFile(*mcp)
	if e != nil {
		fatal("no se pudo leer la configuración MCP")
		return
	}
	var cfg config
	if json.Unmarshal(data, &cfg) != nil {
		fatal("configuración MCP inválida")
		return
	}
	srv, ok := cfg.MCPServers["castor-supabase"]
	if !ok || srv.ServerURL == "" || srv.Headers["Authorization"] == "" {
		fatal("falta la configuración requerida de castor-supabase")
		return
	}
	client := &exporter.Client{URL: srv.ServerURL, Authorization: srv.Headers["Authorization"]}
	if e = exporter.Export(context.Background(), client, exporter.Options{Output: *salida, Force: *force}); e != nil {
		fatal(e.Error())
		return
	}
	slog.Info("exportación completada", "salida", *salida, "fecha_utc", time.Now().UTC().Format(time.RFC3339))
}
func fatal(msg string) {
	slog.Error("exportación fallida", "error", msg)
	os.Exit(1)
}
