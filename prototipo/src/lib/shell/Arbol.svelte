<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { gruposArbol, type FiltroArbol } from './arbolModelo';
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { irProyecto, irTarea, nav, proyectos, cargarProyectos, tareasUI, tareasVisibles, fijarTarea, abrirPestanaTarea, cerrarMenuMovil } from '$lib/estado';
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
  function cerrarProyectos() {
    nav.arbolVisible = false; cerrarMenuMovil();
    void tick().then(() => document.querySelector<HTMLButtonElement>('[data-proyectos]')?.focus());
  }
  const tareas = $derived(tareasVisibles());
  let filtro = $state<FiltroArbol>('todas');
  const grupos = $derived(gruposArbol(proyectos.lista, tareas, filtro));
  const trabajando = $derived(tareas.filter(t => t.estado === 'trabajando').length);
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita'));
  function abrir(t: (typeof tareas)[number]) { abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, 'chat'); tareasUI.buscarAbierto = false; cerrarMenuMovil(); }
  function abrirOtra(t: (typeof tareas)[number]) {
    abrirPestanaTarea(t.id); abrirTrabajo(t.proyecto.id, t.id); cerrarMenuMovil();
    void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus());
  }
  function nueva(proyecto = '') { proyectoInicial = proyecto; modalTarea = true; }
  function siguiente() { const t = siguienteQueNecesita(tareas, nav.tarea); if (t) abrir(t); }
</script>
<svelte:window onkeydown={(e) => { if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'j') { e.preventDefault(); siguiente(); } }} onkeydowncapture={(e) => { if (e.key === 'Escape' && (movil.current ? nav.menuMovil : nav.arbolVisible) && !menu && !modalProyecto && !modalTarea && !document.querySelector('[role="dialog"], [role="menu"]')) { e.preventDefault(); e.stopPropagation(); cerrarProyectos(); } }} />
<aside data-recorrido="arbol" class="arbol app-sidebar" class:menu-abierto={nav.menuMovil} inert={movil.current && !nav.menuMovil} aria-label="Proyectos y tareas">
  <header class="cabecera-proyectos"><div class="sec"><Icono nombre="maletin" /><h2>Proyectos</h2><span>{proyectos.lista.length}</span><button title="Añadir proyecto" aria-label="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button><button aria-label="Cerrar proyectos" onclick={cerrarProyectos}><Icono nombre="cerrar" /></button></div></header>
  <div class="filtros" role="group" aria-label="Estado de las tareas">
    {#each [{ id: 'todas', nombre: 'Todas', cantidad: tareas.length }, { id: 'trabajando', nombre: 'En curso', cantidad: trabajando }, { id: 'necesita', nombre: 'Te necesitan', cantidad: necesitan.length }] as const as opcion}
      <button aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.nombre} <span>{opcion.cantidad}</span></button>
    {/each}
  </div>
  {#if !proyectos.cargado && !proyectos.lista.length}<p role="status">Cargando proyectos…</p>{:else if proyectos.error}<p transition:suave|global role="alert">No se pudieron cargar los proyectos. {proyectos.error.mensaje}</p><button disabled={proyectos.cargando} onclick={() => void cargarProyectos()}>Reintentar carga de proyectos</button>{:else if !proyectos.lista.length}<p>Aún no hay proyectos. Añade un proyecto para empezar.</p>{/if}
  {#each grupos as grupo (grupo.proyecto.id)}
    {@const p = grupo.proyecto}
    <section class="grupo" class:proyecto-activo={nav.proyecto === p.id} aria-label={p.nombre}><div class="fila"><button class="plegar" class:plegado={cerrados[p.id]} aria-expanded={!cerrados[p.id]} aria-controls={`tareas-${p.id}`} aria-label={`${cerrados[p.id] ? 'Expandir' : 'Plegar'} ${p.nombre}`} onclick={() => cerrados[p.id] = !cerrados[p.id]}><Icono nombre="sig" /></button><button class="nombre" aria-current={nav.proyecto === p.id && !nav.tarea ? 'page' : undefined} title={p.nombre} aria-haspopup="menu" onclick={() => irProyecto(p.id)} oncontextmenu={(e) => menuProyecto(e, p)} onkeydown={(e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) menuProyecto(e, p); }}>{p.nombre}</button><button aria-label={`Nueva tarea en ${p.nombre}`} onclick={() => nueva(p.id)}><Icono nombre="mas" /></button></div>
      <p class="resumen-proyecto">{[`${grupo.total} tareas`, nav.proyecto === p.id ? 'Activo' : '', grupo.trabajando ? `${grupo.trabajando} en curso` : '', grupo.necesitan ? `${grupo.necesitan} te necesitan` : ''].filter(Boolean).join(' · ')}</p>
      {#if !cerrados[p.id]}<div id={`tareas-${p.id}`} transition:suave={{ soloOpacidad:true }}>{#each grupo.tareas as t (t.id)}<div class:activa={nav.tarea === t.id} class="tarea"><button class="abrir" aria-current={nav.tarea === t.id ? 'page' : undefined} aria-haspopup="menu" onclick={(e) => e.metaKey || e.ctrlKey ? abrirOtra(t) : abrir(t)} oncontextmenu={(e) => abrirMenu(e, t)} onkeydown={(e) => teclaMenu(e, t)}><IconoEstado estado={t.estado} /><span title={t.titulo}>{t.titulo}</span></button><button class="nueva-ventana" aria-label={`Abrir en ventana nueva: ${t.titulo}`} title="Abrir en ventana nueva" onclick={() => abrirOtra(t)}><Icono nombre="monitor" /></button><button aria-label={t.fijada ? 'Desfijar tarea' : 'Fijar tarea'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button></div>{/each}</div>{/if}
    </section>
  {:else}{#if proyectos.lista.length}<p role="status">No hay coincidencias con estos filtros.</p><button onclick={() => { filtro = 'todas'; }}>Mostrar todos los proyectos</button>{/if}{/each}
  <div class="pie"><button disabled={!necesitan.length} onclick={siguiente}><Icono nombre="campana" />Siguiente que te necesita <kbd>⌘⇧J</kbd></button></div>
</aside>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} /><MenuTarea {menu} alCerrar={() => (menu = null)} /><NuevaTarea abierto={modalTarea} proyectoInicial={proyectoInicial} alCerrar={() => modalTarea = false} />

<style>
  .arbol{height:100%;display:flex;flex-direction:column;gap:8px;padding:12px 8px;overflow:auto;border-radius:inherit;background:var(--lado);color:var(--txt);font-size:var(--f-sec)}
  .sec,.fila,.tarea,.abrir,.filtros,.pie button{display:flex;align-items:center;gap:6px;min-width:0}
  h2{flex:1;margin:0;font-size:1rem}
  button{min-height:32px;border-radius:var(--r-control);color:var(--txt2)}button:hover{background:var(--hover);color:var(--txt)}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:1px}
  .sec button,.fila>button:not(.nombre),.tarea>button{display:grid;place-items:center;min-width:28px;flex:none}

  .filtros{flex-wrap:wrap;gap:4px}.filtros button{display:flex;align-items:center;gap:4px;padding:4px 6px;font-size:.6875rem;border:1px solid transparent}
  .filtros [aria-pressed='true']{background:var(--sidebar-activo);color:var(--sidebar-activo-texto);border-color:var(--linea2)}
  .grupo{padding-block:6px 10px;border-bottom:1px solid var(--linea)}.proyecto-activo .fila,.activa{background:var(--panel-2);border-radius:var(--r-control)}
  .nombre,.tarea .abrir{flex:1;min-width:0;text-align:left}.nombre,.abrir span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.nombre{font-weight:700;color:var(--txt)}
  .resumen-proyecto{font-size:.6875rem;color:var(--txt2);font-variant-numeric:tabular-nums}.resumen-proyecto{margin:2px 0 4px 34px}
  .plegar :global(.ic){transform:rotate(90deg);width:14px;height:14px}.plegado :global(.ic){transform:none}
  .tarea{margin-left:20px;border-radius:var(--r-control)}.tarea .abrir{display:flex;justify-content:flex-start;padding:4px}.abrir :global(svg){flex:none}
  .tarea>button:last-child{opacity:0}.tarea:hover>button:last-child,.tarea>button:focus-visible,.tarea>button.fijada{opacity:1}.fijada{color:var(--pri-t)}
  .pie{margin-top:auto;border-top:1px solid var(--linea);padding-top:8px}.pie button{width:100%;text-align:left;font-size:inherit}.pie button:disabled{opacity:.45}.pie kbd{margin-left:auto;font: .625rem var(--mono)}
  @media(hover:none){.tarea>button:last-child{opacity:1}}
  @media(pointer:coarse){button,.filtros button,.sec button,.fila>button,.tarea>button{min-height:44px;min-width:44px}.tarea{margin-left:0}}
  @media(max-width:720px){.arbol{position:absolute;inset:0;width:100%;pointer-events:auto;transform:translateX(calc(-100% - 60px));z-index:31}.arbol.menu-abierto{transform:none}}

</style>
