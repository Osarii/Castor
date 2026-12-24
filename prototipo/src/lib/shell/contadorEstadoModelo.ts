export const textoAgentes = (n: number) => `${n} ${n === 1 ? 'agente' : 'agentes'} trabajando`;
export const textoVerificadas = (n: number) => `${n} ${n === 1 ? 'verificada' : 'verificadas'} hoy`;
export const textoLlamadas = (n: number) => `${n} ${n === 1 ? 'llamada registrada' : 'llamadas registradas'}`;

export function actividadConAnalisis<T>(fases: readonly T[], analisis: readonly T[]): T[] {
  return [...fases, ...analisis];
}

type Activo = { nombre: string; proyecto: string; fase?: { texto: string } };
/** Lo que está pasando ahora, dicho en una frase. Cada grupo son los trabajos de un agente. */
export function fraseActividad(grupos: readonly (readonly Activo[])[]) {
  if (!grupos.length) return 'Nadie está trabajando';
  const nombres = grupos.map(g => g[0].nombre);
  const trabajos = grupos.flat();
  const lugares = new Set(trabajos.map(t => t.proyecto));
  const lugar = lugares.size === 1 ? trabajos[0].proyecto : `${lugares.size} proyectos`;
  if (nombres.length > 2) return `${nombres.length} agentes trabajan en ${lugar}`;
  const fase = trabajos.length === 1 ? trabajos[0].fase?.texto.split(' · ')[0].toLocaleLowerCase('es-CR') : undefined;
  return [`${nombres.join(' y ')} ${nombres.length === 1 ? 'trabaja' : 'trabajan'} en ${lugar}`, fase].filter(Boolean).join(' · ');
}
