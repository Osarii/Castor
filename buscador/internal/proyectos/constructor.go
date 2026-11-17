package proyectos

import (
	"fmt"
	"strconv"
	"strings"
	"time"
	"unicode"

	"orchestor/buscador/internal/contrato"
)

var conectoresIgnorados = map[string]bool{
	"la": true, "el": true, "los": true, "las": true,
	"de": true, "del": true, "y": true, "e": true, "en": true,
}

// calcularIniciales extrae hasta 2 letras iniciales significativas del nombre del cliente.
func calcularIniciales(nombre string) string {
	palabras := strings.Fields(nombre)
	var significativas []string
	for _, p := range palabras {
		limpia := strings.TrimFunc(p, func(r rune) bool { return !unicode.IsLetter(r) && !unicode.IsDigit(r) })
		if limpia == "" {
			continue
		}
		if !conectoresIgnorados[strings.ToLower(limpia)] {
			significativas = append(significativas, limpia)
		}
	}
	if len(significativas) == 0 {
		significativas = palabras
	}
	var runas []rune
	for _, p := range significativas {
		for _, r := range p {
			if unicode.IsLetter(r) || unicode.IsDigit(r) {
				runas = append(runas, unicode.ToUpper(r))
				break
			}
		}
		if len(runas) == 2 {
			break
		}
	}
	if len(runas) == 1 && len(significativas) == 1 {
		rs := []rune(significativas[0])
		if len(rs) > 1 {
			runas = append(runas, unicode.ToUpper(rs[1]))
		}
	}
	if len(runas) == 0 {
		return "PR"
	}
	return string(runas)
}

func pluralContradiccion(n int) string {
	if n == 1 {
		return "1 contradicción"
	}
	return fmt.Sprintf("%d contradicciones", n)
}

func pluralRequisito(n int) string {
	if n == 1 {
		return "1 requisito"
	}
	return fmt.Sprintf("%d requisitos", n)
}

// ConstruirDesdeSesion genera la estructura Proyecto a partir de una sesión aceptada.
func ConstruirDesdeSesion(s *contrato.SesionEntrevista, momento time.Time) Proyecto {
	if momento.IsZero() {
		momento = time.Now().UTC()
	}
	creadoStr := momento.UTC().Format(time.RFC3339)

	numRequisitos := 0
	numContradicciones := 0
	primerRequisito := ""
	primeraPregunta := ""

	for _, it := range s.Requisitos.Items {
		switch it.Tipo {
		case "requisito":
			numRequisitos++
			if primerRequisito == "" {
				primerRequisito = it.Texto
			}
		case "contradiccion":
			numContradicciones++
			if primeraPregunta == "" && it.Pregunta != nil && *it.Pregunta != "" {
				primeraPregunta = *it.Pregunta
			}
		}
		if primeraPregunta == "" && it.Pregunta != nil && *it.Pregunta != "" {
			primeraPregunta = *it.Pregunta
		}
	}

	textoResumen := fmt.Sprintf("Implementar %s", pluralRequisito(numRequisitos))
	if s.BorradorS0 != nil && strings.TrimSpace(s.BorradorS0.Resumen) != "" {
		textoResumen = s.BorradorS0.Resumen
	} else if primerRequisito != "" {
		textoResumen = fmt.Sprintf("Implementar %s: %s", pluralRequisito(numRequisitos), strings.TrimSuffix(primerRequisito, "."))
	}

	filasProyecto := []FilaResumen{
		{DT: "Etapa", DD: "2 de 4 · requisitos"},
	}
	filasEntrevista := []FilaResumen{
		{DT: "Resultado", DD: pluralRequisito(numRequisitos)},
	}
	if numContradicciones > 0 {
		alertaFila := FilaResumen{DT: "Ojo", DD: pluralContradiccion(numContradicciones), Alerta: true}
		filasProyecto = append(filasProyecto, alertaFila)
		filasEntrevista = append(filasEntrevista, alertaFila)
	}

	metaRequisitos := pluralRequisito(numRequisitos)
	if numContradicciones == 1 {
		metaRequisitos = "1 contradicción abierta"
	} else if numContradicciones > 1 {
		metaRequisitos = fmt.Sprintf("%d contradicciones abiertas", numContradicciones)
	}

	textoEtapaReq := primerRequisito
	if textoEtapaReq == "" {
		textoEtapaReq = textoResumen
	}
	filasReq := []FilaResumen{}
	if primeraPregunta != "" {
		filasReq = append(filasReq, FilaResumen{DT: "Por aclarar", DD: primeraPregunta, Alerta: true})
	}

	idProyecto := "proy-" + s.ID

	return Proyecto{
		ID:            idProyecto,
		SesionID:      s.ID,
		Nombre:        s.Cliente.Nombre,
		Cliente:       s.Cliente,
		DispositivoID: s.Dispositivo.ID,
		Dispositivo:   s.Dispositivo.ID,
		Iniciales:     calcularIniciales(s.Cliente.Nombre),
		Color:         "#7CB342",
		Estado:        "nuevo",
		EstadoTexto:   "Requisitos listos",
		Subtitulo:     "Requisitos listos",
		Creado:        creadoStr,
		Resumen: ResumenProyecto{
			Texto: textoResumen,
			Pasos: 2,
			Filas: filasProyecto,
		},
		Etapas: []Etapa{
			{
				ID:     "e1",
				Tipo:   "ENTREVISTA",
				Estado: "ok",
				Titulo: "Entrevista con " + s.Cliente.Nombre,
				Meta:   s.Origen.Modo,
				Resumen: ResumenEtapa{
					Texto: "Sesión importada desde el bot de reuniones.",
					Filas: filasEntrevista,
				},
			},
			{
				ID:     "e2",
				Tipo:   "REQUISITOS",
				Estado: "curso",
				Mono:   strconv.Itoa(numRequisitos),
				Titulo: "Lo que necesita " + s.Cliente.Nombre,
				Meta:   metaRequisitos,
				Arista: "ok",
				Resumen: ResumenEtapa{
					Texto: textoEtapaReq,
					Filas: filasReq,
				},
			},
		},
		Tareas: []Tarea{
			{
				ID:     "t1",
				Texto:  "Transcripción de la entrevista",
				Estado: "hecha",
				Cuando: "ahora",
			},
		},
	}
}
