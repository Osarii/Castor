<script lang="ts">
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { suave } from '$lib/ui/transicion';
  import { gruposArbol, type FiltroArbol } from './arbolModelo';
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { proyectos, cargarProyectos, tareasUI, tareasVisibles, fijarTarea, abrirPestanaTarea } from '$lib/estado';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { esNavegacionEnfocada, usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irProyecto, irTarea, cerrarMenuMovil } = usarNavegacion();
  let { abierto, columnaUnica = false }: { abierto?: boolean; columnaUnica?: boolean } = $props();
  const movil = new MediaQuery('(max-width: 720px)');
  const visible = $derived(abierto ?? (movil.current ? nav.menuMovil : nav.arbolVisible));
  let raiz: HTMLElement;
  let botonCerrar = $state<HTMLButtonElement>();
  $effect(() => {
    if (visible && columnaUnica) void tick().then(() => botonCerrar?.focus({ preventScroll:true }));
  });
  function recuperarFoco() {
    const ventana = raiz?.parentElement;
    void tick().then(() => (ventana?.querySelector<HTMLButtonElement>('[data-proyectos]') ??
      document.querySelector<HTMLButtonElement>('[data-proyectos]') ?? ventana?.querySelector('main'))?.focus({ preventScroll:true }));
  }
  import { abrirTrabajo, enfocarVentanaActiva } from './escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from './MenuTarea.svelte';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let modalProyecto = $state(false), modalTarea = $state(false), proyectoInicial = $state('');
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
    if (movil.current) cerrarMenuMovil();
    else nav.arbolVisible = false;
    recuperarFoco();
  }
  const tareas = $derived(tareasVisibles());
  let filtro = $state<FiltroArbol>('todas');
  const grupos = $derived(gruposArbol(proyectos.lista, tareas, filtro));
  const trabajando = $derived(tareas.filter(t => t.estado === 'trabajando').length);
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita'));
  function cerrarAlNavegar() {
    if (!visible) return;
    if (columnaUnica) cerrarProyectos();
    else if (movil.current) cerrarMenuMovil();
  }
  function abrirProyecto(id: string) { cerrarAlNavegar(); irProyecto(id); }
  function abrir(t: (typeof tareas)[number]) { cerrarAlNavegar(); abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, 'chat'); tareasUI.buscarAbierto = false; cerrarMenuMovil(); }
  function abrirOtra(t: (typeof tareas)[number]) {
    abrirPestanaTarea(t.id); abrirTrabajo(t.proyecto.id, t.id); cerrarMenuMovil();
    enfocarVentanaActiva();
  }
  function nueva(proyecto = '') { proyectoInicial = proyecto; modalTarea = true; }
  function siguiente() { const t = siguienteQueNecesita(tareas, nav.tarea); if (t) abrir(t); }
</script>
<svelte:window onkeydown={(e) => { if (!e.defaultPrevented && esNavegacionEnfocada(nav) && (e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'j') { e.preventDefault(); siguiente(); } }} onkeydowncapture={(e) => { if (e.key === 'Escape' && visible && esNavegacionEnfocada(nav) && !menu && !modalProyecto && !modalTarea && !document.querySelector('[role="dialog"], dialog[open], [role="menu"], .popover-vista[open]')) { e.preventDefault(); e.stopPropagation(); cerrarProyectos(); } }} />
<aside bind:this={raiz} data-recorrido="arbol" class="arbol vista-escritorio" class:columna-unica={columnaUnica} hidden={!visible} aria-label="Proyectos y tareas">
  <header class="barra-vista-app">
    <h2 class="titulo-vista-app">Proyectos</h2>
    <span class="pildora-vista">{proyectos.lista.length}</span>
    <span class="relleno-vista"></span>
    <button class="control-vista icono-vista primaria-vista" title="Añadir proyecto" aria-label="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button>
    <button bind:this={botonCerrar} class="control-vista icono-vista" title="Cerrar proyectos" aria-label="Cerrar proyectos" onclick={cerrarProyectos}><Icono nombre="cerrar" /></button>
  </header>
  <div class="proyectos-lista desplazable-vista">
    {#if tareas.length}
      <div class="filtros" role="group" aria-label="Estado de las tareas">
        {#each [{ id: 'todas', nombre: 'Todas', cantidad: tareas.length }, { id: 'trabajando', nombre: 'En curso', cantidad: trabajando }, { id: 'necesita', nombre: 'Te necesitan', cantidad: necesitan.length }] as const as opcion}
          <button class="control-vista" aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.nombre} <span>{opcion.cantidad}</span></button>
        {/each}
      </div>
    {/if}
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
      {@const resumen = [`${grupo.total} tareas`, nav.proyecto === p.id ? 'Activo' : '', grupo.trabajando ? `${grupo.trabajando} en curso` : '', grupo.necesitan ? `${grupo.necesitan} te necesitan` : ''].filter(Boolean).join(' · ')}
      <section class="grupo" class:proyecto-activo={nav.proyecto === p.id} aria-label={p.nombre}>
        <div class="fila">
          <button class="plegar" class:plegado={cerrados[p.id]} aria-expanded={!cerrados[p.id]} aria-controls={`tareas-${p.id}`}
            aria-label={`${cerrados[p.id] ? 'Expandir' : 'Plegar'} ${p.nombre}`} onclick={() => cerrados[p.id] = !cerrados[p.id]}><Icono nombre="sig" /></button>
          <button class="nombre fila-vista" aria-current={nav.proyecto === p.id && !nav.tarea ? 'page' : undefined}
            title={`${p.nombre} · ${resumen}`} aria-label={p.nombre} aria-haspopup="menu"
            onclick={() => abrirProyecto(p.id)} oncontextmenu={(e) => menuProyecto(e, p)}
            onkeydown={(e) => { if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) menuProyecto(e, p); }}>
            <strong>{p.nombre}</strong><small class="resumen-proyecto">{resumen}</small>
          </button>
          <button aria-label={`Nueva tarea en ${p.nombre}`} onclick={() => nueva(p.id)}><Icono nombre="mas" /></button>
        </div>
        <div id={`tareas-${p.id}`}>
          {#if !cerrados[p.id]}
            <div transition:suave={{ soloOpacidad:true }}>
              {#each grupo.tareas as t (t.id)}
                <div class:activa={nav.tarea === t.id} class="tarea">
                  <button class="abrir fila-vista" aria-current={nav.tarea === t.id ? 'page' : undefined} aria-haspopup="menu"
                    onclick={(e) => e.metaKey || e.ctrlKey ? abrirOtra(t) : abrir(t)} oncontextmenu={(e) => abrirMenu(e, t)} onkeydown={(e) => teclaMenu(e, t)}>
                    <IconoEstado estado={t.estado} /><span title={t.titulo}>{t.titulo}</span>
                  </button>
                  <button class="nueva-ventana" aria-label={`Abrir en ventana nueva: ${t.titulo}`} title="Abrir en ventana nueva" onclick={() => abrirOtra(t)}><Icono nombre="monitor" /></button>
                  <button aria-label={t.fijada ? 'Desfijar tarea' : 'Fijar tarea'} class:fijada={t.fijada} onclick={() => fijarTarea(t.id)}><Icono nombre="fijar" /></button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </section>
    {:else}
      {#if proyectos.lista.length}
        <EstadoVacio icono="buscar" titulo="No hay coincidencias con estos filtros.">
          <button class="b" onclick={() => { filtro = 'todas'; }}>Mostrar todos los proyectos</button>
        </EstadoVacio>
      {/if}
    {/each}
  </div>
  <div class="pie"><button class="control-vista" disabled={!necesitan.length} onclick={siguiente}><Icono nombre="campana" />Siguiente que te necesita <kbd>⌘⇧J</kbd></button></div>
</aside>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} /><MenuTarea {menu} alCerrar={() => (menu = null)} /><NuevaTarea abierto={modalTarea} proyectoInicial={proyectoInicial} alCerrar={() => modalTarea = false} />

<style>
  .arbol { flex:0 0 clamp(220px, 26%, 300px); height:100%; display:flex; flex-direction:column; overflow:hidden; border-right:1px solid var(--borde-vista); background:var(--lateral-vista); font-size:var(--f-sec); }
  .arbol.columna-unica { flex:1; border-right:0; }
  .fila, .tarea, .abrir, .pie button { display:flex; align-items:center; gap:4px; min-width:0; }
  .fila button, .tarea button { min-height:36px; border-radius:var(--r-sm); color:var(--txt2); }
  .fila button:hover, .tarea button:hover { background:var(--hover-vista); color:var(--txt); }
  .fila > button:not(.nombre), .tarea > button { display:grid; place-items:center; min-width:26px; flex:none; }
  .fila :global(.ic), .tarea :global(.ic) { width:14px; height:14px; }
  .filtros { display:flex; flex-wrap:wrap; gap:2px; padding:2px 0 6px; border-bottom:1px solid var(--borde-vista); }
  .filtros button { gap:3px; padding-inline:5px; }
  .filtros span { color:var(--txt3); font-size:var(--f-etiqueta); }
  .arbol .proyectos-lista { padding:0 6px 6px; scroll-padding-block-end:6px; }
  .grupo { padding:3px 0; border-bottom:1px solid var(--borde-vista); }
  .nombre, .tarea .abrir { flex:1; text-align:left; min-width:0; }
  .nombre > *, .abrir span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .fila .nombre { display:grid; align-content:center; line-height:1.25; color:var(--txt); padding-inline:4px; }
  .nombre strong { font-weight:650; }
  .resumen-proyecto { color:var(--txt3); font-size:var(--f-etiqueta);  }
  .proyecto-activo .resumen-proyecto { color:var(--txt2); }
  .plegar :global(.ic) { transform:rotate(90deg); }
  .plegado :global(.ic) { transform:none; }
  .tarea { margin-left:16px; }
  .tarea .abrir { display:flex; padding-inline:6px; }
  .activa { background:var(--hover-vista); border-radius:var(--r-sm); }
  .tarea > button:last-child { opacity:0; }
  .tarea:hover > button:last-child, .tarea:focus-within > button:last-child, .tarea > button.fijada { opacity:1; }
  .pie { flex:none; border-top:1px solid var(--borde-vista); padding:4px 6px calc(4px + var(--reserva-launchpad, 0px)); }
  .pie button { width:100%; text-align:left; }
  .pie kbd { margin-left:auto; font:var(--f-etiqueta) var(--mono); }
  @media(hover:none) { .tarea > button:last-child { opacity:1; } }
  @media(any-pointer:coarse) {
    .fila button, .tarea button { min-height:44px; min-width:44px; }
    .tarea { margin-left:0; }
  }
</style>
