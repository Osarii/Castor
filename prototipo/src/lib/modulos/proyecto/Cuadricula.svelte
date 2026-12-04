<script lang="ts">
  import { proyectos, tareasVisibles } from '$lib/estado';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { recordarOrigen } from '$lib/ui/animar';

  // Proyectos como íconos del Launchpad: un solo lugar, con un globito cuando algo te necesita.
  let { busqueda = '', alAnadir }: { busqueda?: string; alAnadir: () => void } = $props();
  const { irProyecto } = usarNavegacion();
  const tareas = $derived(tareasVisibles());
  // La búsqueda encuentra el proyecto por su nombre o por el de cualquiera de sus tareas.
  function coincide(nombre: string, titulos: string[]) {
    const q = busqueda.trim().toLocaleLowerCase('es');
    return !q || [nombre, ...titulos].some((t) => t.toLocaleLowerCase('es').includes(q));
  }
  const lista = $derived(proyectos.lista
    .map((p) => {
      const propias = tareas.filter((t) => t.proyecto.id === p.id);
      return { p, coincide: coincide(p.nombre, propias.map((t) => t.titulo)), total: propias.length, necesitan: propias.filter((t) => t.estado === 'necesita' || t.estado === 'error').length, trabajando: propias.some((t) => t.estado === 'trabajando') };
    })
    .filter((x) => x.coincide));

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
    {@const detalle = [total ? `${total} ${total === 1 ? 'tarea' : 'tareas'}` : 'Sin tareas', necesitan ? `${necesitan} te ${necesitan === 1 ? 'necesita' : 'necesitan'}` : '', trabajando ? 'un agente trabaja' : '', git?.rama ? `rama ${git.rama}` : ''].filter(Boolean).join(' · ')}
    <div class="proyecto">
      <button class="abrir" title={`${p.nombre}\n${detalle}`} aria-label={`${p.nombre}. ${detalle}`} aria-haspopup="menu"
        onclick={(e) => { recordarOrigen((e.currentTarget as HTMLElement).querySelector('.icono')); irProyecto(p.id); }} oncontextmenu={(e) => abrirMenu(e, p)} onkeydown={(e) => teclas(e, i, p)}>
        <span class="icono">
          <Icono nombre="maletin" />
          {#if necesitan}<span class="globito" aria-hidden="true">{necesitan}</span>
          {:else if trabajando}<span class="trabaja" aria-hidden="true"></span>{/if}
        </span>
        <span class="nombre">{p.nombre}</span>
      </button>
    </div>
  {/each}
  {#if !busqueda.trim()}
    <div class="proyecto">
      <button class="abrir nuevo" onclick={alAnadir}><span class="icono"><Icono nombre="mas" /></span><span class="nombre">Añadir proyecto</span></button>
    </div>
  {:else if !lista.length}
    <p class="vacio" role="status">No hay proyectos ni tareas que coincidan.</p>
  {/if}
</div>
<MenuTarea {menu} alCerrar={() => (menu = null)} />

<style>
  /* Mismo lenguaje que el Launchpad (MenuInicio): ícono cuadrado de vidrio oscuro y el nombre debajo.
     El vidrio aquí es sólido: la ventana ya desenfoca el fondo y un blur por ícono pesa. */
  .rejilla { display:grid; grid-template-columns:repeat(auto-fill, minmax(112px, 1fr)); align-content:start; gap:18px 8px; padding:20px 24px; }
  .proyecto { min-width:0; }
  .abrir { display:grid; justify-items:center; align-content:start; gap:9px; width:100%; min-width:0; padding:10px 6px; border:1px solid transparent; border-radius:20px; background:transparent; color:var(--txt); font:var(--f-sec) var(--sans); text-align:center; translate:none!important; }
  @media (hover:hover) and (pointer:fine) {
    .abrir:hover { border-color:var(--linea); background:color-mix(in srgb, var(--panel) 40%, transparent); }
    .abrir:hover .icono { border-color:color-mix(in srgb, var(--linea2) 82%, #f2f2f4); }
  }
  .abrir:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .icono { position:relative; display:grid; place-items:center; width:68px; height:68px; border:1px solid var(--linea2); border-radius:23px; background:var(--fondo-oscuro-noche); color:#f2f2f4; box-shadow:0 4px 12px color-mix(in srgb, var(--sombra-escritorio) 55%, transparent); }
  .icono :global(.ic) { width:32px; height:32px; stroke-width:1.8; }
  .globito { position:absolute; top:-6px; right:-6px; display:grid; place-items:center; min-width:22px; height:22px; padding:0 6px; border:2px solid var(--fondo-oscuro-noche); border-radius:11px; background:#e5484d; color:#fff; font:700 var(--f-etiqueta)/1 var(--sans); font-variant-numeric:tabular-nums; }
  .trabaja { position:absolute; right:6px; bottom:6px; width:8px; height:8px; border-radius:50%; background:var(--ok); box-shadow:0 0 0 2px var(--fondo-oscuro-noche); }
  .nombre { display:-webkit-box; -webkit-line-clamp:2; line-clamp:2; -webkit-box-orient:vertical; max-width:100%; overflow:hidden; overflow-wrap:anywhere; line-height:1.3; }
  .nuevo .icono { border-style:dashed; background:transparent; box-shadow:none; color:var(--txt2); }
  .nuevo .nombre { color:var(--txt2); }
  .vacio { grid-column:1 / -1; justify-self:center; margin:12vh 0 0; color:var(--txt2); }
  @media (prefers-reduced-motion:reduce) { .abrir { transition:none; } }
</style>
