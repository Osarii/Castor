// shortcut: el servicio nativo abre una sesión por proyecto; retirar la reserva cuando admita sesiones por ventana.
export const reservasDiseno = $state<Record<string, string>>({});
export function reservarDiseno(proyecto: string, ventana: string) {
  if (!reservasDiseno[proyecto]) reservasDiseno[proyecto] = ventana;
}
export function liberarDiseno(proyecto: string, ventana: string) {
  if (reservasDiseno[proyecto] === ventana) delete reservasDiseno[proyecto];
}
