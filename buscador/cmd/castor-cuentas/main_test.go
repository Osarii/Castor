package main

import (
	"bytes"
	"context"
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"orchestor/buscador/internal/cuentas"
)

func TestCLIFlujoCompleto(t *testing.T) {
	dbPath := filepath.Join(t.TempDir(), "cli-cuentas.db")

	// 1. Crear usuario admin
	var stdout, stderr bytes.Buffer
	err := run([]string{"--db", dbPath, "crear", "admin1", "--rol", "admin"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("crear admin1 falló: %v %s", err, stderr.String())
	}
	outCrear := stdout.String()
	if !strings.Contains(outCrear, "Usuario creado exitosamente") || !strings.Contains(outCrear, "admin1") || !strings.Contains(outCrear, "Token:") {
		t.Fatalf("salida inesperada al crear: %s", outCrear)
	}

	// 2. Crear usuario probador
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "crear", "probador1"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("crear probador1 falló: %v", err)
	}
	if !strings.Contains(stdout.String(), "probador1") {
		t.Fatalf("salida inesperada al crear probador1: %s", stdout.String())
	}

	// 3. Intentar crear duplicado
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "crear", "admin1"}, &stdout, &stderr)
	if err == nil {
		t.Fatal("se esperaba error al crear usuario duplicado")
	}

	// 4. Listar
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "listar"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("listar falló: %v", err)
	}
	outListar := stdout.String()
	if !strings.Contains(outListar, "admin1") || !strings.Contains(outListar, "probador1") {
		t.Fatalf("listar no contiene usuarios esperados: %s", outListar)
	}
	// Comprobar que no hay tokens en la salida de listar
	if strings.Contains(outListar, "Token") {
		t.Fatalf("listar nunca debe mostrar tokens: %s", outListar)
	}

	// 5. Revocar probador1
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "revocar", "probador1"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("revocar falló: %v", err)
	}
	if !strings.Contains(stdout.String(), "revocado correctamente") {
		t.Fatalf("salida revocar: %s", stdout.String())
	}

	// Comprobar estado en listar
	stdout.Reset()
	stderr.Reset()
	_ = run([]string{"--db", dbPath, "listar"}, &stdout, &stderr)
	if !strings.Contains(stdout.String(), "no (revocado)") {
		t.Fatalf("usuario no marcado como revocado en listar: %s", stdout.String())
	}

	// 6. Rotar token de probador1 (debe reactivarlo e imprimir nuevo token)
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "rotar", "probador1"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("rotar falló: %v", err)
	}
	outRotar := stdout.String()
	if !strings.Contains(outRotar, "Token rotado exitosamente") || !strings.Contains(outRotar, "Nuevo token:") {
		t.Fatalf("salida rotar: %s", outRotar)
	}

	// 7. Insertar registros manualmente para probar reportes de CLI
	almacen, err := cuentas.Abrir(dbPath, nil)
	if err != nil {
		t.Fatal(err)
	}
	u, err := almacen.ObtenerUsuarioPorNombre(context.Background(), "admin1")
	if err != nil {
		t.Fatal(err)
	}
	almacen.RegistrarAsync(cuentas.Registro{
		UsuarioID:  &u.ID,
		Momento:    time.Now().UTC().Add(-10 * time.Minute),
		Endpoint:   "/search",
		Metodo:     "POST",
		Estado:     200,
		LatenciaMS: 14.2,
		Bytes:      350,
		Resumen:    "test query",
		Prueba:     "prueba-cli-1",
	})
	almacen.RegistrarAsync(cuentas.Registro{
		UsuarioID:  &u.ID,
		Momento:    time.Now().UTC().Add(-5 * time.Minute),
		Endpoint:   "/search",
		Metodo:     "POST",
		Estado:     500,
		LatenciaMS: 30.5,
		Bytes:      60,
		Resumen:    "query error",
		Prueba:     "prueba-cli-2",
	})
	almacen.Flush()
	almacen.Close()

	// 8. Registros en tabla
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "registros", "--usuario", "admin1", "--formato", "tabla"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("registros tabla falló: %v", err)
	}
	if !strings.Contains(stdout.String(), "prueba-cli-1") || !strings.Contains(stdout.String(), "test query") {
		t.Fatalf("registros tabla salida incorrecta: %s", stdout.String())
	}

	// 9. Registros en json
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "registros", "--formato", "json"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("registros json falló: %v", err)
	}
	var regsJSON []cuentas.Registro
	if err := json.Unmarshal(stdout.Bytes(), &regsJSON); err != nil || len(regsJSON) != 2 {
		t.Fatalf("registros json inválido: %v (len=%d) salida: %s", err, len(regsJSON), stdout.String())
	}

	// 10. Registros en csv
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "registros", "--formato", "csv"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("registros csv falló: %v", err)
	}
	if !strings.Contains(stdout.String(), "id,usuario,momento,endpoint") || !strings.Contains(stdout.String(), "prueba-cli-1") {
		t.Fatalf("registros csv salida incorrecta: %s", stdout.String())
	}

	// 11. Resumen en tabla
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "resumen"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("resumen falló: %v", err)
	}
	outResumen := stdout.String()
	if !strings.Contains(outResumen, "admin1") || !strings.Contains(outResumen, "TOTAL") {
		t.Fatalf("resumen salida incorrecta: %s", outResumen)
	}

	// 12. Resumen en json
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "resumen", "--formato", "json"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("resumen json falló: %v", err)
	}
	var resumenJSON []cuentas.ResumenUsuario
	if err := json.Unmarshal(stdout.Bytes(), &resumenJSON); err != nil || len(resumenJSON) != 1 {
		t.Fatalf("resumen json inválido: %v", err)
	}
	if resumenJSON[0].Usuario != "admin1" || resumenJSON[0].TotalPruebas != 2 || resumenJSON[0].Fallos != 1 {
		t.Fatalf("métricas de resumen incorrectas: %+v", resumenJSON[0])
	}

	// 13. Resumen en csv
	stdout.Reset()
	stderr.Reset()
	err = run([]string{"--db", dbPath, "resumen", "--formato", "csv"}, &stdout, &stderr)
	if err != nil {
		t.Fatalf("resumen csv falló: %v", err)
	}
	if !strings.Contains(stdout.String(), "usuario,rol,total_pruebas,fallos") || !strings.Contains(stdout.String(), "admin1") {
		t.Fatalf("resumen csv incorrecto: %s", stdout.String())
	}
}

func TestCLIErroresYAyuda(t *testing.T) {
	var stdout, stderr bytes.Buffer

	// Sin subcomando
	if err := run([]string{}, &stdout, &stderr); err == nil {
		t.Fatal("se esperaba error sin subcomando")
	}

	// Subcomando desconocido
	stdout.Reset()
	stderr.Reset()
	if err := run([]string{"no-existe"}, &stdout, &stderr); err == nil {
		t.Fatal("se esperaba error con subcomando desconocido")
	}

	// Ayuda
	stdout.Reset()
	stderr.Reset()
	if err := run([]string{"ayuda"}, &stdout, &stderr); err != nil || !strings.Contains(stdout.String(), "Uso:") {
		t.Fatalf("ayuda falló: %v %s", err, stdout.String())
	}

	// Versión
	stdout.Reset()
	stderr.Reset()
	if err := run([]string{"--version"}, &stdout, &stderr); err != nil || strings.TrimSpace(stdout.String()) != "dev" {
		t.Fatalf("version falló: %v %s", err, stdout.String())
	}

	// parseDesde
	tVal, err := parseDesde("24h")
	if err != nil || time.Since(tVal) < 23*time.Hour {
		t.Fatalf("parseDesde 24h falló: %v %v", tVal, err)
	}
	tVal, err = parseDesde("7d")
	if err != nil || time.Since(tVal) < 6*24*time.Hour {
		t.Fatalf("parseDesde 7d falló: %v %v", tVal, err)
	}
	tVal, err = parseDesde("2026-11-10")
	if err != nil || tVal.Year() != 2026 {
		t.Fatalf("parseDesde fecha falló: %v %v", tVal, err)
	}
	if _, err := parseDesde("invalida"); err == nil {
		t.Fatal("fecha inválida debió fallar")
	}
}
