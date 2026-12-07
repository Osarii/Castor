import type { ConversacionBot } from './conversacionModelo';

export function contarMensajes(conversaciones: readonly ConversacionBot[]): number {
  return conversaciones.reduce((total, conversacion) => total + conversacion.mensajes.length, 0);
}

export function sugerenciasConversar(
  proyectos: readonly { id: string; nombre: string }[],
  tareas: readonly { estado: string }[],
  proyectoActivo?: string,
) {
  const sugerencias: { texto: string; proyecto?: string }[] = [];
  if (tareas.some(t => t.estado === 'necesita')) sugerencias.push({ texto: '¿Qué tareas me necesitan?' });
  const actual = proyectos.find(p => p.id === proyectoActivo);
  const orden = actual ? [actual, ...proyectos.filter(p => p.id !== actual.id)] : proyectos;
  for (const proyecto of orden.slice(0, 3)) {
    sugerencias.push({ texto: `Resume el proyecto «${proyecto.nombre}»`, proyecto: proyecto.id });
  }
  if (sugerencias.length < 4 && tareas.some(t => t.estado === 'trabajando')) {
    sugerencias.push({ texto: '¿Qué tareas están en curso?' });
  }
  if (sugerencias.length < 4 && tareas.length) sugerencias.push({ texto: 'Resume el estado de mis tareas' });
  return sugerencias;
}

const relativa = new Intl.RelativeTimeFormat('es-CR', { numeric: 'auto' });
export function fechaRelativa(fecha: number, ahora: number) {
  const segundos = (fecha - ahora) / 1000;
  const magnitud = Math.abs(segundos);
  if (magnitud < 60 && segundos <= 0) return 'Ahora';
  if (magnitud < 3600) return relativa.format(Math.trunc(segundos / 60), 'minute');
  if (magnitud < 86400) return relativa.format(Math.trunc(segundos / 3600), 'hour');
  if (magnitud < 2_592_000) return relativa.format(Math.trunc(segundos / 86400), 'day');
  if (magnitud < 31_536_000) return relativa.format(Math.trunc(segundos / 2_592_000), 'month');
  return relativa.format(Math.trunc(segundos / 31_536_000), 'year');
}

export function partesRespuesta(respuesta: string) {
  return respuesta.split(/^```[^\n`]*\r?\n([\s\S]*?)^```[ \t]*(?:\r?\n|$)/gm).map((texto, i) => ({
    texto, bloque: i % 2 === 1,
    partes: i % 2 === 1 ? [] : texto.split(/`([^`\n]+)`/g),
  }));
}
