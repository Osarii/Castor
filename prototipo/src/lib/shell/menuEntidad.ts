import { enEscritorio, informar } from './escritorio.svelte';
import { comandosEscritorio } from './armazonModelo';
import { rebotarConfirmacion } from '$lib/ui/movimiento';

type Accion = { id: string; text: string; action: () => void; enabled?: boolean } | { item: 'Separator' };
type Entidad =
  { urlGithub?: string | null; tipo: 'proyecto' | 'fase' | 'agente' | 'conversación' | 'skill' | 'tarea' | 'perfil' | 'herramienta' | 'automatización'; abrir?: () => void; ruta?: string; error?: string; comando?: string; acciones?: Accion[] };

export async function copiar(texto: string, boton?: HTMLElement) {
  try {
    if (enEscritorio) await (await import('@tauri-apps/plugin-clipboard-manager')).writeText(texto);
    else await navigator.clipboard.writeText(texto);
    if (boton?.isConnected) rebotarConfirmacion(boton);
    return true;
  } catch (error) { informar(error); return false; }
}

export async function abrirGithub(url: string) {
  try { await (await import('@tauri-apps/plugin-opener')).openUrl(url); }
  catch (error) { informar(error); }
}

export async function abrirRuta(ruta: string, finder = false) {
  try {
    const { openPath, revealItemInDir } = await import('@tauri-apps/plugin-opener');
    if (finder) await revealItemInDir(ruta);
    else await openPath(ruta, /Mac/.test(navigator.platform) ? 'Visual Studio Code' : 'code');
  } catch (error) { informar(error); }
}

let anterior: { close: () => Promise<void> } | undefined;
export async function menuEntidad(evento: MouseEvent, entidad: Entidad) {
  if (!enEscritorio) return;
  evento.preventDefault();
  evento.stopPropagation();
  return mostrarMenuEntidad(entidad, { x: evento.clientX, y: evento.clientY });
}

export async function mostrarMenuEntidad(entidad: Entidad, punto?: { x: number; y: number }) {
  const { tipo, abrir, ruta, urlGithub, error, comando, acciones = [] } = entidad;
  const items: Accion[] = [...acciones];
  if (abrir) items.unshift({ id: 'abrir', text: `Abrir ${tipo}`, action: abrir });
  if (urlGithub) items.push({ id: 'github', text: 'Abrir en GitHub', action: () => void abrirGithub(urlGithub) });
  if (ruta) items.push(
    { id: 'ruta', text: 'Copiar ruta', action: () => void copiar(ruta) },
    { id: 'finder', text: 'Mostrar en Finder', action: () => void abrirRuta(ruta, true) },
    { id: 'editor', text: 'Abrir en editor', action: () => void abrirRuta(ruta) },
  );
  if (error) items.push({ id: 'error', text: 'Copiar error', action: () => void copiar(error) });
  if (comando) items.push({ id: 'comando', text: 'Copiar comando', action: () => void copiar(comando) });
  if (!items.length) return;
  try {
    const { Menu } = await import('@tauri-apps/api/menu');
    await anterior?.close();
    anterior = undefined;
    const menu = await Menu.new({
      items: items.map(item => 'item' in item ? item : { ...item, id: `contexto:${item.id}` }),
    });
    anterior = menu;
    const posicion = punto ? new (await import('@tauri-apps/api/dpi')).LogicalPosition(punto.x, punto.y) : undefined;
    await menu.popup(posicion);
  } catch (error) { informar(error); }
}

export function accionesMenuFase(elemento: HTMLElement) {
  return comandosEscritorio.filter(c => c.menu === 'Fase').flatMap(c => {
    const boton = elemento.querySelector<HTMLButtonElement>(`[data-comando-fase="${c.id}"]:not(:disabled):not([aria-disabled="true"])`);
    return boton ? [{ id: c.id, text: c.nombre, action: () => boton.click() }] : [];
  });
}
