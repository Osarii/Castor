// Ejecutar desde buscador/: go run /ruta/orchestor/tests/e2e/generar_castor_db.go <db> <db.go>
package main

import (
	"database/sql"
	"fmt"
	"os"
	"strings"

	"github.com/asg017/sqlite-vec-go-bindings/cgo"
	_ "github.com/mattn/go-sqlite3"
)

func main() {
	if len(os.Args) != 3 {
		panic("uso: generar_castor_db <destino> <db.go>")
	}
	source, err := os.ReadFile(os.Args[2])
	if err != nil {
		panic(err)
	}
	parts := strings.SplitN(string(source), "const schema = `", 2)
	if len(parts) != 2 {
		panic("esquema no encontrado")
	}
	schema := strings.SplitN(parts[1], "`", 2)[0]
	vec.Auto()
	db, err := sql.Open("sqlite3", os.Args[1])
	if err != nil {
		panic(err)
	}
	defer db.Close()
	if _, err = db.Exec(schema); err != nil {
		panic(err)
	}
	for i, message := range []string{"Cannot find package axios", "Module not found: left-pad", "ReferenceError: require is not defined", "No such file or directory: config.json"} {
		fingerprint := fmt.Sprintf("sintetico-%d", i+1)
		if _, err = db.Exec("INSERT INTO casos(fingerprint,tool,error_class,error_code,message_normalized,example_sanitized,embedding_text,review_status) VALUES(?,?,?,?,?,?,?,?)", fingerprint, "node", "Error", "ERR_MODULE_NOT_FOUND", message, message, message, "reviewed"); err != nil {
			panic(err)
		}
		if _, err = db.Exec("INSERT INTO soluciones(id,fingerprint,summary_sanitized,locally_reviewed,verified_by_runtime) VALUES(?,?,?,?,?)", fingerprint, fingerprint, "Revisar las dependencias del proyecto", 1, 1); err != nil {
			panic(err)
		}
	}
	fmt.Println("4 casos sintéticos creados")
}
