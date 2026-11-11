package main

import (
	"context"
	"encoding/csv"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"log/slog"
	"os"
	"strconv"
	"strings"
	"text/tabwriter"
	"time"

	"orchestor/buscador/internal/cuentas"
)

var version = "dev"

func parseDesde(s string) (time.Time, error) {
	s = strings.TrimSpace(s)
	if s == "" {
		return time.Time{}, errors.New("fecha vacía")
	}

	// Manejo de duraciones relativas como 7d
	if strings.HasSuffix(s, "d") {
		diasStr := strings.TrimSuffix(s, "d")
		dias, err := strconv.Atoi(diasStr)
		if err == nil && dias > 0 {
			return time.Now().UTC().Add(-time.Duration(dias) * 24 * time.Hour), nil
		}
	}

	// Duraciones estándar de Go (ej. 24h, 30m, 1h)
	if d, err := time.ParseDuration(s); err == nil {
		return time.Now().UTC().Add(-d), nil
	}

	// Fechas absolutas en RFC3339 o fecha simple
	formatos := []string{
		time.RFC3339Nano,
		time.RFC3339,
		"2006-01-02T15:04:05",
		"2006-01-02 15:04:05",
		"2006-01-02",
	}
	for _, f := range formatos {
		if t, err := time.Parse(f, s); err == nil {
			return t.UTC(), nil
		}
	}
	return time.Time{}, fmt.Errorf("formato de fecha no reconocido: '%s' (use RFC3339, YYYY-MM-DD o duraciones como 24h, 7d)", s)
}

func uso(w io.Writer) {
	fmt.Fprintln(w, `Uso: castor-cuentas [--db <ruta>] <subcomando> [opciones]

Subcomandos disponibles:
  crear <nombre> [--rol admin|probador]   Crea un nuevo usuario e imprime su token una sola vez.
  listar                                  Lista todos los usuarios registrados (sin secretos).
  revocar <nombre>                        Desactiva la cuenta de un usuario.
  rotar <nombre>                          Genera un nuevo token para el usuario e invalida el anterior.
  registros [opciones]                    Muestra el historial de pruebas registradas.
    Opciones:
      --usuario <nombre>                  Filtra por nombre de usuario.
      --desde <fecha|duracion>            Filtra registros desde una fecha (RFC3339, YYYY-MM-DD o 24h, 7d).
      --formato tabla|json|csv            Formato de salida (por defecto: tabla).
      --limite <N>                        Límite de registros a mostrar (por defecto: 500).
  resumen [opciones]                      Muestra un resumen de pruebas por persona, fallos y latencia.
    Opciones:
      --usuario <nombre>                  Filtra por nombre de usuario.
      --desde <fecha|duracion>            Filtra registros desde una fecha.
      --formato tabla|json|csv            Formato de salida (por defecto: tabla).

Variables de entorno:
  CASTOR_CUENTAS_DB                       Ruta a la base de cuentas (por defecto: castor-cuentas.db)`)
}

func run(args []string, stdout, stderr io.Writer) error {
	rutaDB := os.Getenv("CASTOR_CUENTAS_DB")
	if rutaDB == "" {
		rutaDB = "castor-cuentas.db"
	}

	// Procesar flags globales (--db)
	var filtered []string
	for i := 0; i < len(args); i++ {
		if args[i] == "--db" || args[i] == "-db" {
			if i+1 < len(args) {
				rutaDB = args[i+1]
				i++
				continue
			}
			return errors.New("se requiere una ruta tras --db")
		}
		if strings.HasPrefix(args[i], "--db=") || strings.HasPrefix(args[i], "-db=") {
			partes := strings.SplitN(args[i], "=", 2)
			rutaDB = partes[1]
			continue
		}
		filtered = append(filtered, args[i])
	}

	if len(filtered) == 0 {
		uso(stderr)
		return errors.New("se requiere un subcomando")
	}

	subcomando := filtered[0]
	subArgs := filtered[1:]

	if subcomando == "--version" || subcomando == "-version" || subcomando == "version" {
		fmt.Fprintln(stdout, version)
		return nil
	}

	logger := slog.New(slog.NewJSONHandler(io.Discard, nil))
	almacen, err := cuentas.Abrir(rutaDB, logger)
	if err != nil {
		return fmt.Errorf("abrir base de cuentas (%s): %w", rutaDB, err)
	}
	defer almacen.Close()

	ctx := context.Background()

	switch subcomando {
	case "crear":
		return cmdCrear(ctx, almacen, subArgs, stdout)
	case "listar":
		return cmdListar(ctx, almacen, subArgs, stdout)
	case "revocar":
		return cmdRevocar(ctx, almacen, subArgs, stdout)
	case "rotar":
		return cmdRotar(ctx, almacen, subArgs, stdout)
	case "registros":
		return cmdRegistros(ctx, almacen, subArgs, stdout)
	case "resumen":
		return cmdResumen(ctx, almacen, subArgs, stdout)
	case "ayuda", "--help", "-h":
		uso(stdout)
		return nil
	default:
		uso(stderr)
		return fmt.Errorf("subcomando desconocido: %s", subcomando)
	}
}

func cmdCrear(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	rol := string(cuentas.RolProbador)
	var pos []string
	for i := 0; i < len(args); i++ {
		arg := args[i]
		if arg == "--rol" || arg == "-rol" {
			if i+1 < len(args) {
				rol = args[i+1]
				i++
				continue
			}
			return errors.New("se requiere un valor tras --rol")
		}
		if strings.HasPrefix(arg, "--rol=") || strings.HasPrefix(arg, "-rol=") {
			partes := strings.SplitN(arg, "=", 2)
			rol = partes[1]
			continue
		}
		pos = append(pos, arg)
	}

	if len(pos) != 1 {
		return errors.New("uso: castor-cuentas crear <nombre> [--rol admin|probador]")
	}
	nombre := pos[0]

	tokenPlano, hash, err := cuentas.GenerarToken()
	if err != nil {
		return fmt.Errorf("generar token: %w", err)
	}

	usuario, err := a.CrearUsuario(ctx, nombre, cuentas.Rol(rol), hash)
	if err != nil {
		return err
	}

	fmt.Fprintf(stdout, "Usuario creado exitosamente.\n")
	fmt.Fprintf(stdout, "ID:      %d\n", usuario.ID)
	fmt.Fprintf(stdout, "Nombre:  %s\n", usuario.Nombre)
	fmt.Fprintf(stdout, "Rol:     %s\n", usuario.Rol)
	fmt.Fprintf(stdout, "Token:   %s\n\n", tokenPlano)
	fmt.Fprintf(stdout, "IMPORTANTE: Guarde este token ahora. Por motivos de seguridad no se almacena en texto plano y no podrá volver a consultarse.\n")
	return nil
}

func cmdListar(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	usuarios, err := a.ListarUsuarios(ctx)
	if err != nil {
		return err
	}

	if len(usuarios) == 0 {
		fmt.Fprintln(stdout, "No hay usuarios registrados.")
		return nil
	}

	tw := tabwriter.NewWriter(stdout, 0, 4, 2, ' ', 0)
	fmt.Fprintln(tw, "ID\tNOMBRE\tROL\tACTIVO\tCREADO (UTC)\tÚLTIMO USO (UTC)")
	for _, u := range usuarios {
		activoStr := "sí"
		if !u.Activo {
			activoStr = "no (revocado)"
		}
		ultimoStr := "nunca"
		if u.UltimoUso != nil {
			ultimoStr = u.UltimoUso.Format(time.RFC3339)
		}
		creadoStr := u.Creado.Format(time.RFC3339)
		fmt.Fprintf(tw, "%d\t%s\t%s\t%s\t%s\t%s\n", u.ID, u.Nombre, u.Rol, activoStr, creadoStr, ultimoStr)
	}
	return tw.Flush()
}

func cmdRevocar(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	if len(args) != 1 {
		return errors.New("uso: castor-cuentas revocar <nombre>")
	}
	nombre := args[0]
	if err := a.RevocarUsuario(ctx, nombre); err != nil {
		return err
	}
	fmt.Fprintf(stdout, "Usuario '%s' revocado correctamente.\n", nombre)
	return nil
}

func cmdRotar(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	if len(args) != 1 {
		return errors.New("uso: castor-cuentas rotar <nombre>")
	}
	nombre := args[0]

	tokenPlano, nuevoHash, err := cuentas.GenerarToken()
	if err != nil {
		return fmt.Errorf("generar nuevo token: %w", err)
	}

	if err := a.RotarToken(ctx, nombre, nuevoHash); err != nil {
		return err
	}

	fmt.Fprintf(stdout, "Token rotado exitosamente para el usuario '%s'.\n", nombre)
	fmt.Fprintf(stdout, "Nuevo token: %s\n\n", tokenPlano)
	fmt.Fprintf(stdout, "IMPORTANTE: Guarde este token ahora. El token anterior ha quedado invalidado.\n")
	return nil
}

func cmdRegistros(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	fs := flag.NewFlagSet("registros", flag.ContinueOnError)
	fs.SetOutput(io.Discard)
	usuario := fs.String("usuario", "", "Filtrar por nombre de usuario")
	desdeStr := fs.String("desde", "", "Filtrar registros desde una fecha o duración (ej. 24h, 7d, RFC3339)")
	formato := fs.String("formato", "tabla", "Formato de salida (tabla, json, csv)")
	limite := fs.Int("limite", 500, "Límite de registros")
	if err := fs.Parse(args); err != nil {
		return err
	}

	filtro := cuentas.FiltroRegistros{
		Usuario: strings.TrimSpace(*usuario),
		Limite:  *limite,
	}

	if strings.TrimSpace(*desdeStr) != "" {
		t, err := parseDesde(*desdeStr)
		if err != nil {
			return err
		}
		filtro.Desde = &t
	}

	registros, err := a.ListarRegistros(ctx, filtro)
	if err != nil {
		return err
	}

	switch strings.ToLower(*formato) {
	case "json":
		enc := json.NewEncoder(stdout)
		enc.SetIndent("", "  ")
		return enc.Encode(registros)

	case "csv":
		cw := csv.NewWriter(stdout)
		_ = cw.Write([]string{"id", "usuario", "momento", "endpoint", "metodo", "estado", "latencia_ms", "bytes", "resumen", "prueba"})
		for _, r := range registros {
			_ = cw.Write([]string{
				strconv.FormatInt(r.ID, 10),
				r.Usuario,
				r.Momento.Format(time.RFC3339),
				r.Endpoint,
				r.Metodo,
				strconv.Itoa(r.Estado),
				fmt.Sprintf("%.2f", r.LatenciaMS),
				strconv.FormatInt(r.Bytes, 10),
				r.Resumen,
				r.Prueba,
			})
		}
		cw.Flush()
		return cw.Error()

	case "tabla":
		if len(registros) == 0 {
			fmt.Fprintln(stdout, "No hay registros que coincidan con los criterios.")
			return nil
		}
		tw := tabwriter.NewWriter(stdout, 0, 4, 2, ' ', 0)
		fmt.Fprintln(tw, "ID\tMOMENTO (UTC)\tUSUARIO\tMÉTODO\tENDPOINT\tESTADO\tLAT (MS)\tBYTES\tPRUEBA\tRESUMEN")
		for _, r := range registros {
			fmt.Fprintf(tw, "%d\t%s\t%s\t%s\t%s\t%d\t%.2f\t%d\t%s\t%s\n",
				r.ID,
				r.Momento.Format(time.RFC3339),
				r.Usuario,
				r.Metodo,
				r.Endpoint,
				r.Estado,
				r.LatenciaMS,
				r.Bytes,
				r.Prueba,
				r.Resumen,
			)
		}
		return tw.Flush()

	default:
		return fmt.Errorf("formato no reconocido: '%s' (use tabla, json o csv)", *formato)
	}
}

func cmdResumen(ctx context.Context, a *cuentas.Almacen, args []string, stdout io.Writer) error {
	fs := flag.NewFlagSet("resumen", flag.ContinueOnError)
	fs.SetOutput(io.Discard)
	usuario := fs.String("usuario", "", "Filtrar por nombre de usuario")
	desdeStr := fs.String("desde", "", "Filtrar registros desde una fecha o duración")
	formato := fs.String("formato", "tabla", "Formato de salida (tabla, json, csv)")
	if err := fs.Parse(args); err != nil {
		return err
	}

	filtro := cuentas.FiltroRegistros{
		Usuario: strings.TrimSpace(*usuario),
	}
	if strings.TrimSpace(*desdeStr) != "" {
		t, err := parseDesde(*desdeStr)
		if err != nil {
			return err
		}
		filtro.Desde = &t
	}

	resumen, err := a.Resumen(ctx, filtro)
	if err != nil {
		return err
	}

	switch strings.ToLower(*formato) {
	case "json":
		enc := json.NewEncoder(stdout)
		enc.SetIndent("", "  ")
		return enc.Encode(resumen)

	case "csv":
		cw := csv.NewWriter(stdout)
		_ = cw.Write([]string{"usuario", "rol", "total_pruebas", "fallos", "latencia_media_ms", "ultima_prueba"})
		for _, item := range resumen {
			ultimaStr := ""
			if item.UltimaPrueba != nil {
				ultimaStr = item.UltimaPrueba.Format(time.RFC3339)
			}
			_ = cw.Write([]string{
				item.Usuario,
				string(item.Rol),
				strconv.FormatInt(item.TotalPruebas, 10),
				strconv.FormatInt(item.Fallos, 10),
				fmt.Sprintf("%.2f", item.LatenciaMediaMS),
				ultimaStr,
			})
		}
		cw.Flush()
		return cw.Error()

	case "tabla":
		if len(resumen) == 0 {
			fmt.Fprintln(stdout, "No hay datos de pruebas registrados.")
			return nil
		}
		tw := tabwriter.NewWriter(stdout, 0, 4, 2, ' ', 0)
		fmt.Fprintln(tw, "USUARIO\tROL\tPRUEBAS\tFALLOS\tLAT MEDIA (MS)\tÚLTIMA PRUEBA (UTC)")

		var granTotalPruebas int64
		var granTotalFallos int64
		var sumaLatenciaPonderada float64

		for _, item := range resumen {
			ultimaStr := "nunca"
			if item.UltimaPrueba != nil {
				ultimaStr = item.UltimaPrueba.Format(time.RFC3339)
			}
			fmt.Fprintf(tw, "%s\t%s\t%d\t%d\t%.2f\t%s\n",
				item.Usuario, item.Rol, item.TotalPruebas, item.Fallos, item.LatenciaMediaMS, ultimaStr)

			granTotalPruebas += item.TotalPruebas
			granTotalFallos += item.Fallos
			sumaLatenciaPonderada += item.LatenciaMediaMS * float64(item.TotalPruebas)
		}

		latenciaTotalMedia := 0.0
		if granTotalPruebas > 0 {
			latenciaTotalMedia = sumaLatenciaPonderada / float64(granTotalPruebas)
		}
		fmt.Fprintln(tw, "\t\t\t\t\t")
		fmt.Fprintf(tw, "TOTAL\t-\t%d\t%d\t%.2f\t-\n", granTotalPruebas, granTotalFallos, latenciaTotalMedia)
		return tw.Flush()

	default:
		return fmt.Errorf("formato no reconocido: '%s' (use tabla, json o csv)", *formato)
	}
}

func main() {
	if err := run(os.Args[1:], os.Stdout, os.Stderr); err != nil {
		fmt.Fprintf(os.Stderr, "Error: %s\n", err)
		os.Exit(1)
	}
}
