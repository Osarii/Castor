package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"io"
	"orchestor/buscador/internal/feedback"
	"os"
)

func run(args []string) error {
	if len(args) == 0 || args[0] != "exportar" {
		return errors.New("Uso: votos exportar --salida votos.jsonl")
	}
	flags := flag.NewFlagSet("votos exportar", flag.ContinueOnError)
	flags.SetOutput(io.Discard)
	salida := flags.String("salida", "votos.jsonl", "Archivo JSONL sin votantes")
	if flags.Parse(args[1:]) != nil || flags.NArg() != 0 {
		return errors.New("Argumentos inválidos")
	}
	ruta := os.Getenv("CASTOR_VOTOS_DB")
	if ruta == "" {
		return errors.New("CASTOR_VOTOS_DB no está configurado")
	}
	file, err := os.OpenFile(*salida, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0600)
	if err != nil {
		return errors.New("No se pudo crear la salida; compruebe que no exista")
	}
	ok := false
	defer func() {
		file.Close()
		if !ok {
			os.Remove(*salida)
		}
	}()
	if err = feedback.Exportar(context.Background(), ruta, file); err != nil {
		return errors.New("No se pudieron exportar los votos")
	}
	if err = file.Close(); err != nil {
		return errors.New("No se pudo cerrar la salida")
	}
	ok = true
	return nil
}
func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
