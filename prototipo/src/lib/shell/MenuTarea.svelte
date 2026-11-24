<script lang="ts" module>
  export type DatosMenuTarea = { id: string; proyecto: string; fijada: boolean; x: number; y: number; origen?: HTMLElement | null };
</script>
<script lang="ts">
  import { tick } from 'svelte';
  import { irTarea, abrirPestanaTarea, fijarTarea, cerrarMenuMovil } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  let { menu, alCerrar }: { menu: DatosMenuTarea | null; alCerrar: () => void } = $props();
  let caja = $state<HTMLDivElement>();
  let pos = $state({ x: 0, y: 0 });

  const opciones = $derived(menu ? [
    { etiqueta: 'Abrir', icono: 'sig' as const, hacer: (m: DatosMenuTarea) => ir(m, 'chat') },
    { etiqueta: 'Ver fases', icono: 'check' as const, hacer: (m: DatosMenuTarea) => ir(m, 'fases') },
    { etiqueta: 'Ver cambios', icono: 'ajustar' as const, hacer: (m: DatosMenuTarea) => ir(m, 'diff') },
    { etiqueta: menu.fijada ? 'Desfijar' : 'Fijar', icono: 'fijar' as const, hacer: (m: DatosMenuTarea) => fijarTarea(m.id) },
  ] : []);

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
      const r = caja.getBoundingClientRect();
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
  <div bind:this={caja} class="menu-tarea" role="menu" aria-label="Acciones de la tarea" style:left="{pos.x}px" style:top="{pos.y}px" onkeydown={teclas} oncontextmenu={(e) => e.preventDefault()}>
    {#each opciones as op, i (op.etiqueta)}
      {#if i === 3}<hr />{/if}
      <button role="menuitem" onclick={() => elegir(i)}><Icono nombre={op.icono} />{op.etiqueta}</button>
    {/each}
  </div>
{/if}

<style>
  .menu-tarea { position: fixed; z-index: 80; min-width: 176px; padding: 4px; display: grid; gap: 1px; background: var(--panel); border: 1px solid var(--linea2); border-radius: var(--r-panel); box-shadow: var(--sombra-menu); color: var(--txt); animation: aparecer .12s var(--e-out) both; transform-origin: top left; }
  button { display: flex; align-items: center; gap: 8px; min-height: 28px; padding: 0 10px; border-radius: var(--r-control); font-size: var(--f-sec); text-align: left; color: var(--txt); }
  button :global(.ic) { width: 14px; height: 14px; color: var(--txt3); }
  button:hover, button:focus-visible { background: var(--hover); outline: none; }
  hr { border: 0; border-top: 1px solid var(--linea); margin: 3px 4px; }
  @keyframes aparecer { from { opacity: 0; transform: scale(.97); } }
</style>
