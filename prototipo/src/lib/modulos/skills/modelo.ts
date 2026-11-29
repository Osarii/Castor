export const categorias = [
  { id: 'claude-skills', nombre: 'Skills de Claude' },
  { id: 'claude-code-plugins', nombre: 'Plugins de Claude Code' },
  { id: 'agent-skills', nombre: 'Skills de agentes' },
  { id: 'codex', nombre: 'Codex' },
  { id: 'mcp', nombre: 'MCP' },
] as const;
export type Vista = 'recientes' | 'estrellas' | 'categoria' | 'busqueda';
export type Consulta = { vista: Vista; categoria?: string; texto?: string };
export type Repositorio = {
  nombre: string; autor: string; descripcion: string; estrellas: number;
  licencia: string; creado: string; actualizado: string;
};
export const TTL = 60 * 60 * 1000;

export function consultaGithub(consulta: Consulta, ahora: number): string {
  const temas = categorias.map(c => `topic:${c.id}`).join(' OR ');
  let q = temas;
  if (consulta.vista === 'categoria') {
    if (!categorias.some(c => c.id === consulta.categoria)) throw new Error('Selecciona una categoría válida.');
    q = `topic:${consulta.categoria}`;
  }
  if (consulta.vista === 'busqueda') {
    const texto = consulta.texto?.trim() ?? '';
    if (!texto || texto.length > 80 || !/^[\p{L}\p{N} ._-]+$/u.test(texto)) {
      throw new Error('Escribe hasta 80 caracteres: letras, números, espacios, puntos o guiones.');
    }
    // La búsqueda libre usa palabras en nombre/descripción; no admite calificadores privados.
    q = `${texto} in:name,description`;
  }
  if (consulta.vista === 'recientes') q += ` pushed:>=${new Date(ahora - 7 * 86400000).toISOString().slice(0, 10)}`;
  return `${q} archived:false fork:false`;
}

export function nombreValido(autor: unknown, nombre: unknown): boolean {
  return typeof autor === 'string' && /^[A-Za-z0-9][A-Za-z0-9-]{0,38}$/.test(autor)
    && typeof nombre === 'string' && /^[A-Za-z0-9_.-]{1,100}$/.test(nombre) && nombre !== '.' && nombre !== '..';
}

export function repositorios(datos: unknown): Repositorio[] {
  if (!datos || typeof datos !== 'object' || !('items' in datos) || !Array.isArray(datos.items)) throw new Error('Respuesta de GitHub no válida.');
  return datos.items.slice(0, 30).flatMap((r: unknown) => {
    if (!r || typeof r !== 'object') return [];
    const item = r as Record<string, any>;
    if (!nombreValido(item.owner?.login, item.name) || !Number.isSafeInteger(item.stargazers_count)
      || item.stargazers_count < 0 || !fechaValida(item.created_at) || !fechaValida(item.pushed_at)) return [];
    return [{ nombre: item.name, autor: item.owner.login, descripcion: typeof item.description === 'string' ? item.description.slice(0, 1000) : '',
      estrellas: item.stargazers_count, licencia: typeof item.license?.spdx_id === 'string' ? item.license.spdx_id.slice(0, 80) : 'Sin licencia indicada',
      creado: item.created_at, actualizado: item.pushed_at }];
  });
}

function fechaValida(valor: unknown): valor is string {
  return typeof valor === 'string' && valor.length < 40 && Number.isFinite(Date.parse(valor));
}

export function validarCache(valor: unknown): valor is Repositorio[] {
  return Array.isArray(valor) && valor.length <= 30 && valor.every(r => r && nombreValido(r.autor, r.nombre)
    && typeof r.descripcion === 'string' && r.descripcion.length <= 1000 && typeof r.licencia === 'string' && r.licencia.length <= 80
    && Number.isSafeInteger(r.estrellas) && r.estrellas >= 0 && fechaValida(r.creado) && fechaValida(r.actualizado));
}
