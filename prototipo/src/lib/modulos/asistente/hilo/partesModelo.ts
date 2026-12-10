import type { NombreIcono } from '$lib/iconos';
import { describir, type Accion, type Contexto } from '../modelo';

export type EstadoHerramienta = 'por_aprobar' | 'en_curso' | 'hecho' | 'cancelado';

export type ParteHerramienta = {
  id: string;
  icono: NombreIcono;
  verbo: string;
  destino: string;
  estado: EstadoHerramienta;
  detalle: string;
  campos?: readonly { etiqueta: string; valor: string }[];
};

export type ParteRazonamiento = {
  tipo: 'razonamiento';
  texto: string;
  enCurso?: boolean;
};

export type ParteFuente = {
  tipo: 'fuente';
  id: string;
  titulo: string;
  url?: string;
};

export type ParteArchivo = {
  tipo: 'archivo';
  nombre: string;
  tipoMime: string;
  url?: string;
};

export type ParteMensaje =
  | { tipo: 'herramienta'; herramienta: ParteHerramienta }
  | { tipo: 'texto'; texto: string }
  | ParteRazonamiento
  | ParteFuente
  | ParteArchivo;

export type SegmentoMensaje =
  | { tipo: 'herramientas'; partes: ParteHerramienta[]; indice: number }
  | { tipo: 'fuentes'; partes: ParteFuente[]; indice: number }
  | { tipo: 'parte'; parte: Exclude<ParteMensaje, { tipo: 'herramienta' } | ParteFuente>; indice: number };

export type EstadoEjecucionPropuesta = {
  aplicando: boolean;
  aplicada: boolean;
  interrumpida: boolean;
  descartada: boolean;
  pasosCompletados: number;
};

export type AccionErrorHilo = 'sesion' | 'reintentar' | 'ninguna';

export type EstadoScrollHilo = {
  enFondo: boolean;
  lejos: boolean;
};

export const ETIQUETA_ESTADO_HERRAMIENTA: Record<EstadoHerramienta, string> = {
  por_aprobar: 'Por aprobar',
  en_curso: 'En curso',
  hecho: 'Hecho',
  cancelado: 'Cancelado',
};

export function estadoHerramientaEnIndice(indice: number, estado: EstadoEjecucionPropuesta): EstadoHerramienta {
  if (estado.aplicada) return 'hecho';
  if (estado.descartada) return 'cancelado';
  if (estado.aplicando) {
    if (indice < estado.pasosCompletados) return 'hecho';
    if (indice === estado.pasosCompletados) return 'en_curso';
    return 'por_aprobar';
  }
  if (estado.interrumpida) {
    return indice < estado.pasosCompletados ? 'hecho' : 'cancelado';
  }
  return 'por_aprobar';
}

export function describirHerramienta(
  accion: Accion,
  contexto: Contexto,
  indice: number,
  estado: EstadoEjecucionPropuesta,
): ParteHerramienta {
  const detalle = describir(accion, contexto);
  const estadoFila = estadoHerramientaEnIndice(indice, estado);
  const id = `herramienta-${indice}-${accion.tipo}`;

  switch (accion.tipo) {
    case 'proyecto': {
      const destino = contexto.proyectos[accion.proyecto] ?? '';
      return { id, icono: 'maletin', verbo: 'Abrir proyecto', destino, estado: estadoFila, detalle };
    }
    case 'tarea': {
      const tarea = contexto.tareas[accion.tarea];
      const destino = tarea?.nombre ?? '';
      const campos = tarea?.estado ? [{ etiqueta: 'Estado actual', valor: tarea.estado }] : undefined;
      return { id, icono: 'hecho', verbo: 'Abrir tarea', destino, estado: estadoFila, detalle, campos };
    }
    case 'buscar':
      return { id, icono: 'buscar', verbo: 'Buscar', destino: accion.texto, estado: estadoFila, detalle };
    case 'tema':
      return {
        id,
        icono: accion.tema === 'claro' ? 'sol' : 'luna',
        verbo: 'Cambiar tema',
        destino: accion.tema,
        estado: estadoFila,
        detalle,
      };
    case 'borrador': {
      const proyecto = contexto.proyectos[accion.proyecto] ?? '';
      const campos = [
        ...(proyecto ? [{ etiqueta: 'Proyecto', valor: proyecto }] : []),
        { etiqueta: 'Título', valor: accion.titulo },
        ...(accion.criterio.trim() ? [{ etiqueta: 'Criterio', valor: accion.criterio.trim() }] : []),
      ];
      return { id, icono: 'notas', verbo: 'Preparar tarea', destino: accion.titulo, estado: estadoFila, detalle, campos };
    }
    case 'resumir':
      return {
        id,
        icono: 'onda',
        verbo: 'Resumir',
        destino: `${contexto.proyectos.length} proyectos · ${contexto.tareas.length} tareas`,
        estado: estadoFila,
        detalle,
      };
    case 'vista':
      return { id, icono: 'panel', verbo: 'Ir a vista', destino: accion.vista, estado: estadoFila, detalle };
    case 'panel':
      return { id, icono: 'ventanas', verbo: 'Abrir panel', destino: accion.panel, estado: estadoFila, detalle };
  }
}

export function construirPartesMensaje(
  texto: string,
  acciones: readonly Accion[],
  contexto: Contexto,
  estado: EstadoEjecucionPropuesta,
): ParteMensaje[] {
  const partes: ParteMensaje[] = acciones.map((accion, indice) => ({
    tipo: 'herramienta',
    herramienta: describirHerramienta(accion, contexto, indice, estado),
  }));
  if (texto) partes.push({ tipo: 'texto', texto });
  return partes;
}

export function segmentarPartes(partes: readonly ParteMensaje[]): SegmentoMensaje[] {
  const segmentos: SegmentoMensaje[] = [];
  partes.forEach((parte, indice) => {
    const ultimo = segmentos.at(-1);
    if (parte.tipo === 'herramienta') {
      if (ultimo?.tipo === 'herramientas') ultimo.partes.push(parte.herramienta);
      else segmentos.push({ tipo: 'herramientas', partes: [parte.herramienta], indice });
    } else if (parte.tipo === 'fuente') {
      if (ultimo?.tipo === 'fuentes') ultimo.partes.push(parte);
      else segmentos.push({ tipo: 'fuentes', partes: [parte], indice });
    } else {
      segmentos.push({ tipo: 'parte', parte, indice });
    }
  });
  return segmentos;
}

export function requiereAprobacion(acciones: readonly Accion[], estado: EstadoEjecucionPropuesta): boolean {
  return acciones.length > 0 && !estado.aplicando && !estado.aplicada && !estado.interrumpida && !estado.descartada;
}

export function accionErrorHilo(error: string, hayProveedor: boolean, puedeReintentar: boolean): AccionErrorHilo {
  if (!error.trim()) return 'ninguna';
  if (!hayProveedor || /sesi[oó]n|autentic|inicia sesi[oó]n|proveedor/i.test(error)) return 'sesion';
  return puedeReintentar ? 'reintentar' : 'ninguna';
}

export function calcularEstadoScroll(
  scrollTop: number,
  clientHeight: number,
  scrollHeight: number,
  umbral = 48,
): EstadoScrollHilo {
  const distancia = Math.max(0, scrollHeight - scrollTop - clientHeight);
  return {
    enFondo: distancia <= umbral,
    lejos: clientHeight > 0 && distancia > clientHeight,
  };
}

export function debeMostrarBajar(estado: EstadoScrollHilo, sinLeer: number): boolean {
  return estado.lejos || (!estado.enFondo && sinLeer > 0);
}

export function textoBajarAlFinal(sinLeer: number): string {
  if (sinLeer <= 0) return 'Ir al final';
  const conteo = sinLeer > 99 ? '99+' : String(sinLeer);
  return sinLeer === 1 ? '1 mensaje nuevo · Ir al final' : `${conteo} mensajes nuevos · Ir al final`;
}

export function etiquetaPildoraBajar(sinLeer: number): string {
  if (sinLeer <= 0) return 'Ir al final';
  const conteo = sinLeer > 99 ? '99+' : String(sinLeer);
  return `${conteo} ${sinLeer === 1 ? 'nuevo' : 'nuevos'}`;
}
