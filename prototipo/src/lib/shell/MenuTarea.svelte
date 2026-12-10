<script lang="ts" module>
  import Portal from '$lib/ui/Portal.svelte';
  import type { VistaNavegacion } from './navegacionModelo';
  export type DatosMenuTarea = { id: string; proyecto: string; fijada: boolean; x: number; y: number; origen?: HTMLElement | null; titulo?: string; tipo?: 'tarea' | 'proyecto'; tareas?: string[]; soloFijados?: boolean; teclado?: boolean; destino?: VistaNavegacion };
</script>
<script lang="ts">
  import { alternarMovimiento, menu as efectoMenu } from '$lib/ui/movimiento';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea, irProyecto, irSeccion, nav, cerrarMenuMovil } = usarNavegacion();

  import { tick, untrack } from 'svelte';
  import { enEscritorio } from './escritorio.svelte';
  import { mostrarMenuEntidad } from './menuEntidad';
  import { abrirPestanaTarea, fijarTarea, eliminarProyecto, proyectos, chats } from '$lib/estado';
  import { eliminarTarea } from '$lib/estado/tareas.svelte';
  import { ask, message } from '@tauri-apps/plugin-dialog';
  import Icono from '$lib/ui/Icono.svelte';
  import { MAX_FIJADOS } from './navegacionModelo';
  import { fijarProyecto, preferenciasNavegacion } from './preferenciasNavegacion.svelte';

  let { menu, alCerrar }: { menu: DatosMenuTarea | null; alCerrar: () => void } = $props();
  let caja = $state<HTMLDivElement>();
  let ajuste = $state<{ menu: DatosMenuTarea; x: number; y: number }>();
  let punto: { x: number; y: number } | undefined;
  let cierreConTeclado = false;
  const expansion = $derived({
    ...efectoMenu,
    pivote: () => punto, habilitado: () => !menu?.teclado && !cierreConTeclado,
  });

  const opciones = $derived(!menu ? [] : menu.tipo === 'proyecto' ? [
    { etiqueta: 'Abrir', icono: 'sig' as const, hacer: (m: DatosMenuTarea) => {
      if (m.destino) irSeccion(m.destino);
      else { irProyecto(m.proyecto); cerrarMenuMovil(); }
    } },
    { etiqueta: preferenciasNavegacion.fijados.includes(menu.proyecto) ? 'Quitar de Fijados' : 'Fijar proyecto', icono: 'fijar' as const,
      disabled: !preferenciasNavegacion.fijados.includes(menu.proyecto) && preferenciasNavegacion.fijados.length >= MAX_FIJADOS,
      hacer: (m: DatosMenuTarea) => fijarProyecto(m.proyecto) },
    ...(!menu.soloFijados ? [{ etiqueta: 'Eliminar proyecto', icono: 'cerrar' as const, peligro: true, hacer: borrarProyecto }] : []),
  ] : [
    { etiqueta: 'Abrir', icono: 'sig' as const, hacer: (m: DatosMenuTarea) => ir(m, 'chat') },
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
    try {
      await eliminarProyecto(m.proyecto, m.tareas ?? [], eliminarTarea);
      if (preferenciasNavegacion.fijados.includes(m.proyecto)) fijarProyecto(m.proyecto);
      if (nav.proyecto === m.proyecto) irSeccion('proyectos');
    }
    catch (e) { await message(`No se pudo eliminar: ${e instanceof Error ? e.message : String(e)}`, { title: 'Quimera', kind: 'error' }); }
  }

  function ir(m: DatosMenuTarea, p: 'chat' | 'fases' | 'diff') { abrirPestanaTarea(m.id); irTarea(m.proyecto, m.id, p); cerrarMenuMovil(); }
  function cerrar(devolver = true) { const o = menu?.origen; alCerrar(); if (devolver) o?.focus(); }
  function elegir(i: number, evento: MouseEvent) {
    const op = opciones[i], m = menu;
    if (!op || !m) return;
    cierreConTeclado = evento.detail === 0;
    cerrar(op.icono === 'fijar');
    op.hacer(m);
  }
  function botones() { return [...(caja?.querySelectorAll<HTMLButtonElement>('button:not(:disabled)') ?? [])]; }
  function teclas(e: KeyboardEvent) {
    const bs = botones(), i = bs.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape' || e.key === 'Tab') { e.preventDefault(); cierreConTeclado = true; cerrar(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); bs[(i + 1) % bs.length]?.focus(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); bs[(i - 1 + bs.length) % bs.length]?.focus(); }
    else if (e.key === 'Home') { e.preventDefault(); bs[0]?.focus(); }
    else if (e.key === 'End') { e.preventDefault(); bs.at(-1)?.focus(); }
  }
  $effect(() => {
    if (!menu) return;
    const m = menu;
    if (enEscritorio) {
      untrack(() => {
        const tipo = m.tipo === 'proyecto' ? 'proyecto' : 'tarea';
        const ruta = proyectos.lista.find(p => p.id === m.proyecto)?.repo ?? chats.contextos[m.proyecto]?.repo;
        const acciones = opciones.filter(op => !('disabled' in op && op.disabled))
          .map(op => ({ id: op.etiqueta, text: op.etiqueta, action: () => op.hacer(m) }));
        void mostrarMenuEntidad({ tipo, ruta, acciones }, { x: m.x, y: m.y });
        alCerrar();
      });
      return;
    }
    punto = { x: m.x, y: m.y };
    cierreConTeclado = m.teclado ?? false;
    tick().then(() => {
      if (!caja || menu !== m) return;
      // La escala de entrada no debe reducir el tamaño usado para limitar el menú.
      const r = { width: caja.offsetWidth, height: caja.offsetHeight };
      ajuste = { menu: m, x: Math.max(4, Math.min(m.x, innerWidth - r.width - 4)), y: Math.max(4, Math.min(m.y, innerHeight - r.height - 4)) };
      botones()[0]?.focus();
    });
    const fuera = (e: PointerEvent) => { if (!caja?.contains(e.target as Node)) cerrar(false); };
    const quitar = () => cerrar(false);
    addEventListener('pointerdown', fuera, true); addEventListener('blur', quitar); addEventListener('resize', quitar);
    return () => { removeEventListener('pointerdown', fuera, true); removeEventListener('blur', quitar); removeEventListener('resize', quitar); };
  });
</script>

{#if menu && !enEscritorio}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
<Portal>
  <div bind:this={caja} class="menu-tarea" transition:alternarMovimiento|global={expansion} role="menu" aria-label={menu.tipo === 'proyecto' ? 'Acciones del proyecto' : 'Acciones de la tarea'} style:left="{ajuste?.menu === menu ? ajuste.x : menu.x}px" style:top="{ajuste?.menu === menu ? ajuste.y : menu.y}px" onkeydown={teclas} oncontextmenu={(e) => e.preventDefault()}>
    {#each opciones as op, i (op.etiqueta)}
      {#if i === 3 || ('peligro' in op && op.peligro)}<hr />{/if}
      <button role="menuitem" disabled={'disabled' in op && op.disabled} title={'disabled' in op && op.disabled ? 'Puedes fijar hasta cinco proyectos' : undefined}
        class:peligro={'peligro' in op && op.peligro} onclick={(evento) => elegir(i, evento)}><Icono nombre={op.icono} />{op.etiqueta}</button>
    {/each}
  </div>
</Portal>
{/if}

<style>
  .menu-tarea { position: fixed; z-index: 80; min-width: 176px; padding: 4px; display: grid; gap: 1px; background: var(--panel); border: 1px solid var(--linea2); border-radius: var(--r-panel); box-shadow: var(--sombra-flotante); color: var(--txt); transform-origin: top left; }
  button { display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 10px; border-radius: var(--r-control); font-size: var(--f-sec); text-align: left; color: var(--txt); }
  button :global(.ic) { width: 14px; height: 14px; color: var(--txt3); }
  button:hover, button:focus-visible { background: var(--hover); }
  button.peligro, button.peligro :global(.ic) { color: var(--rojo); }
  hr { border: 0; border-top: 1px solid var(--linea); margin: 3px 4px; }
</style>
