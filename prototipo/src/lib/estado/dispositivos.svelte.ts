// Dispositivos de la cuenta: la barra de Proyectos se agrupa por ellos.
import { servicios } from '$lib/servicios';
import type { Dispositivo } from '$lib/tipos';

export const dispositivos = $state({
  lista: [] as Dispositivo[],
  plegados: [] as string[],
});

export async function cargarDispositivos() {
  dispositivos.lista = await servicios.listarDispositivos();
}

export function alternarPlegado(id: string) {
  const i = dispositivos.plegados.indexOf(id);
  if (i >= 0) dispositivos.plegados.splice(i, 1);
  else dispositivos.plegados.push(id);
}
