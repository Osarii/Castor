<script lang="ts">
  import CabeceraPanel from '$lib/ui/CabeceraPanel.svelte';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import '$lib/ui/paginaPanel.css';
  import { suave } from '$lib/ui/transicion';
  import { gruposArbol, type FiltroArbol } from './arbolModelo';
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { irProyecto, irTarea, nav, proyectos, cargarProyectos, tareasUI, tareasVisibles, fijarTarea, abrirPestanaTarea, cerrarMenuMovil } from '$lib/estado';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { abrirTrabajo, enfocarVentanaActiva } from './escritorio.svelte';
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
    enfocarVentanaActiva();
  }
  function nueva(proyecto = '') { proyectoInicial = proyecto; modalTarea = true; }
  function siguiente() { const t = siguienteQueNecesita(tareas, nav.tarea); if (t) abrir(t); }
</script>
<svelte:window onkeydown={(e) => { if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'j') { e.preventDefault(); siguiente(); } }} onkeydowncapture={(e) => { if (e.key === 'Escape' && (movil.current ? nav.menuMovil : nav.arbolVisible) && !menu && !modalProyecto && !modalTarea && !document.querySelector('[role="dialog"], dialog[open], [role="menu"]')) { e.preventDefault(); e.stopPropagation(); cerrarProyectos(); } }} />
<aside data-recorrido="arbol" class="arbol app-sidebar pagina-panel" class:menu-abierto={nav.menuMovil} inert={movil.current && !nav.menuMovil} aria-label="Proyectos y tareas">
  <CabeceraPanel titulo="Proyectos" icono="maletin" detalle={`${proyectos.lista.length} ${proyectos.lista.length === 1 ? 'proyecto' : 'proyectos'}`} pagina>
    {#snippet acciones()}
      <button class="b solo-icono" title="Añadir proyecto" aria-label="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button>
      <button class="b fantasma solo-icono" aria-label="Cerrar proyectos" onclick={cerrarProyectos}><Icono nombre="cerrar" /></button>
    {/snippet}
  </CabeceraPanel>
  {#if tareas.length}
    <div class="filtros">
      <BarraAcciones etiqueta="Estado de las tareas">
        {#each [{ id: 'todas', nombre: 'Todas', cantidad: tareas.length }, { id: 'trabajando', nombre: 'En curso', cantidad: trabajando }, { id: 'necesita', nombre: 'Te necesitan', cantidad: necesitan.length }] as const as opcion}
          <button aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.nombre} <span>{opcion.cantidad}</span></button>
        {/each}
      </BarraAcciones>
    </div>
  {/if}
  <div class="proyectos-lista">
    {#if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
    {:else if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos." detalle={proyectos.error.mensaje}>
        <button class="b" disabled={proyectos.cargando} onclick={() => void cargarProyectos()}>Reintentar carga de proyectos</button>
      </EstadoVacio>
    {:else if !proyectos.lista.length}
      <EstadoVacio icono="maletin" titulo="Aún no hay proyectos" detalle="Añade un proyecto para empezar." />
    {/if}
  {#each grupos as grupo (grupo.proyecto.id)}
    {@const p = grupo.proyecto}
    <section class="grupo" class:proyecto-activo={nav.proyecto === p.id} aria-label={p.nombre}><div class="fila"><button class="plegar" class:plegado={cerrados[p.id]} aria-expanded={!cerrados[p.id]} aria-controls={`tareas-${p.id}`} aria-label={`${cerrados[p.id] ? 'Expandir' : 'Plegar'} ${p.nombre}`} onclick={() => cerrados[p.id] = !cerrados[p.id]}><Icono nombre="sig" /></button><button class="nombre" aria-current={nav.proyecto === p.id && !nav.tarea ? 'page' : undefined} title={p.nombre} aria-haspopup="menu" onclick={() => irProyecto(p.id)} oncontextmenu={(e) => menuProyecto(e, p)} onkeydown={(e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) menuProyecto(e, p); }}>{p.nombre}</button><button aria-label={`Nueva tarea en ${p.nombre}`} onclick={() => nueva(p.id)}><Icono nombre="mas" /></button></div>
      <p class="resumen-proyecto">{[`${grupo.total} tareas`, nav.proyecto === p.id ? 'Activo' : '', grupo.trabajando ? `${grupo.trabajando} en curso` : '', grupo.necesitan ? `${grupo.necesitan} te necesitan` : ''].filter(Boolean).join(' · ')}</p>
      {#if !cerrados[p.id]}<div id={`tareas-${p.id}`} transition:suave={{ soloOpacidad:true }}>{#each grupo.tareas as t (t.id)}<div class:activa={nav.tarea === t.id} class="tarea"><button class="abrir" aria-current={nav.tarea === t.id ? 'page' : undefined} aria-haspopup="menu" onclick={(e) => e.metaKey || e.ctrlKey ? abrirOtra(t) : abrir(t)} oncontextmenu={(e) => abrirMenu(e, t)} onkeydown={(e) => teclaMenu(e, t)}><IconoEstado estado={t.estado} /><span title={t.titulo}>{t.titulo}</span></button><button class="nueva-ventana" aria-label={`Abrir en ventana nueva: ${t.titulo}`} title="Abrir en ventana nueva" onclick={() => abrirOtra(t)}><Icono nombre="monitor" /></button><button aria-label={t.fijada ? 'Desfijar tarea' : 'Fijar tarea'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button></div>{/each}</div>{/if}
    </section>
  {:else}
    {#if proyectos.lista.length}
      <EstadoVacio icono="buscar" titulo="No hay coincidencias con estos filtros.">
        <button class="b" onclick={() => { filtro = 'todas'; }}>Mostrar todos los proyectos</button>
      </EstadoVacio>
    {/if}
  {/each}
  </div>
  <div class="pie"><button disabled={!necesitan.length} onclick={siguiente}><Icono nombre="campana" />Siguiente que te necesita <kbd>⌘⇧J</kbd></button></div>
</aside>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} /><MenuTarea {menu} alCerrar={() => (menu = null)} /><NuevaTarea abierto={modalTarea} proyectoInicial={proyectoInicial} alCerrar={() => modalTarea = false} />

<style>
  .arbol{height:100%;display:flex;flex-direction:column;gap:0;padding:0;overflow:hidden;border-radius:inherit;background:var(--panel);color:var(--txt);font-size:var(--f-sec)}
  .fila,.tarea,.abrir,.pie button{display:flex;align-items:center;gap:6px;min-width:0}
  button{min-height:32px;border-radius:var(--r-control);color:var(--txt2)}button:hover{background:var(--hover);color:var(--txt)}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:1px}
  .fila>button:not(.nombre),.tarea>button{display:grid;place-items:center;min-width:28px;flex:none}

  .filtros{padding:var(--s2);border-bottom:1px solid var(--linea)}
  .proyectos-lista{flex:1;min-height:0;overflow:auto;padding:var(--s2)}
  .filtros button{display:flex;align-items:center;gap:4px;padding:4px 6px;font-size:.6875rem;border:1px solid transparent}
  .filtros [aria-pressed='true']{background:var(--sidebar-activo);color:var(--sidebar-activo-texto);border-color:var(--linea2)}
  .grupo{padding-block:6px 10px;border-bottom:1px solid var(--linea)}.proyecto-activo .fila,.activa{background:var(--panel-2);border-radius:var(--r-control)}
  .nombre,.tarea .abrir{flex:1;min-width:0;text-align:left}.nombre,.abrir span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.nombre{font-weight:700;color:var(--txt)}
  .resumen-proyecto{font-size:.6875rem;color:var(--txt2);font-variant-numeric:tabular-nums;margin:2px 0 4px 34px}
  .plegar :global(.ic){transform:rotate(90deg);width:14px;height:14px}.plegado :global(.ic){transform:none}
  .tarea{margin-left:20px;border-radius:var(--r-control)}.tarea .abrir{display:flex;justify-content:flex-start;padding:4px}.abrir :global(svg){flex:none}
  .tarea>button:last-child{opacity:0}.tarea:hover>button:last-child,.tarea:focus-within>button:last-child,.tarea>button.fijada{opacity:1}.fijada{color:var(--pri-t)}
  .pie{flex:none;border-top:1px solid var(--linea);padding:var(--s2)}.pie button{width:100%;text-align:left;font-size:inherit;flex-wrap:wrap}.pie button:disabled{opacity:.45}.pie kbd{margin-left:auto;font: .625rem var(--mono)}
  @media(hover:none){.tarea>button:last-child{opacity:1}}
  @media(pointer:coarse){button,.filtros button,.fila>button,.tarea>button{min-height:44px;min-width:44px}.tarea{margin-left:0}}
  @media(max-width:720px){.arbol{position:absolute;inset:0;width:100%;pointer-events:auto;transform:translateX(calc(-100% - 60px));z-index:31}.arbol.menu-abierto{transform:none}}

</style>
