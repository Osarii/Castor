package main

import (
	"testing"
	"time"
)

func TestDefaultOptionsAndRerankerEnvironment(t *testing.T) {
	t.Setenv("CASTOR_RERANKER", "")
	c, err := configuration(nil)
	if err != nil || c.Modelo != "bge-m3" || c.Reranker != "" || c.Base != "http://127.0.0.1:11434" {
		t.Fatal(c, err)
	}
	opt := c.opcionesBusqueda()
	if opt.Modelo != "bge-m3" || !opt.StopWords || !opt.LexicoAndPrimero || opt.Reranker != nil || opt.RerankTopN != 30 || opt.RerankMaxRunas != 700 || opt.RerankTimeout != 3*time.Second {
		t.Fatal(opt)
	}
	t.Setenv("CASTOR_RERANKER", "http://127.0.0.1:11435/v1/rerank")
	c, err = configuration(nil)
	if err != nil || c.Reranker != "http://127.0.0.1:11435/v1/rerank" {
		t.Fatal(c, err)
	}
	c, err = configuration([]string{"-modelo", "nomic-embed-text", "-reranker", "", "-sin-semantica"})
	if err != nil || c.Reranker != "" || c.Modelo != "nomic-embed-text" || !c.Disabled {
		t.Fatal(c, err)
	}
}
