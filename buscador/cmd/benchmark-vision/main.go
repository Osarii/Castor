package main

import (
	"bytes"
	"context"
	"encoding/json"
	"flag"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"time"

	"orchestor/buscador/internal/ollama"
	"orchestor/buscador/internal/vision"
)

type caso struct {
	Imagen   string   `json:"imagen"`
	Esperado []string `json:"esperado"`
	SinError bool     `json:"sin_error"`
	datos    []byte
}

type muestra struct {
	Imagen     string  `json:"imagen"`
	Repeticion int     `json:"repeticion"`
	Coincide   bool    `json:"coincide"`
	DuracionMS float64 `json:"duracion_ms"`
	CargaMS    float64 `json:"carga_ms"`
	Error      string  `json:"error,omitempty"`
}

type estadoCanal struct {
	Usado  bool   `json:"usado"`
	Motivo string `json:"motivo,omitempty"`
}

type medicionBusqueda struct {
	DuracionMS float64                `json:"duracion_ms"`
	EstadoHTTP int                    `json:"estado_http,omitempty"`
	Canales    map[string]estadoCanal `json:"canales,omitempty"`
	Error      string                 `json:"error,omitempty"`
}

type informe struct {
	Modelo             string             `json:"modelo"`
	Muestras           []muestra          `json:"muestras"`
	BusquedaSola       []medicionBusqueda `json:"busqueda_sola,omitempty"`
	BusquedaConCaptura []medicionBusqueda `json:"busqueda_con_captura,omitempty"`
}

var corteConGuion = regexp.MustCompile(`-[\t ]*\r?\n[\t ]*`)

func coincide(c caso, r vision.Resultado) bool {
	if c.SinError {
		return r.SinError
	}
	if r.SinError {
		return false
	}
	texto := strings.Join(strings.Fields(corteConGuion.ReplaceAllString(r.Texto, "-")), " ")
	for _, fragmento := range c.Esperado {
		if !strings.Contains(texto, strings.Join(strings.Fields(fragmento), " ")) {
			return false
		}
	}
	return true
}

func cargarCasos(path string) ([]caso, error) {
	datos, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var casos []caso
	if err := json.Unmarshal(datos, &casos); err != nil {
		return nil, err
	}
	if len(casos) == 0 {
		return nil, fmt.Errorf("el manifiesto no contiene casos")
	}
	for i := range casos {
		c := &casos[i]
		if c.Imagen == "" || c.SinError == (len(c.Esperado) > 0) {
			return nil, fmt.Errorf("caso %d: indicá imagen y esperado o sin_error", i+1)
		}
		for _, esperado := range c.Esperado {
			if strings.TrimSpace(esperado) == "" {
				return nil, fmt.Errorf("caso %d: fragmento esperado vacío", i+1)
			}
		}
		archivo := c.Imagen
		if !filepath.IsAbs(archivo) {
			archivo = filepath.Join(filepath.Dir(path), archivo)
		}
		c.datos, err = os.ReadFile(archivo)
		if err != nil {
			return nil, err
		}
		tipo := http.DetectContentType(c.datos)
		if len(c.datos) > 5*1024*1024 || (tipo != "image/png" && tipo != "image/jpeg" && tipo != "image/webp") {
			return nil, fmt.Errorf("caso %d: se requiere PNG, JPEG o WebP de hasta 5 MiB", i+1)
		}
	}
	return casos, nil
}

func buscar(httpClient *http.Client, base, consulta string) medicionBusqueda {
	body, _ := json.Marshal(map[string]any{"texto": consulta, "k": 5})
	start := time.Now()
	res, err := httpClient.Post(base+"/search", "application/json", bytes.NewReader(body))
	result := medicionBusqueda{}
	if err != nil {
		result.Error = err.Error()
	} else {
		result.EstadoHTTP = res.StatusCode
		if res.StatusCode == http.StatusOK {
			var datos struct {
				Canales map[string]estadoCanal `json:"canales"`
			}
			if err := json.NewDecoder(res.Body).Decode(&datos); err != nil {
				result.Error = err.Error()
			}
			result.Canales = datos.Canales
		}
		res.Body.Close()
	}
	result.DuracionMS = float64(time.Since(start)) / float64(time.Millisecond)
	return result
}

func medir(client *vision.Client, c caso, repeticion int) muestra {
	start := time.Now()
	r, err := client.Extraer(context.Background(), c.datos)
	m := muestra{
		Imagen: c.Imagen, Repeticion: repeticion, DuracionMS: r.DuracionMS,
		CargaMS: float64(r.Carga) / float64(time.Millisecond),
	}
	if err != nil {
		m.Error = err.Error()
		m.DuracionMS = float64(time.Since(start)) / float64(time.Millisecond)
		return m
	}
	m.Coincide = coincide(c, r)
	return m
}

func run(args []string, out io.Writer) error {
	flags := flag.NewFlagSet("benchmark-vision", flag.ContinueOnError)
	manifest := flags.String("casos", "", "Manifiesto JSON de capturas y resultados esperados")
	base := flags.String("ollama", ollama.DefaultBase, "URL de Ollama")
	modelos := flags.String("modelos", vision.DefaultModel+",qwen3-vl:4b", "Modelos separados por coma")
	rep := flags.Int("repeticiones", 2, "Veces que se procesa cada captura por modelo")
	keep := flags.String("keep-alive", vision.DefaultKeepAlive, "Permanencia del modelo de visión")
	buscador := flags.String("buscador", "", "URL opcional de Castor para medir /search")
	consulta := flags.String("consulta", "connect ECONNREFUSED 127.0.0.1:5432", "Consulta de búsqueda a medir")
	if err := flags.Parse(args); err != nil {
		return err
	}
	if *manifest == "" || *rep < 1 || flags.NArg() != 0 {
		return fmt.Errorf("indicá -casos y al menos una repetición")
	}
	if *buscador != "" {
		if err := ollama.ValidarBase(*buscador); err != nil {
			return fmt.Errorf("buscador: %w", err)
		}
		if strings.TrimSpace(*consulta) == "" {
			return fmt.Errorf("indicá una consulta de búsqueda")
		}
	}
	casos, err := cargarCasos(*manifest)
	if err != nil {
		return err
	}
	timeout, _, err := vision.Entorno()
	if err != nil {
		return err
	}
	httpClient := &http.Client{
		Timeout:       10 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}

	var resultados []informe
	for _, modelo := range strings.Split(*modelos, ",") {
		modelo = strings.TrimSpace(modelo)
		client, err := vision.New(*base, modelo, timeout, *keep)
		if err != nil {
			return err
		}
		resultado := informe{Modelo: modelo}
		for n := 1; n <= *rep; n++ {
			for _, c := range casos {
				resultado.Muestras = append(resultado.Muestras, medir(client, c, n))
			}
		}
		if *buscador != "" {
			for range 5 {
				resultado.BusquedaSola = append(resultado.BusquedaSola, buscar(httpClient, *buscador, *consulta))
			}
			for _, c := range casos {
				done := make(chan muestra, 1)
				go func() { done <- medir(client, c, *rep+1) }()
				select {
				case m := <-done:
					resultado.Muestras = append(resultado.Muestras, m)
				case <-time.After(100 * time.Millisecond):
					resultado.BusquedaConCaptura = append(resultado.BusquedaConCaptura, buscar(httpClient, *buscador, *consulta))
					resultado.Muestras = append(resultado.Muestras, <-done)
				}
			}
		}
		resultados = append(resultados, resultado)
	}

	encoder := json.NewEncoder(out)
	encoder.SetIndent("", "  ")
	return encoder.Encode(resultados)
}

func main() {
	if err := run(os.Args[1:], os.Stdout); err != nil {
		if err == flag.ErrHelp {
			return
		}
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
