<script lang="ts" module>
  import Portal from '$lib/ui/Portal.svelte';
  export type DatosMenuTarea = { id: string; proyecto: string; fijada: boolean; x: number; y: number; origen?: HTMLElement | null; titulo?: string; tipo?: 'tarea' | 'proyecto'; tareas?: string[] };
</script>
<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea, irProyecto, irSeccion, nav, cerrarMenuMovil } = usarNavegacion();

  import { abrirTrabajo } from './escritorio.svelte';
  import { tick } from 'svelte';
  import { abrirPestanaTarea, fijarTarea, eliminarProyecto } from '$lib/estado';
  import { eliminarTarea } from '$lib/estado/tareas.svelte';
  import { ask, message } from '@tauri-apps/plugin-dialog';
  import Icono from '$lib/ui/Icono.svelte';

  let { menu, alCerrar }: { menu: DatosMenuTarea | null; alCerrar: () => void } = $props();
  let caja = $state<HTMLDivElement>();
  let pos = $state({ x: 0, y: 0 });

  const opciones = $derived(!menu ? [] : menu.tipo === 'proyecto' ? [
    { etiqueta: 'Abrir', icono: 'sig' as const, hacer: (m: DatosMenuTarea) => { irProyecto(m.proyecto); cerrarMenuMovil(); } },
    { etiqueta: 'Eliminar proyecto', icono: 'cerrar' as const, peligro: true, hacer: borrarProyecto },
  ] : [
    { etiqueta: 'Abrir', icono: 'sig' as const, hacer: (m: DatosMenuTarea) => ir(m, 'chat') },
    { etiqueta: 'Abrir en ventana nueva', icono: 'monitor' as const, hacer: (m: DatosMenuTarea) => { abrirPestanaTarea(m.id); abrirTrabajo(m.proyecto, m.id); cerrarMenuMovil(); void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus()); } },
    { etiqueta: 'Ver fases', icono: 'check' as const, hacer: (m: DatosMenuTarea) => ir(m, 'fases') },
    { etiqueta: 'Ver cambios', icono: 'ajustar' as const, hacer: (m: DatosMenuTarea) => ir(m, 'diff') },
    { etiqueta: menu.fijada ? 'Desfijar' : 'Fijar', icono: 'fijar' as const, hacer: (m: DatosMenuTarea) => fijarTarea(m.id) },
    { etiqueta: 'Eliminar tarea', icono: 'cerrar' as const, peligro: true, hacer: borrarTarea },
  ]);

  async function borrarTarea(m: DatosMenuTarea) {
    if (!(await ask(`¿Eliminar la tarea «${m.titulo ?? m.id}»? Desaparece de Quimera; los cambios que ya estén en el repositorio no se tocan.`, { title: 'Eliminar tarea', kind: 'warning', okLabel: 'Eliminar', cancelLabel: 'Cancelar' }))) return;
    try { await eliminarTarea(m.id); if (nav.tarea === m.id) irProyecto(m.proyecto); }
    catch (e) { await message(`No se pudo eliminar: ${e instanceof Error ? e.message : String(e)}`, { title: 'Quimera', kind: 'error' }); }
  }
  async function borrarProyecto(m: DatosMenuTarea) {
    const n = m.tareas?.length ?? 0;
    if (!(await ask(`¿Eliminar el proyecto «${m.titulo ?? m.proyecto}»${n ? ` y sus ${n} tarea${n === 1 ? '' : 's'}` : ''}? No se puede deshacer. La carpeta del repositorio no se toca.`, { title: 'Eliminar proyecto', kind: 'warning', okLabel: 'Eliminar', cancelLabel: 'Cancelar' }))) return;
    try { await eliminarProyecto(m.proyecto, m.tareas ?? [], eliminarTarea); if (nav.proyecto === m.proyecto) irSeccion('proyectos'); }
    catch (e) { await message(`No se pudo eliminar: ${e instanceof Error ? e.message : String(e)}`, { title: 'Quimera', kind: 'error' }); }
  }

  function ir(m: DatosMenuTarea, p: 'chat' | 'fases' | 'diff') { abrirPestanaTarea(m.id); irTarea(m.proyecto, m.id, p); cerrarMenuMovil(); }
  function cerrar(devolver = true) { const o = menu?.origen; alCerrar(); if (devolver) o?.focus(); }
  function elegir(i: number) { const op = opciones[i], m = menu; if (!op || !m) return; cerrar(op.etiqueta.endsWith('fijar') || op.etiqueta === 'Fijar'); op.hacer(m); }
  function botones() { return [...(caja?.querySelectorAll<HTMLButtonElement>('button') ?? [])]; }
  function teclas(e: KeyboardEvent) {
    const bs = botones(), i = bs.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape' || e.key === 'Tab') { e.preventDefault(); cerrar(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); bs[(i + 1) % bs.length]?.focus(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); bs[(i - 1 + bs.length) % bs.length]?.focus(); }
    else if (e.key === 'Home') { e.preventDefault(); bs[0]?.focus(); }
    else if (e.key === 'End') { e.preventDefault(); bs.at(-1)?.focus(); }
  }
  $effect(() => {
    if (!menu) return;
    const m = menu;
    pos = { x: m.x, y: m.y };
    tick().then(() => {
      if (!caja) return;
      // La escala de entrada no debe reducir el tamaño usado para limitar el menú.
      const r = { width: caja.offsetWidth, height: caja.offsetHeight };
      pos = { x: Math.max(4, Math.min(m.x, innerWidth - r.width - 4)), y: Math.max(4, Math.min(m.y, innerHeight - r.height - 4)) };
      botones()[0]?.focus();
    });
    const fuera = (e: PointerEvent) => { if (!caja?.contains(e.target as Node)) cerrar(false); };
    const quitar = () => cerrar(false);
    addEventListener('pointerdown', fuera, true); addEventListener('blur', quitar); addEventListener('resize', quitar);
    return () => { removeEventListener('pointerdown', fuera, true); removeEventListener('blur', quitar); removeEventListener('resize', quitar); };
  });
</script>

{#if menu}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
<Portal>
  <div bind:this={caja} class="menu-tarea" transition:suave|global role="menu" aria-label="Acciones de la tarea" style:left="{pos.x}px" style:top="{pos.y}px" onkeydown={teclas} oncontextmenu={(e) => e.preventDefault()}>
    {#each opciones as op, i (op.etiqueta)}
      {#if i === 3 || ('peligro' in op && op.peligro)}<hr />{/if}
      <button role="menuitem" class:peligro={'peligro' in op && op.peligro} onclick={() => elegir(i)}><Icono nombre={op.icono} />{op.etiqueta}</button>
    {/each}
  </div>
</Portal>
{/if}

<style>
  .menu-tarea { position: fixed; z-index: 80; min-width: 176px; padding: 4px; display: grid; gap: 1px; background: var(--panel); border: 1px solid var(--linea2); border-radius: var(--r-panel); box-shadow: var(--sombra-menu); color: var(--txt); animation:none; transform-origin: top left; }
  button { display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 10px; border-radius: var(--r-control); font-size: var(--f-sec); text-align: left; color: var(--txt); }
  button :global(.ic) { width: 14px; height: 14px; color: var(--txt3); }
  button:hover, button:focus-visible { background: var(--hover); }
  button.peligro, button.peligro :global(.ic) { color: var(--rojo); }
  hr { border: 0; border-top: 1px solid var(--linea); margin: 3px 4px; }
  @keyframes aparecer { from { opacity: 0; transform: scale(.97); } }
</style>
