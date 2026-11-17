// Proyectos del FDE y la propuesta que Castor prepara a partir de una transcripción.
import { servicios } from '$lib/servicios';
import type { Propuesta, Proyecto } from '$lib/tipos';
import { cargarDispositivos } from './dispositivos.svelte';

export const proyectos = $state({
  lista: [] as Proyecto[],
  cargado: false,
});

export const propuesta = $state({
  datos: null as Propuesta | null,
  fase: 'lista' as 'lista' | 'creando' | 'creada',
  pasosHechos: [] as string[],
});

export function buscarProyecto(id: string) {
  return proyectos.lista.find((p) => p.id === id);
}

export function moverProyecto(id: string, x: number, y: number) {
  const p = buscarProyecto(id);
  if (p) { p.x = x; p.y = y; }
}

export async function cargarProyectos() {
  cargarDispositivos();
  const [lista, prop] = await Promise.all([servicios.listarProyectos(), servicios.propuestaPendiente()]);
  proyectos.lista = lista;
  propuesta.datos = prop;
  proyectos.cargado = true;
}

const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Crea el proyecto que Castor ya preparó: un clic, nada que llenar. */
export async function crearDesdePropuesta() {
  const p = propuesta.datos;
  if (!p || propuesta.fase !== 'lista') return;
  propuesta.fase = 'creando';
  for (const d of p.datos) {
    await esperar(280);
    propuesta.pasosHechos.push(d.paso);
  }
  await esperar(250);
  proyectos.lista.unshift(structuredClone($state.snapshot(p.proyecto)) as Proyecto);
  propuesta.fase = 'creada';
}
