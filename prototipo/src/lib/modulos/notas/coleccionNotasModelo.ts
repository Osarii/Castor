export type Nota = { id: string; texto: string; fecha: string | null };

export function leerColeccion(guardado: string | null, anterior: string | null): Nota[] {
  if (guardado === null) return anterior ? [{ id: 'apuntes', texto: anterior, fecha: null }] : [];
  const datos: unknown = JSON.parse(guardado);
  if (!Array.isArray(datos)) throw Error('Colección de notas inválida.');
  const ids = new Set<string>();
  for (const nota of datos) {
    if (!nota || typeof nota.id !== 'string' || !nota.id || ids.has(nota.id) || typeof nota.texto !== 'string'
      || (nota.fecha !== null && (typeof nota.fecha !== 'string' || !Number.isFinite(Date.parse(nota.fecha))))) {
      throw Error('Colección de notas inválida.');
    }
    ids.add(nota.id);
  }
  return datos;
}

export function presentarNotas(notas: readonly Nota[], consulta: string) {
  const normalizar = (texto: string) => texto.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLocaleLowerCase('es-CR');
  const filtro = normalizar(consulta.trim());
  return notas.filter(nota => normalizar(nota.texto).includes(filtro))
    .sort((a, b) => (b.fecha ?? '').localeCompare(a.fecha ?? ''))
    .map(nota => {
      const [titulo = 'Sin título', ...resto] = nota.texto.trim().split(/\r?\n/).map(linea => linea.trim()).filter(Boolean);
      return { ...nota, titulo, fragmento: resto.join(' ') };
    });
}
