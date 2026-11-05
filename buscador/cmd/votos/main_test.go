package main

import (
	"context"
	"encoding/json"
	"orchestor/buscador/internal/feedback"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestExportCommand(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "votos.db")
	store, err := feedback.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	defer store.Close()
	hash := store.Hash("cookie-privada")
	if _, err = store.Registrar(context.Background(), "s1", "fp1", false, hash); err != nil {
		t.Fatal(err)
	}
	t.Setenv("CASTOR_VOTOS_DB", path)
	output := filepath.Join(dir, "votos.jsonl")
	if err = run([]string{"exportar", "--salida", output}); err != nil {
		t.Fatal(err)
	}
	raw, err := os.ReadFile(output)
	if err != nil {
		t.Fatal(err)
	}
	var vote map[string]any
	if err = json.Unmarshal(raw, &vote); err != nil || len(vote) != 4 || vote["funciono"] != false || vote["solucion_id"] != "s1" || vote["fingerprint"] != "fp1" {
		t.Fatal(vote, err)
	}
	if strings.Contains(string(raw), hash) || strings.Contains(string(raw), "cookie-privada") || strings.Contains(string(raw), "votante") {
		t.Fatal("export leaks identity")
	}
	if err = run([]string{"exportar", "--salida", output}); err == nil {
		t.Fatal("existing output overwritten")
	}
	t.Setenv("CASTOR_VOTOS_DB", filepath.Join(dir, "missing.db"))
	failed := filepath.Join(dir, "failed.jsonl")
	if err = run([]string{"exportar", "--salida", failed}); err == nil {
		t.Fatal("missing database accepted")
	}
	if _, err = os.Stat(failed); !os.IsNotExist(err) {
		t.Fatal("partial output left behind")
	}
	t.Setenv("CASTOR_VOTOS_DB", "")
	if err = run([]string{"exportar", "--salida", failed}); err == nil {
		t.Fatal("missing env accepted")
	}
	for _, args := range [][]string{nil, {"unknown"}, {"exportar", "--unknown"}} {
		if run(args) == nil {
			t.Fatal("bad command accepted")
		}
	}
}
