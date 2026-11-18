package api

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"fmt"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	"orchestor/buscador/internal/feedback"
	"orchestor/buscador/internal/search"
)

func feedbackFixture(t *testing.T, logger *slog.Logger) (http.Handler, *feedback.Almacen, string, *sql.DB) {
	t.Helper()
	db, _ := fixture(t)
	path := filepath.Join(t.TempDir(), "votos.db")
	store, err := feedback.Abrir(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { store.Close() })
	if logger == nil {
		logger = discardLogger()
	}
	h := Nuevo(search.Nuevo(db, nil, search.Opciones{}), NuevaSalud(db, "", func(context.Context) (bool, bool) { return true, true }), Opciones{Votos: store, BaseBusqueda: db, Logger: logger})
	return h, store, path, db
}
func voteBody(id int, funciono bool) string {
	return fmt.Sprintf(`{"solucion_id":"s%d","fingerprint":"%064x","funciono":%t}`, id, id, funciono)
}
func voteRequest(h http.Handler, body string, cookie *http.Cookie, ip, origin string) *httptest.ResponseRecorder {
	r := httptest.NewRequest("POST", "/feedback", strings.NewReader(body))
	r.Header.Set("Content-Type", "application/json")
	if cookie != nil {
		r.AddCookie(cookie)
	}
	if ip != "" {
		r.RemoteAddr = ip
	}
	if origin != "" {
		r.Header.Set("Origin", origin)
	}
	w := httptest.NewRecorder()
	h.ServeHTTP(w, r)
	return w
}
func assertStatus(t *testing.T, w *httptest.ResponseRecorder, status int) {
	t.Helper()
	if w.Code != status {
		t.Fatalf("status=%d want=%d: %s", w.Code, status, w.Body.String())
	}
	security(t, w)
	schema := "Error"
	if status == 200 {
		schema = "Feedback"
	}
	loadContract(t).validate(t, schema, w.Body.Bytes())
}
func TestFeedbackVotesCookiePrivacyAndDuplicate(t *testing.T) {
	var logs bytes.Buffer
	h, store, path, db := feedbackFixture(t, slog.New(slog.NewJSONHandler(&logs, nil)))
	w := voteRequest(h, voteBody(1, true), nil, "198.51.100.77:1234", "")
	assertStatus(t, w, 200)
	var total struct {
		SolucionID              string `json:"solucion_id"`
		Confirmations, Failures int
	}
	if err := json.Unmarshal(w.Body.Bytes(), &total); err != nil || total.SolucionID != "s1" || total.Confirmations != 2 || total.Failures != 0 {
		t.Fatal(total, err)
	}
	cookies := w.Result().Cookies()
	if len(cookies) != 1 {
		t.Fatal("missing anonymous cookie")
	}
	cookie := cookies[0]
	if cookie.Name != cookieVotante || len(cookie.Value) != 32 || !cookie.HttpOnly || cookie.SameSite != http.SameSiteStrictMode || cookie.Path != "/" || cookie.MaxAge != 365*24*60*60 || time.Until(cookie.Expires) < 364*24*time.Hour {
		t.Fatal("wrong cookie attributes")
	}
	assertStatus(t, voteRequest(h, voteBody(1, false), cookie, "198.51.100.77:1234", ""), 409)
	w = voteRequest(h, voteBody(1, false), nil, "198.51.100.78:1234", "")
	assertStatus(t, w, 200)
	if err := json.Unmarshal(w.Body.Bytes(), &total); err != nil || total.Confirmations != 2 || total.Failures != 1 {
		t.Fatal(total, err)
	}
	local, err := store.Totales(context.Background(), []string{"s1"})
	if err != nil || local["s1"].Confirmations != 1 || local["s1"].Failures != 1 {
		t.Fatal(local, err)
	}
	read, err := sql.Open("sqlite3", path)
	if err != nil {
		t.Fatal(err)
	}
	defer read.Close()
	var voter string
	if err = read.QueryRow("SELECT votante FROM votos ORDER BY id LIMIT 1").Scan(&voter); err != nil || voter != store.Hash(cookie.Value) || len(voter) != 64 {
		t.Fatal("stored voter must be salted hash", err)
	}
	for _, secret := range []string{cookie.Value, voter, "198.51.100.77", "198.51.100.78"} {
		if strings.Contains(logs.String(), secret) {
			t.Fatal("private identifier in server log")
		}
	}
	for _, suffix := range []string{"", "-wal", "-shm"} {
		raw, err := os.ReadFile(path + suffix)
		if err != nil && !os.IsNotExist(err) {
			t.Fatal(err)
		}
		if bytes.Contains(raw, []byte(cookie.Value)) {
			t.Fatal("cookie plaintext in votes database")
		}
	}
	var baseline int
	if err = db.QueryRow("SELECT confirmations FROM soluciones WHERE id='s1'").Scan(&baseline); err != nil || baseline != 1 {
		t.Fatal("search base modified", err)
	}
	if _, err = db.Exec("UPDATE soluciones SET confirmations=9 WHERE id='s1'"); err == nil {
		t.Fatal("search base is writable")
	}
	w = request(h, "GET", "/health", "", "")
	if w.Code != 200 || !strings.Contains(w.Body.String(), `"feedback":{"disponible":true,"ranking":false}`) {
		t.Fatal(w.Body.String())
	}
	loadContract(t).validate(t, "Salud", w.Body.Bytes())
	store.Close()
	w = voteRequest(h, voteBody(2, true), nil, "198.51.100.79:1234", "")
	assertStatus(t, w, 503)
	w = request(h, "GET", "/health", "", "")
	if !strings.Contains(w.Body.String(), `"feedback":{"disponible":false,"ranking":false}`) {
		t.Fatal(w.Body.String())
	}
}
func TestFeedbackValidationOriginsAndDisabled(t *testing.T) {
	h, _, _, _ := feedbackFixture(t, nil)
	for _, body := range []string{"{", "null", "[]", "{}", `{"solucion_id":"s1","fingerprint":"x"}`, `{"solucion_id":"s1","fingerprint":"x","funciono":null}`, `{"solucion_id":null,"fingerprint":"x","funciono":true}`, `{"solucion_id":"s1","fingerprint":null,"funciono":true}`, `{"solucion_id":1,"fingerprint":"x","funciono":true}`, `{"solucion_id":"s1","fingerprint":"x","funciono":"false"}`, `{"solucion_id":"s1","fingerprint":"x","funciono":1}`, `{"solucion_id":" ","fingerprint":"x","funciono":true}`, `{"solucion_id":"s1","fingerprint":" ","funciono":true}`, `{"solucion_id":"s1","fingerprint":"x","funciono":true,"extra":1}`, voteBody(1, true) + " {}"} {
		t.Run(body, func(t *testing.T) { assertStatus(t, voteRequest(h, body, nil, "", ""), 400) })
	}
	for _, body := range []string{voteBody(999, true), strings.Replace(voteBody(1, true), fmt.Sprintf("%064x", 1), fmt.Sprintf("%064x", 2), 1)} {
		assertStatus(t, voteRequest(h, body, nil, "", ""), 404)
	}
	for _, origin := range []string{"http://evil.com", "null", "http://localhost.evil.com", "http://user@localhost:1234", "http://localhost/path", "http://localhost?x=1", "http://localhost#", "https://localhost:1234"} {
		assertStatus(t, voteRequest(h, voteBody(1, true), nil, "", origin), 403)
	}
	for i, origin := range []string{"http://localhost:5173", "http://127.0.0.1:3000", "http://[::1]:8080", "http://example.com"} {
		assertStatus(t, voteRequest(h, voteBody(1, true), nil, fmt.Sprintf("198.51.100.%d:1234", i+1), origin), 200)
	}
	assertStatus(t, request(h, "POST", "/feedback", strings.Repeat(" ", 16*1024)+voteBody(1, true), "application/json"), 413)
	assertStatus(t, request(h, "POST", "/feedback", voteBody(1, true), "text/plain"), 415)
	assertStatus(t, request(h, "GET", "/feedback", "", ""), 405)
	w := request(h, "OPTIONS", "/feedback", "", "")
	if w.Code != 204 || !strings.Contains(w.Header().Get("Allow"), "POST") {
		t.Fatal(w.Code, w.Header())
	}
	disabled, _ := testHandler(t, nil, Opciones{})
	assertStatus(t, voteRequest(disabled, voteBody(1, true), nil, "", ""), 503)
	health := request(disabled, "GET", "/health", "", "")
	if !strings.Contains(health.Body.String(), `"feedback":{"disponible":false,"ranking":false}`) {
		t.Fatal(health.Body.String())
	}
}
func TestFeedbackRateLimits(t *testing.T) {
	for _, kind := range []string{"voter", "ip"} {
		t.Run(kind, func(t *testing.T) {
			h, _, _, _ := feedbackFixture(t, nil)
			cookie := &http.Cookie{Name: cookieVotante, Value: "00112233445566778899aabbccddeeff"}
			for i := 0; i < 11; i++ {
				id := i + 7
				ip := fmt.Sprintf("198.51.100.%d:1234", i+1)
				c := cookie
				if kind == "ip" {
					ip = "198.51.100.80:1234"
					c = nil
				}
				w := voteRequest(h, voteBody(id, true), c, ip, "")
				want := 200
				if i == 10 {
					want = 429
					n, err := strconv.Atoi(w.Header().Get("Retry-After"))
					if err != nil || n < 1 || n > 60 {
						t.Fatal("missing Retry-After")
					}
				}
				assertStatus(t, w, want)
			}
		})
	}
	var limit limiteVotos
	now := time.Now()
	for i := 0; i < 10; i++ {
		if limit.permitir("v", "ip", now) != 0 {
			t.Fatal("early limit")
		}
	}
	if limit.permitir("v", "newip", now) != 60 || limit.permitir("newv", "ip", now) != 60 || limit.permitir("v", "ip", now.Add(time.Minute)) != 0 {
		t.Fatal("window or combined limit broken")
	}
}
func TestFeedbackSemaphore(t *testing.T) {
	h, _, _, _ := feedbackFixture(t, nil)
	handler := h.(*handler)
	for i := 0; i < cap(handler.slots); i++ {
		handler.slots <- struct{}{}
	}
	w := voteRequest(h, voteBody(1, true), nil, "", "")
	assertStatus(t, w, 503)
	if w.Header().Get("Retry-After") != "1" {
		t.Fatal("shared semaphore not applied")
	}
	for len(handler.slots) > 0 {
		<-handler.slots
	}
	assertStatus(t, voteRequest(h, voteBody(1, true), nil, "", ""), 200)
}
func TestFeedbackConcurrent50(t *testing.T) {
	h, store, _, _ := feedbackFixture(t, nil)
	// Los votantes usan IP distintas para medir concurrencia sin activar el límite por IP.
	h.(*handler).slots = make(chan struct{}, 50)
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := 0; i < 50; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			<-start
			cookie := &http.Cookie{Name: cookieVotante, Value: fmt.Sprintf("%032x", i+1)}
			w := voteRequest(h, voteBody(1, true), cookie, fmt.Sprintf("198.51.100.%d:1234", i+1), "")
			if w.Code != 200 {
				t.Errorf("vote %d: %d %s", i, w.Code, w.Body.String())
			}
		}(i)
	}
	close(start)
	wg.Wait()
	totals, err := store.Totales(context.Background(), []string{"s1"})
	if err != nil || totals["s1"].Confirmations != 50 || totals["s1"].Failures != 0 {
		t.Fatal(totals, err)
	}
}
func decodeSearch(t *testing.T, h http.Handler) search.Resultado {
	t.Helper()
	w := request(h, "POST", "/search", `{"texto":"TS2307","k":5}`, "application/json")
	if w.Code != 200 {
		t.Fatal(w.Code, w.Body.String())
	}
	var result search.Resultado
	if err := json.Unmarshal(w.Body.Bytes(), &result); err != nil {
		t.Fatal(err)
	}
	return result
}
func TestFeedbackSearchTotalsOrderAndFallback(t *testing.T) {
	var logs bytes.Buffer
	h, store, _, _ := feedbackFixture(t, slog.New(slog.NewJSONHandler(&logs, nil)))
	before := decodeSearch(t, h)
	var caseIndex int = -1
	for i, c := range before.Casos {
		if c.ID == 1 {
			caseIndex = i
		}
	}
	if caseIndex < 0 || len(before.Casos[caseIndex].Soluciones) != 3 {
		t.Fatal("bad fixture")
	}
	if before.Casos[caseIndex].Soluciones[0].ID != "s31" {
		t.Fatal(before.Casos[caseIndex])
	}
	body := fmt.Sprintf(`{"solucion_id":"s31","fingerprint":"%064x","funciono":false}`, 1)
	assertStatus(t, voteRequest(h, body, nil, "", ""), 200)
	after := decodeSearch(t, h)
	if after.Casos[caseIndex].Soluciones[0].ID != "s32" || after.Casos[caseIndex].Soluciones[1].Failures != 3 {
		t.Fatal(after.Casos[caseIndex].Soluciones)
	}
	for i, c := range before.Casos {
		other := after.Casos[i]
		if c.ID != other.ID || c.Score != other.Score || !reflect.DeepEqual(c.Rangos, other.Rangos) {
			t.Fatal("case ranking changed")
		}
	}
	store.Close()
	fallback := decodeSearch(t, h)
	if !reflect.DeepEqual(fallback.Casos[caseIndex].Soluciones, before.Casos[caseIndex].Soluciones) || !strings.Contains(logs.String(), "No se pudieron leer los votos locales") {
		t.Fatal("missing read fallback")
	}
}
func TestFeedbackCurlFixture(t *testing.T) {
	curl, err := exec.LookPath("curl")
	if err != nil {
		t.Fatal("curl requerido para la evidencia local")
	}
	h, _, _, _ := feedbackFixture(t, nil)
	server := httptest.NewServer(h)
	defer server.Close()
	jar := filepath.Join(t.TempDir(), "cookies.txt")
	body := voteBody(1, true)
	for i := 0; i < 3; i++ {
		endpoint := "/feedback"
		data := body
		if i == 2 {
			endpoint = "/search"
			data = `{"texto":"TS2307","k":1}`
		}
		args := []string{"--noproxy", "*", "-sS", "--max-time", "10", "-b", jar, "-c", jar, "-H", "Content-Type: application/json", "-d", data, "-w", "\n%{http_code}", server.URL + endpoint}
		output, err := exec.Command(curl, args...).CombinedOutput()
		if err != nil {
			t.Fatal(err, string(output))
		}
		parts := strings.Split(strings.TrimSpace(string(output)), "\n")
		status := parts[len(parts)-1]
		want := "200"
		if i == 1 {
			want = "409"
		}
		if status != want {
			t.Fatal(string(output))
		}
		if i == 2 {
			var result search.Resultado
			if err = json.Unmarshal([]byte(parts[0]), &result); err != nil {
				t.Fatal(err)
			}
			found := false
			for _, sol := range result.Casos[0].Soluciones {
				if sol.ID == "s1" {
					found = sol.Confirmations == 2
				}
			}
			if !found {
				t.Fatal("search did not show local confirmation")
			}
		}
		t.Logf("curl --noproxy '*' -sS -b <cookiejar-temporal> -c <cookiejar-temporal> -H 'Content-Type: application/json' -d '%s' '%s%s'\n%s", data, server.URL, endpoint, output)
	}
}

func TestMain(m *testing.M) {
	// La configuración del operador nunca debe dirigir pruebas a sus bases ni modelos.
	for _, name := range []string{"CASTOR_VOTOS_DB", "CASTOR_VISION_TIMEOUT", "CASTOR_VISION_NUM_CTX"} {
		os.Unsetenv(name)
	}
	os.Exit(m.Run())
}

// /health: ranking es "ajuste activo" Y base de votos disponible. Mutación
// «quitar && Disponible»: con el ajuste activo pero la base de votos caída,
// ranking debe reportar false.
func TestHealthRankingRequiereBaseDisponible(t *testing.T) {
	// Base cerrada: Disponible es false y por tanto ranking también.
	cerrada, err := feedback.Abrir(filepath.Join(t.TempDir(), "votos.db"))
	if err != nil {
		t.Fatal(err)
	}
	if err := cerrada.Close(); err != nil {
		t.Fatal(err)
	}
	h, _ := testHandler(t, nil, Opciones{Votos: cerrada, RankingVotos: true})
	w := request(h, "GET", "/health", "", "")
	if !strings.Contains(w.Body.String(), `"feedback":{"disponible":false,"ranking":false}`) {
		t.Fatalf("con la base caída ranking debe ser false: %s", w.Body.String())
	}
	// Base operativa con el ajuste activo: ranking true.
	abierta, err := feedback.Abrir(filepath.Join(t.TempDir(), "votos.db"))
	if err != nil {
		t.Fatal(err)
	}
	defer abierta.Close()
	h, _ = testHandler(t, nil, Opciones{Votos: abierta, RankingVotos: true})
	w = request(h, "GET", "/health", "", "")
	if !strings.Contains(w.Body.String(), `"feedback":{"disponible":true,"ranking":true}`) {
		t.Fatalf("con base y ajuste activos ranking debe ser true: %s", w.Body.String())
	}
}
