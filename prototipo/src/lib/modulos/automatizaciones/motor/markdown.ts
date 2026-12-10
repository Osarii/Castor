type Bloque =
  | { tipo: 'titulo'; nivel: number; texto: string }
  | { tipo: 'texto' | 'cita' | 'codigo'; texto: string }
  | { tipo: 'lista'; ordenada: boolean; inicio: number; items: string[] }
  | { tipo: 'tabla'; encabezados: string[]; filas: string[][] }
  | { tipo: 'linea' };

const titulo = /^(#{1,6})\s+(.+)$/;
const lista = /^(?:[-+*]|(\d+)[.)])\s+(.+)$/;
const cerca = /^(`{3,}|~{3,})/;
const separador = /^(?:\*\s*){3,}$|^(?:-\s*){3,}$|^(?:_\s*){3,}$/;
const celdas = (linea: string) => linea.replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map(v => v.trim().replace(/\\\|/g, '|'));
const delimitaTabla = (linea?: string) => Boolean(linea?.includes('|') && celdas(linea).every(v => /^:?-{3,}:?$/.test(v)));

export function bloquesMarkdown(texto: string): Bloque[] {
  const lineas = texto.split(/\r?\n/);
  const bloques: Bloque[] = [];
  let i = 0;
  while (i < lineas.length) {
    const linea = lineas[i++].trim();
    if (!linea) continue;
    const encabezado = titulo.exec(linea);
    const apertura = cerca.exec(linea)?.[1];
    const item = lista.exec(linea);
    if (apertura) {
      const contenido: string[] = [];
      while (i < lineas.length && !lineas[i].trim().startsWith(apertura)) contenido.push(lineas[i++]);
      i++;
      bloques.push({ tipo: 'codigo', texto: contenido.join('\n') });
    } else if (encabezado) {
      bloques.push({ tipo: 'titulo', nivel: encabezado[1].length, texto: encabezado[2] });
    } else if (separador.test(linea)) {
      bloques.push({ tipo: 'linea' });
    } else if (item) {
      const items = [item[2]];
      const ordenada = !!item[1];
      while (i < lineas.length) {
        const siguiente = lista.exec(lineas[i].trim());
        if (!siguiente || !!siguiente[1] !== ordenada) break;
        items.push(siguiente[2]);
        i++;
      }
      bloques.push({ tipo: 'lista', items, ordenada, inicio: Number(item[1]) || 1 });
    } else if (linea.startsWith('>')) {
      const citas = [linea.slice(1).trim()];
      while (lineas[i]?.trim().startsWith('>')) citas.push(lineas[i++].trim().slice(1).trim());
      bloques.push({ tipo: 'cita', texto: citas.join('\n') });
    } else if (linea.includes('|') && delimitaTabla(lineas[i]?.trim())) {
      const encabezados = celdas(linea), filas: string[][] = [];
      i++;
      while (lineas[i]?.includes('|')) {
        const fila = celdas(lineas[i++].trim());
        filas.push(encabezados.map((_, columna) => fila[columna] ?? ''));
      }
      bloques.push({ tipo: 'tabla', encabezados, filas });
    } else {
      const parrafo = [linea];
      while (i < lineas.length) {
        const siguiente = lineas[i].trim();
        if (!siguiente || titulo.test(siguiente) || lista.test(siguiente) || cerca.test(siguiente) ||
          separador.test(siguiente) || siguiente.startsWith('>') || delimitaTabla(lineas[i + 1]?.trim())) break;
        parrafo.push(siguiente);
        i++;
      }
      bloques.push({ tipo: 'texto', texto: parrafo.join('\n') });
    }
  }
  return bloques;
}

type Tramo = { tipo: 'texto' | 'codigo' | 'negrita' | 'cursiva' | 'enlace'; texto: string; url?: string };

export function tramosMarkdown(texto: string): Tramo[] {
  const tramos: Tramo[] = [];
  let posicion = 0;
  for (const m of texto.matchAll(/`([^`\n]+)`|\*\*([^*\n]+)\*\*|__([^_\n]+)__|\*([^*\n]+)\*|\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)/g)) {
    if (m.index > posicion) tramos.push({ tipo: 'texto', texto: texto.slice(posicion, m.index) });
    if (m[1]) tramos.push({ tipo: 'codigo', texto: m[1] });
    else if (m[2] || m[3]) tramos.push({ tipo: 'negrita', texto: m[2] || m[3] });
    else if (m[4]) tramos.push({ tipo: 'cursiva', texto: m[4] });
    else tramos.push({ tipo: 'enlace', texto: m[5], url: m[6] });
    posicion = m.index + m[0].length;
  }
  if (posicion < texto.length) tramos.push({ tipo: 'texto', texto: texto.slice(posicion) });
  return tramos;
}
