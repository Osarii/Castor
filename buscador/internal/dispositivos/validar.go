package dispositivos

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"

	"orchestor/buscador/internal/contrato"
)

// ValidarLatido comprueba que el JSON de latido contenga id, nombre y sistema válidos y sin campos extra.
func ValidarLatido(raw []byte) (EntradaLatido, error) {
	var mapa map[string]any
	if err := json.Unmarshal(raw, &mapa); err != nil {
		return EntradaLatido{}, fmt.Errorf("JSON inválido: %w", err)
	}
	if mapa == nil {
		return EntradaLatido{}, fmt.Errorf("el cuerpo debe ser un objeto JSON")
	}
	for _, campo := range []string{"id", "nombre", "sistema"} {
		val, existe := mapa[campo]
		if !existe {
			return EntradaLatido{}, fmt.Errorf("falta campo requerido: %s", campo)
		}
		if val == nil {
			return EntradaLatido{}, fmt.Errorf("el campo %s no puede ser null", campo)
		}
	}

	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.DisallowUnknownFields()
	var entrada EntradaLatido
	if err := dec.Decode(&entrada); err != nil {
		return EntradaLatido{}, fmt.Errorf("estructura o campo desconocido: %w", err)
	}
	if err := dec.Decode(new(any)); err != io.EOF {
		return EntradaLatido{}, fmt.Errorf("contenido adicional tras el objeto JSON")
	}
	if !contrato.EsTextoNoBlanco(entrada.ID) {
		return EntradaLatido{}, fmt.Errorf("id es requerido y no puede ser solo espacios")
	}
	if !contrato.EsTextoNoBlanco(entrada.Nombre) {
		return EntradaLatido{}, fmt.Errorf("nombre es requerido y no puede ser solo espacios")
	}
	if !contrato.EsSistemaValido(entrada.Sistema) {
		return EntradaLatido{}, fmt.Errorf("sistema inválido: %q", entrada.Sistema)
	}
	return entrada, nil
}
