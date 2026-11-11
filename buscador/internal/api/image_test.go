package api

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"image"
	"image/color"
	"image/gif"
	"image/jpeg"
	"image/png"
	"io"
	"log/slog"
	"mime/multipart"
	"net/http"
	"net/http/httptest"
	"orchestor/buscador/internal/vision"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"
)

func pngImage(t *testing.T, width, height int) []byte {
	t.Helper()
	var b bytes.Buffer
	if err := png.Encode(&b, image.NewRGBA(image.Rect(0, 0, width, height))); err != nil {
		t.Fatal(err)
	}
	return b.Bytes()
}
func upload(h http.Handler, data []byte, name string, extra bool) *httptest.ResponseRecorder {
	var body bytes.Buffer
	form := multipart.NewWriter(&body)
	part, _ := form.CreateFormFile("imagen", name)
	part.Write(data)
	if extra {
		form.WriteField("otro", "secret")
	}
	form.Close()
	return request(h, "POST", "/imagen/texto", body.String(), form.FormDataContentType())
}
func visionHandler(t *testing.T, fake *httptest.Server, timeout time.Duration, logger *slog.Logger) http.Handler {
	t.Helper()
	client, err := vision.New(fake.URL, vision.DefaultModel, timeout)
	if err != nil {
		t.Fatal(err)
	}
	if logger == nil {
		logger = discardLogger()
	}
	return Nuevo(nil, nil, Opciones{Vision: client, Logger: logger})
}
func TestImageTypesErrorsAndPrivacy(t *testing.T) {
	pngData := append(pngImage(t, 2, 2), []byte("PRIVATE_IMAGE_SENTINEL")...)
	var jpegData bytes.Buffer
	if err := jpeg.Encode(&jpegData, image.NewRGBA(image.Rect(0, 0, 2, 2)), nil); err != nil {
		t.Fatal(err)
	}
	webpData, err := os.ReadFile("testdata/pequena.webp")
	if err != nil {
		t.Fatal(err)
	}
	var gifData bytes.Buffer
	paletted := image.NewPaletted(image.Rect(0, 0, 2, 2), color.Palette{color.Black, color.White})
	if err := gif.Encode(&gifData, paletted, nil); err != nil {
		t.Fatal(err)
	}
	var calls atomic.Int32
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		calls.Add(1)
		var req struct{ Messages []struct{ Images []string } }
		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			t.Error(err)
		}
		if len(req.Messages) != 1 || len(req.Messages[0].Images) != 1 {
			t.Error("missing image")
		}
		json.NewEncoder(w).Encode(map[string]any{"message": map[string]string{"content": "npm ERR! ERESOLVE"}})
	}))
	defer fake.Close()
	var logs bytes.Buffer
	h := visionHandler(t, fake, time.Second, slog.New(slog.NewJSONHandler(&logs, nil)))
	contract := loadContract(t)
	for _, tc := range []struct {
		name   string
		data   []byte
		status int
	}{
		{"png", pngData, 200}, {"png-renamed.jpg", pngData, 200}, {"jpeg", jpegData.Bytes(), 200}, {"webp", webpData, 200}, {"gif", gifData.Bytes(), 415}, {"text", []byte("not an image"), 415}, {"6MB", bytes.Repeat([]byte("x"), 6*1024*1024), 413}, {"dimensions", pngImage(t, 5000, 10), 400}, {"corrupt", pngData[:16], 400}, {"truncated", pngImage(t, 2, 2)[:40], 400}, {"empty", nil, 400},
	} {
		t.Run(tc.name, func(t *testing.T) {
			response := upload(h, tc.data, tc.name, false)
			security(t, response)
			if response.Code != tc.status {
				t.Fatal(response.Code, response.Body.String())
			}
			schema := "Error"
			if tc.status == 200 {
				schema = "TextoImagen"
			}
			contract.validate(t, schema, response.Body.Bytes())
		})
	}
	if calls.Load() != 4 {
		t.Fatal("invalid images reached Ollama", calls.Load())
	}
	if bytes.Contains(logs.Bytes(), []byte("PRIVATE_IMAGE_SENTINEL")) || bytes.Contains(logs.Bytes(), []byte(base64.StdEncoding.EncodeToString(pngData))) || bytes.Contains(logs.Bytes(), []byte("npm ERR! ERESOLVE")) {
		t.Fatal("image or extracted text leaked into logs")
	}
	for _, line := range bytes.Split(bytes.TrimSpace(logs.Bytes()), []byte("\n")) {
		var record map[string]any
		if err := json.Unmarshal(line, &record); err != nil {
			t.Fatal(err)
		}
		for _, key := range []string{"imagen_bytes", "imagen_tipo", "imagen_ancho", "imagen_alto", "dur_ms", "estado"} {
			if _, ok := record[key]; !ok {
				t.Error("missing image metadata", key)
			}
		}
		if _, ok := record["texto_sha256"]; ok {
			t.Fatal("image log contains query fields")
		}
	}
	if response := upload(h, pngData, "extra", true); response.Code != 400 {
		t.Fatal("extra field accepted")
	}
	for _, tc := range []struct {
		method, body, media string
		status              int
	}{{"POST", "", "multipart/form-data; boundary=x", 400}, {"POST", "", "application/json", 415}, {"GET", "", "", 405}} {
		response := request(h, tc.method, "/imagen/texto", tc.body, tc.media)
		if response.Code != tc.status {
			t.Fatal(tc, response.Code)
		}
	}
	// Multipart parsing is streaming, so no uploaded image or filename is written to TMPDIR.
	if temp := t.TempDir(); temp != "" {
		t.Setenv("TMPDIR", temp)
		if response := upload(h, pngData, "private-name.png", false); response.Code != 200 {
			t.Fatal(response.Code)
		}
		entries, err := os.ReadDir(temp)
		if err != nil || len(entries) != 0 {
			t.Fatal("image written to disk", err)
		}
	}
}
func TestImageUnavailableTimeoutAndSemaphore(t *testing.T) {
	data := pngImage(t, 2, 2)
	off := Nuevo(nil, nil, Opciones{Logger: discardLogger()})
	if response := upload(off, data, "image", false); response.Code != 503 {
		t.Fatal(response.Code)
	}
	down := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { http.Error(w, "SECRET model missing", 404) }))
	h := visionHandler(t, down, time.Second, nil)
	if response := upload(h, data, "image", false); response.Code != 503 || strings.Contains(response.Body.String(), "SECRET") {
		t.Fatal(response.Code)
	}
	down.Close()
	if response := upload(h, data, "image", false); response.Code != 503 {
		t.Fatal(response.Code)
	}
	slow := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { io.Copy(io.Discard, r.Body); <-r.Context().Done() }))
	defer slow.Close()
	h = visionHandler(t, slow, 20*time.Millisecond, nil)
	response := upload(h, data, "image", false)
	if response.Code != 504 || !strings.Contains(response.Body.String(), "modelo de visión pudo estar cargándose") || !strings.Contains(response.Body.String(), "Intente de nuevo en unos segundos") {
		t.Fatal(response.Code, response.Body.String())
	}
	loadContract(t).validate(t, "Error", response.Body.Bytes())
	started, release := make(chan struct{}, 2), make(chan struct{})
	var once sync.Once
	defer once.Do(func() { close(release) })
	busy := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		started <- struct{}{}
		select {
		case <-release:
		case <-r.Context().Done():
			return
		}
		fmt.Fprint(w, `{"message":{"content":"SIN_ERROR"}}`)
	}))
	defer busy.Close()
	h = visionHandler(t, busy, time.Second, nil)
	finished := make(chan int, 2)
	for i := 0; i < 2; i++ {
		go func() { finished <- upload(h, data, "image", false).Code }()
	}
	for i := 0; i < 2; i++ {
		select {
		case <-started:
		case <-time.After(time.Second):
			t.Fatal("vision did not start")
		}
	}
	start := time.Now()
	response = upload(h, data, "third", false)
	if response.Code != 503 || response.Header().Get("Retry-After") != "5" || time.Since(start) > 250*time.Millisecond {
		t.Fatal("semaphore not immediate", response.Code)
	}
	// Search has a separate semaphore and remains reachable while vision is saturated.
	if response := request(h, "POST", "/search", `{"texto":"error"}`, "application/json"); response.Header().Get("Retry-After") != "" {
		t.Fatal("shared semaphore")
	}
	once.Do(func() { close(release) })
	for i := 0; i < 2; i++ {
		if code := <-finished; code != 200 {
			t.Fatal(code)
		}
	}
	if response := upload(h, data, "released", false); response.Code != 200 {
		t.Fatal("slot not released")
	}
}
func TestVisionHealthCacheOptionalAndVersion(t *testing.T) {
	db, _ := fixture(t)
	for _, mode := range []string{"off", "down", "missing", "available"} {
		t.Run(mode, func(t *testing.T) {
			var calls atomic.Int32
			fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				calls.Add(1)
				if r.URL.Path != "/api/tags" {
					t.Error("vision health warmed image model")
				}
				model := "other"
				if mode == "available" {
					model = vision.DefaultModel
				}
				json.NewEncoder(w).Encode(map[string]any{"models": []any{map[string]string{"name": model}}})
			}))
			defer fake.Close()
			if mode == "down" {
				fake.Close()
			}
			options := OpcionesSalud{Version: "fixture-release"}
			if mode != "off" {
				client, _ := vision.New(fake.URL, vision.DefaultModel, time.Second)
				options.VisionModelo = vision.DefaultModel
				options.VisionURL = fake.URL
				options.PingVision = client.Ping
			}
			health := NuevaSalud(db, "http://ollama.invalid", func(context.Context) (bool, bool) { return true, true }, options)
			h := Nuevo(nil, health, Opciones{Logger: discardLogger()})
			for i := 0; i < 2; i++ {
				response := request(h, "GET", "/health", "", "")
				loadContract(t).validate(t, "Salud", response.Body.Bytes())
				var out Salud
				if err := json.Unmarshal(response.Body.Bytes(), &out); err != nil || response.Code != 200 || out.Estado != "ok" || out.Version != "fixture-release" {
					t.Fatal(out, err)
				}
				if mode == "off" {
					if out.Vision != nil || strings.Contains(response.Body.String(), `"vision"`) {
						t.Fatal("disabled vision present")
					}
				} else if out.Vision == nil || out.Vision.Disponible != (mode == "available") || out.Vision.Modelo != vision.DefaultModel || out.Vision.URL != fake.URL {
					t.Fatal(out)
				}
			}
			want := int32(1)
			if mode == "off" || mode == "down" {
				want = 0
			}
			if calls.Load() != want {
				t.Fatal("vision Ping not cached", calls.Load())
			}
		})
	}
}
func TestCurlImageFixtureExamples(t *testing.T) {
	curl, err := exec.LookPath("curl")
	if err != nil {
		t.Skip("curl missing")
	}
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/api/tags" {
			fmt.Fprintf(w, `{"models":[{"name":%q}]}`, vision.DefaultModel)
			return
		}
		fmt.Fprint(w, `{"message":{"content":"npm ERR! ERESOLVE"}}`)
	}))
	defer fake.Close()
	db, _ := fixture(t)
	client, _ := vision.New(fake.URL, vision.DefaultModel, time.Second)
	healthy := httptest.NewServer(Nuevo(nil, NuevaSalud(db, fake.URL, func(context.Context) (bool, bool) { return true, true }, OpcionesSalud{VisionURL: fake.URL, VisionModelo: vision.DefaultModel, PingVision: client.Ping}), Opciones{Vision: client, Logger: discardLogger()}))
	defer healthy.Close()
	unavailable := httptest.NewServer(Nuevo(nil, nil, Opciones{Logger: discardLogger()}))
	defer unavailable.Close()
	dir := t.TempDir()
	pngPath := filepath.Join(dir, "fixture.png")
	gifPath := filepath.Join(dir, "fixture.gif")
	os.WriteFile(pngPath, pngImage(t, 2, 2), 0600)
	var gifData bytes.Buffer
	gif.Encode(&gifData, image.NewPaletted(image.Rect(0, 0, 2, 2), color.Palette{color.Black, color.White}), nil)
	os.WriteFile(gifPath, gifData.Bytes(), 0600)
	for _, tc := range []struct {
		base, path string
		code       string
	}{{healthy.URL, pngPath, "200"}, {healthy.URL, gifPath, "415"}, {unavailable.URL, pngPath, "503"}} {
		args := []string{"-sS", "--max-time", "5", "-w", "\n%{http_code}", "-F", "imagen=@" + tc.path, tc.base + "/imagen/texto"}
		out, err := exec.Command(curl, args...).CombinedOutput()
		if err != nil || !strings.HasSuffix(strings.TrimSpace(string(out)), tc.code) {
			t.Fatal("curl image example", err, string(out))
		}
		t.Logf("curl -sS -F 'imagen=@%s' '%s/imagen/texto'\n%s", tc.path, tc.base, out)
	}
	out, err := exec.Command(curl, "-sS", healthy.URL+"/health").CombinedOutput()
	if err != nil {
		t.Fatal(err)
	}
	t.Logf("curl -sS '%s/health'\n%s", healthy.URL, out)
}

func TestImageColdStartScaled(t *testing.T) {
	fake := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		io.Copy(io.Discard, r.Body)
		select {
		case <-time.After(400 * time.Millisecond):
			fmt.Fprint(w, `{"message":{"content":"error después de la carga"}}`)
		case <-r.Context().Done():
		}
	}))
	defer fake.Close()
	// La carga de 40 s y el timeout de 75 s se escalan por 100.
	response := upload(visionHandler(t, fake, vision.DefaultTimeout/100, nil), pngImage(t, 2, 2), "capture.png", false)
	if response.Code != 200 {
		t.Fatal("cold start returned", response.Code, response.Body.String())
	}
	loadContract(t).validate(t, "TextoImagen", response.Body.Bytes())
}
