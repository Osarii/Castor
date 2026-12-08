export const textoAgentes = (n: number) => `${n} ${n === 1 ? 'agente' : 'agentes'} trabajando`;
export const textoVerificadas = (n: number) => `${n} ${n === 1 ? 'verificada' : 'verificadas'} hoy`;
export const textoLlamadas = (n: number) => `${n} ${n === 1 ? 'llamada registrada' : 'llamadas registradas'}`;

export function actividadConAnalisis<T>(fases: readonly T[], analisis: readonly T[]): T[] {
  return [...fases, ...analisis];
}
