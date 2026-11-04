.PHONY: test build
test:
	CGO_ENABLED=1 go test -tags sqlite_fts5 ./...
build:
	CGO_ENABLED=1 go build -tags sqlite_fts5 ./cmd/exportar
