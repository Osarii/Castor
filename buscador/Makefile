VERSION ?= $(shell git describe --tags --always --dirty)
COMMANDS := exportar enriquecer embeddings buscar servidor votos castor-cuentas
RELEASE_DIR := dist/castor-buscador-$(VERSION)-darwin-amd64

.PHONY: test vet build release clean $(COMMANDS) benchmark cuentas

cuentas: castor-cuentas

test:
	CGO_ENABLED=1 go test -race -tags sqlite_fts5 ./...

vet:
	CGO_ENABLED=1 go vet -tags sqlite_fts5 ./...

build:
	mkdir -p bin
	@set -e; for command in $(COMMANDS); do CGO_ENABLED=1 go build -tags sqlite_fts5 -ldflags "-X main.version=$(VERSION)" -o "bin/$$command" "./cmd/$$command"; done

$(COMMANDS):
	mkdir -p bin
	CGO_ENABLED=1 go build -tags sqlite_fts5 -ldflags "-X main.version=$(VERSION)" -o bin/$@ ./cmd/$@

benchmark:
	mkdir -p bin
	CGO_ENABLED=1 go build -tags sqlite_fts5 -o bin/benchmark ./cmd/benchmark

release:
	mkdir -p "$(RELEASE_DIR)/api" "$(RELEASE_DIR)/datos"
	@set -e; for command in $(COMMANDS); do CGO_ENABLED=1 GOOS=darwin GOARCH=amd64 go build -tags sqlite_fts5 -trimpath -ldflags "-s -w -X main.version=$(VERSION)" -o "$(RELEASE_DIR)/$$command" "./cmd/$$command"; done
	cp README.md "$(RELEASE_DIR)/README.md"
	cp LEEME.md "$(RELEASE_DIR)/LEEME.md"
	cp api/openapi.yaml "$(RELEASE_DIR)/api/openapi.yaml"
	cp datos/descripciones-es.jsonl "$(RELEASE_DIR)/datos/descripciones-es.jsonl"
	cd "$(RELEASE_DIR)" && LC_ALL=C shasum -a 256 LEEME.md README.md api/openapi.yaml buscar castor-cuentas datos/descripciones-es.jsonl embeddings enriquecer exportar servidor votos > SHA256SUMS
	LC_ALL=C tar -czf "$(RELEASE_DIR).tar.gz" -C dist "castor-buscador-$(VERSION)-darwin-amd64"

clean:
	rm -rf bin dist
