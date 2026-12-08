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
  }));
}

type Tramo = { tipo: 'texto' | 'negrita' | 'codigo'; texto: string } | { tipo: 'enlace'; texto: string; url: string };

function tramos(texto: string): Tramo[] {
  const partes: Tramo[] = [];
  let desde = 0;
  for (const marca of texto.matchAll(/`([^`\n]+)`|\*\*([^*\n]+)\*\*|\[([^\]\n]+)\]\(([^\s)]+)\)/g)) {
    const [literal, codigo, negrita, etiqueta, url] = marca;
    if (marca.index > desde) partes.push({ tipo: 'texto', texto: texto.slice(desde, marca.index) });
    desde = marca.index + literal.length;
    if (codigo) partes.push({ tipo: 'codigo', texto: codigo });
    else if (negrita) partes.push({ tipo: 'negrita', texto: negrita });
    else {
      let destino: URL | undefined;
      try { if (/^https?:\/\//i.test(url)) destino = new URL(url); } catch { /* El enlace inválido queda como texto. */ }
      partes.push(destino && !destino.username && !destino.password
        ? { tipo: 'enlace', texto: etiqueta, url: destino.href }
        : { tipo: 'texto', texto: literal });
    }
  }
  if (desde < texto.length) partes.push({ tipo: 'texto', texto: texto.slice(desde) });
  return partes;
}

type Bloque = { tipo: 'codigo'; texto: string }
  | { tipo: 'parrafo'; tramos: Tramo[] }
  | { tipo: 'lista' | 'ordenada'; elementos: Tramo[][]; inicio: number };

export function bloquesRespuesta(respuesta: string): Bloque[] {
  const bloques: Bloque[] = [];
  for (const parte of partesRespuesta(respuesta)) {
    if (parte.bloque) { bloques.push({ tipo: 'codigo', texto: parte.texto }); continue; }
    let parrafo: string[] = [];
    let lista: Extract<Bloque, { elementos: Tramo[][] }> | undefined;
    const cerrarParrafo = () => {
      if (parrafo.length) bloques.push({ tipo: 'parrafo', tramos: tramos(parrafo.join('\n')) });
      parrafo = [];
    };
    for (const linea of parte.texto.split(/\r?\n/)) {
      const item = /^ {0,3}(?:[-+*]|(\d{1,9})\.)[ \t]+(.+)$/.exec(linea);
      if (!item) {
        lista = undefined;
        if (linea.trim()) parrafo.push(linea);
        else cerrarParrafo();
        continue;
      }
      cerrarParrafo();
      const tipo = item[1] ? 'ordenada' : 'lista';
      if (lista?.tipo !== tipo) {
        lista = { tipo, elementos: [], inicio: Number(item[1] ?? 1) };
        bloques.push(lista);
      }
      lista.elementos.push(tramos(item[2]));
    }
    cerrarParrafo();
  }
  return bloques;
}
