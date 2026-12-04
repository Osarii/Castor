<script lang="ts">
  import { proyectos, tareasVisibles } from '$lib/estado';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';

  // Proyectos como iconos de vidrio oscuro, con el mismo lenguaje del Launchpad.
  let { busqueda = '', alAnadir }: { busqueda?: string; alAnadir: () => void } = $props();
  const { irProyecto } = usarNavegacion();
  const tareas = $derived(tareasVisibles());
  const lista = $derived(proyectos.lista
    .filter((p) => p.nombre.toLocaleLowerCase('es').includes(busqueda.trim().toLocaleLowerCase('es')))
    .map((p) => {
      const propias = tareas.filter((t) => t.proyecto.id === p.id);
      return { p, total: propias.length, necesitan: propias.filter((t) => t.estado === 'necesita' || t.estado === 'error').length, trabajando: propias.some((t) => t.estado === 'trabajando') };
    }));

  let menu = $state<DatosMenuTarea | null>(null);
  let rejilla = $state<HTMLElement>();
  function abrirMenu(e: MouseEvent | KeyboardEvent, p: (typeof proyectos.lista)[number]) {
    const el = e.currentTarget as HTMLElement, r = el.getBoundingClientRect(), m = e instanceof MouseEvent && e.type === 'contextmenu';
    e.preventDefault();
    menu = { tipo: 'proyecto', id: '', proyecto: p.id, titulo: p.nombre, fijada: false, tareas: tareas.filter((t) => t.proyecto.id === p.id).map((t) => t.id), x: m ? (e as MouseEvent).clientX : r.left + 12, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  // Flechas entre iconos, como en el Finder.
  function teclas(e: KeyboardEvent, i: number, p: (typeof proyectos.lista)[number]) {
    if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) { abrirMenu(e, p); return; }
    const botones = [...(rejilla?.querySelectorAll<HTMLButtonElement>('.abrir') ?? [])];
    if (!botones.length) return;
    const columnas = Math.max(1, Math.round((rejilla?.clientWidth ?? 0) / (botones[0].parentElement?.offsetWidth || 1)));
    const salto = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: columnas, ArrowUp: -columnas }[e.key];
    if (!salto) return;
    e.preventDefault();
    botones[Math.min(botones.length - 1, Math.max(0, i + salto))]?.focus();
  }
</script>

<div class="rejilla" bind:this={rejilla} role="group" aria-label="Proyectos">
  {#each lista as { p, total, necesitan, trabajando }, i (p.id)}
    {@const git = gitProyecto[p.id]}
    <div class="proyecto">
      <button class="abrir" title={p.nombre} aria-haspopup="menu"
        onclick={() => irProyecto(p.id)} oncontextmenu={(e) => abrirMenu(e, p)} onkeydown={(e) => teclas(e, i, p)}>
        <span class="nombre">{p.nombre}</span>
        <span class="meta">
          <span>{total ? `${total} ${total === 1 ? 'tarea' : 'tareas'}` : 'Sin tareas'}</span>
          {#if trabajando}<span class="trabajando">En curso</span>{/if}
          {#if git}<span class="rama"><Icono nombre="nodo" />{git.rama}</span>{/if}
        </span>
        {#if necesitan}<span class="aviso" aria-label={`${necesitan} te necesitan`}>{necesitan} te {necesitan === 1 ? 'necesita' : 'necesitan'}</span>{/if}
      </button>
    </div>
  {/each}
  {#if !busqueda.trim()}
    <div class="proyecto">
      <button class="abrir nuevo" onclick={alAnadir}><Icono nombre="mas" /><span>Añadir proyecto</span></button>
    </div>
  {/if}
</div>
<MenuTarea {menu} alCerrar={() => (menu = null)} />

<style>
  .rejilla { display:grid; grid-template-columns:repeat(auto-fill, minmax(220px, 1fr)); align-content:start; gap:10px; padding:18px; }
  .proyecto { min-width:0; }
  .abrir { position:relative; display:grid; align-content:start; gap:8px; width:100%; min-width:0; min-height:96px; padding:14px 16px; border:1px solid var(--tarjeta-vidrio-borde); border-radius:14px; background:var(--tarjeta-vidrio); color:var(--txt); text-align:left; transition:border-color .2s var(--e-out), background-color .2s var(--e-out); }
  @media (hover:hover) and (pointer:fine) { .abrir:hover { border-color:var(--tarjeta-vidrio-borde-hover); background-color:var(--tarjeta-vidrio-hover); } }
  .abrir:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .nombre { overflow:hidden; display:-webkit-box; -webkit-line-clamp:2; line-clamp:2; -webkit-box-orient:vertical; font-size:var(--f-vista); font-weight:600; line-height:1.3; overflow-wrap:anywhere; }
  .meta { display:flex; flex-wrap:wrap; align-items:center; gap:4px 12px; color:var(--txt2); font-size:var(--f-sec); }
  .trabajando { color:var(--ok); }
  .rama { display:inline-flex; align-items:center; gap:4px; font-family:var(--mono); font-size:var(--f-etiqueta); }
  .rama :global(.ic) { width:11px; height:11px; }
  .aviso { justify-self:start; padding:1px 8px; border-radius:10px; background:color-mix(in srgb, var(--atn) 20%, transparent); color:var(--atn); font-size:var(--f-etiqueta); font-weight:650; }
  .nuevo { display:flex; align-items:center; justify-content:center; gap:8px; border-style:dashed; background:transparent; color:var(--txt2); font-size:var(--f-base); }
  .nuevo :global(.ic) { width:16px; height:16px; color:var(--vidrio-pri-icono); }
  @media (prefers-reduced-motion:reduce) { .abrir { transition:none; } }
</style>
