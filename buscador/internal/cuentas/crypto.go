package cuentas

import (
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
	"strings"
)

// GenerarToken crea un token criptográficamente seguro de 256 bits (32 bytes >= 128 bits requeridos),
// devolviendo el token en texto plano (en formato hexadecimal de 64 caracteres) y su hash SHA-256.
func GenerarToken() (string, string, error) {
	bytes := make([]byte, 32)
	if _, err := rand.Read(bytes); err != nil {
		return "", "", fmt.Errorf("generar bytes aleatorios: %w", err)
	}
	token := hex.EncodeToString(bytes)
	hash := HashToken(token)
	return token, hash, nil
}

// HashToken calcula el hash SHA-256 de un token en texto plano y lo devuelve como cadena hexadecimal.
func HashToken(token string) string {
	sum := sha256.Sum256([]byte(token))
	return hex.EncodeToString(sum[:])
}

// CompararHashes realiza una comparación de dos hashes en tiempo constante para mitigar ataques de tiempo.
func CompararHashes(hash1, hash2 string) bool {
	return subtle.ConstantTimeCompare([]byte(hash1), []byte(hash2)) == 1
}

// ExtraerBearerToken extrae el token del encabezado Authorization con formato "Bearer <token>".
// Si el encabezado no está presente o no tiene el formato esperado, devuelve una cadena vacía.
func ExtraerBearerToken(authHeader string) string {
	authHeader = strings.TrimSpace(authHeader)
	if len(authHeader) < 7 {
		return ""
	}
	prefix := authHeader[:7]
	if !strings.EqualFold(prefix, "Bearer ") {
		return ""
	}
	return strings.TrimSpace(authHeader[7:])
}
