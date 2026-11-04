.PHONY: test build embeddings buscar servidor
test:
	CGO_ENABLED=1 go test -race -tags sqlite_fts5 ./...
build:
	CGO_ENABLED=1 go build -tags sqlite_fts5 ./cmd/exportar
embeddings:
	CGO_ENABLED=1 go build -tags sqlite_fts5 ./cmd/embeddings
buscar:
	CGO_ENABLED=1 go build -tags sqlite_fts5 ./cmd/buscar
servidor:
	CGO_ENABLED=1 go build -tags sqlite_fts5 ./cmd/servidor
