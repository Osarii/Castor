<script lang="ts">
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { irProyecto, irTarea, nav, proyectos, tareasUI, tareasVisibles, fijarTarea, abrirPestanaTarea, cerrarMenuMovil } from '$lib/estado';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { abrirTrabajo } from './escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from './MenuTarea.svelte';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let modalProyecto = $state(false), modalTarea = $state(false), proyectoInicial = $state('');
  const movil = new MediaQuery('(max-width: 720px)');
  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: (typeof tareas)[number]) {
    const el = e.currentTarget as HTMLElement, r = el.getBoundingClientRect(), m = e instanceof MouseEvent && e.type === 'contextmenu';
    e.preventDefault(); menu = { id: t.id, proyecto: t.proyecto.id, titulo: t.titulo, fijada: t.fijada, x: m ? (e as MouseEvent).clientX : r.left + 12, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function menuProyecto(e: MouseEvent | KeyboardEvent, p: (typeof proyectos.lista)[number]) {
    const el = e.currentTarget as HTMLElement, r = el.getBoundingClientRect(), m = e instanceof MouseEvent && e.type === 'contextmenu';
    e.preventDefault(); menu = { tipo: 'proyecto', id: '', proyecto: p.id, titulo: p.nombre, fijada: false, tareas: tareas.filter((t) => t.proyecto.id === p.id).map((t) => t.id), x: m ? (e as MouseEvent).clientX : r.left + 12, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  const teclaMenu = (e: KeyboardEvent, t: (typeof tareas)[number]) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) abrirMenu(e, t); };
  let cerrados = $state<Record<string, boolean>>({});
  const tareas = $derived(tareasVisibles());
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita'));
  function abrir(t: (typeof tareas)[number]) { abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, 'chat'); tareasUI.buscarAbierto = false; cerrarMenuMovil(); }
  function abrirOtra(t: (typeof tareas)[number]) {
    abrirPestanaTarea(t.id); abrirTrabajo(t.proyecto.id, t.id); cerrarMenuMovil();
    void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus());
  }
  function nueva(proyecto = '') { proyectoInicial = proyecto; modalTarea = true; }
  function siguiente() { const t = siguienteQueNecesita(tareas, nav.tarea); if (t) abrir(t); }
</script>
<svelte:window onkeydown={(e) => { if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'j') { e.preventDefault(); siguiente(); } }} />
<aside data-recorrido="arbol" class="arbol app-sidebar" class:menu-abierto={nav.menuMovil} inert={movil.current && !nav.menuMovil} aria-label="Proyectos y tareas">
  <div class="sec"><span>PROYECTOS</span><button aria-label="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button></div>
  {#if !proyectos.cargado && !proyectos.lista.length}<p role="status">Cargando proyectos…</p>{:else if proyectos.error}<p role="alert">No se pudieron cargar los proyectos.</p>{:else if !proyectos.lista.length}<p>Aún no hay proyectos. Añade un proyecto para empezar.</p>{/if}
  {#each proyectos.lista as p (p.id)}
    <div class="grupo"><div class="fila"><button class="plegar" aria-label={`${cerrados[p.id] ? 'Expandir' : 'Plegar'} ${p.nombre}`} onclick={() => cerrados[p.id] = !cerrados[p.id]}><Icono nombre="sig" /></button><button class="nombre" title={p.nombre} aria-haspopup="menu" onclick={() => irProyecto(p.id)} oncontextmenu={(e) => menuProyecto(e, p)} onkeydown={(e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) menuProyecto(e, p); }}>{p.nombre}</button><button aria-label={`Nueva tarea en ${p.nombre}`} onclick={() => nueva(p.id)}><Icono nombre="mas" /></button></div>
      {#if !cerrados[p.id]}{#each tareas.filter((t) => t.proyecto.id === p.id) as t (t.id)}<div class:activa={nav.tarea === t.id} class="tarea"><button class="abrir" aria-haspopup="menu" onclick={(e) => e.metaKey || e.ctrlKey ? abrirOtra(t) : abrir(t)} oncontextmenu={(e) => abrirMenu(e, t)} onkeydown={(e) => teclaMenu(e, t)}><IconoEstado estado={t.estado} /><span title={t.titulo}>{t.titulo}</span></button><button class="nueva-ventana" aria-label={`Abrir en ventana nueva: ${t.titulo}`} title="Abrir en ventana nueva" onclick={() => abrirOtra(t)}><Icono nombre="monitor" /></button><button aria-label={t.fijada ? 'Desfijar tarea' : 'Fijar tarea'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button></div>{/each}<button class="nueva" onclick={() => nueva(p.id)}><Icono nombre="mas" /> Nueva tarea</button>{/if}
    </div>
  {/each}
  <div class="pie"><button onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" />Buscar o ejecutar <kbd>⌘K</kbd></button><button disabled={!necesitan.length} onclick={siguiente}><Icono nombre="campana" />Siguiente que te necesita <kbd>⌘⇧J</kbd></button></div>
</aside>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} /><MenuTarea {menu} alCerrar={() => (menu = null)} /><NuevaTarea abierto={modalTarea} proyectoInicial={proyectoInicial} alCerrar={() => modalTarea = false} />

<style>.arbol{height:100%;display:flex;flex-direction:column;gap:2px;padding:12px 8px;overflow-x:hidden;overflow-y:auto;background:var(--lado);backdrop-filter:var(--blur) saturate(150%);-webkit-backdrop-filter:var(--blur) saturate(150%);border-right:1px solid var(--linea);color:var(--txt)}.sec,.fila{display:flex;align-items:center;gap:5px}.sec{justify-content:space-between;padding:0 2px 4px 8px;min-height:32px;color:var(--txt3);font: 600 0.625rem var(--mono);letter-spacing:.08em}.sec button,.fila button,.tarea>button,.pie button{display:flex;align-items:center;justify-content:center;min-width:28px;min-height:28px;border-radius:var(--r-control);color:var(--txt2)}button:hover{background:var(--hover);color:var(--txt)}.grupo{display:grid;gap:2px}.nombre{flex:1;min-width:0;justify-content:flex-start!important;text-align:left;font-weight:650;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:block!important;line-height:28px}.plegar :global(.ic){width:14px;height:14px}.tarea{display:flex;align-items:center;min-width:0;margin-left:22px;border-radius:var(--r-control)}.tarea:hover>button:last-child{opacity:.55}.tarea{transition:background-color .15s}.tarea:hover{background:var(--hover)}.tarea.activa{background:var(--hover);box-shadow:0 0 0 1px var(--linea2) inset}.tarea .abrir{flex:1;min-width:0;justify-content:flex-start;gap:8px;padding:3px 6px;text-align:left}.tarea .abrir span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.tarea>button:last-child{min-width:24px;opacity:0}.tarea>button.nueva-ventana{opacity:1;flex:none;min-width:32px;min-height:32px;border:1px solid var(--linea2);background:var(--panel-2);color:var(--pri-t)}.tarea>button:focus-visible{opacity:1}.tarea>button.fijada{color:var(--pri);opacity:1}.nueva{display:flex;align-items:center;gap:8px;min-height:28px;margin-left:22px;padding:0 6px;font-size: var(--f-sec);text-align:left;color:var(--txt3)}.pie{display:grid;gap:3px;margin-top:auto;padding-top:8px;border-top:1px solid var(--linea)}.pie button{justify-content:flex-start;gap:8px;padding:0 8px;min-height:28px;font-size: var(--f-sec)}.pie button:disabled{opacity:.45}.pie kbd{margin-left:auto;font: 0.625rem var(--mono);color:var(--txt3)}@media(max-width:720px){.arbol{position:absolute;inset:0;width:100%;pointer-events:auto;transform:translateX(calc(-100% - 60px));box-shadow:var(--sombra-menu);z-index:31;transition:transform .2s}.arbol.menu-abierto{transform:none}}</style>
