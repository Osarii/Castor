package dispositivos

import "time"

// UmbralPorDefecto es la ventana de actividad de 120 segundos para considerar un dispositivo en línea.
const UmbralPorDefecto = 120 * time.Second

// EntradaLatido representa la carga útil de POST /dispositivos/latido.
type EntradaLatido struct {
	ID      string `json:"id"`
	Nombre  string `json:"nombre"`
	Sistema string `json:"sistema"`
}

// Dispositivo representa un equipo vinculado a la cuenta del FDE.
type Dispositivo struct {
	ID           string `json:"id"`
	Nombre       string `json:"nombre"`
	Sistema      string `json:"sistema"`
	UltimoLatido string `json:"ultimo_latido"`
	EnLinea      bool   `json:"en_linea"`
}

// ListadoDispositivos envuelve la lista de dispositivos devuelta por GET /dispositivos.
type ListadoDispositivos struct {
	Dispositivos []Dispositivo `json:"dispositivos"`
}
