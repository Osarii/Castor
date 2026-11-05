package ollama

import (
	"fmt"
	"net/url"
	"os"
	"strings"
	"time"
)

const DefaultKeepAlive = "30m"

func KeepAliveEnv() string {
	if value, ok := os.LookupEnv("CASTOR_OLLAMA_KEEP_ALIVE"); ok {
		return value
	}
	return DefaultKeepAlive
}
func ParseKeepAlive(value string) (any, error) {
	if value == "-1" {
		return -1, nil
	}
	if _, err := time.ParseDuration(value); err != nil {
		return nil, fmt.Errorf("ollama-keep-alive debe ser una duración de Go o -1")
	}
	return value, nil
}
func ValidarBase(base string) error {
	u, err := url.Parse(base)
	if err != nil || u == nil || (u.Scheme != "http" && u.Scheme != "https") || u.Hostname() == "" || u.User != nil || u.Path != "" || u.RawPath != "" || u.RawQuery != "" || u.ForceQuery || u.Fragment != "" || strings.Contains(base, "#") {
		return fmt.Errorf("URL de Ollama inválida: use http:// o https:// con host, sin credenciales, ruta ni query")
	}
	return nil
}
