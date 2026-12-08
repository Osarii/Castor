export const duracionesSesion = [5, 20, 25, 45] as const;
export type MinutosSesion = (typeof duracionesSesion)[number];
export type SesionConcentracion = {
  minutos: MinutosSesion;
  restante: number;
  vence: number | null;
  estado: 'lista' | 'activa' | 'pausada' | 'terminada';
};
export type SesionRegistrada = { fin: number; minutos: MinutosSesion };

export function prepararSesion(minutos: MinutosSesion): SesionConcentracion {
  return { minutos, restante: minutos * 60_000, vence: null, estado: 'lista' };
}

export function iniciarSesion(sesion: SesionConcentracion, ahora: number): SesionConcentracion {
  const restante = sesion.restante || sesion.minutos * 60_000;
  return { ...sesion, restante, vence: ahora + restante, estado: 'activa' };
}

export function actualizarSesion(sesion: SesionConcentracion, ahora: number, pausar = false) {
  const { vence, minutos } = sesion;
  if (vence === null) return { sesion };
  const restante = Math.min(sesion.restante, Math.max(0, vence - ahora));
  if (!restante) {
    return { sesion: { ...sesion, restante, vence: null, estado: 'terminada' } satisfies SesionConcentracion, registro: { fin: vence, minutos } };
  }
  if (pausar) return { sesion: { ...sesion, restante, vence: null, estado: 'pausada' } satisfies SesionConcentracion };
  return { sesion: { ...sesion, restante } };
}

export function relojSesion(restante: number) {
  const segundos = Math.ceil(restante / 1000);
  return `${String(Math.floor(segundos / 60)).padStart(2, '0')}:${String(segundos % 60).padStart(2, '0')}`;
}

export function leerHistorialConcentracion(texto: string): SesionRegistrada[] {
  const lista: unknown = JSON.parse(texto);
  if (!Array.isArray(lista) || lista.some(s => !s || !duracionesSesion.includes(s.minutos) || !Number.isFinite(s.fin)
    || s.fin <= 0 || s.fin > 8.64e15)) throw new Error('Historial de concentración inválido');
  return lista.sort((a, b) => b.fin - a.fin);
}
