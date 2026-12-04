<script lang="ts">
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { suave } from '$lib/ui/transicion';
  import { gruposArbol, type FiltroArbol } from './arbolModelo';
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { proyectos, cargarProyectos, tareasUI, tareasVisibles, fijarTarea, abrirPestanaTarea } from '$lib/estado';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { esNavegacionEnfocada, usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irProyecto, irTarea, irSeccion, cerrarMenuMovil } = usarNavegacion();
  import { usarMarcoVentana } from './marcoVentana';
  const marco = usarMarcoVentana();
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
  <header class="barra-vista-app" use:marco.arrastrar>
    <span class="relleno-vista"></span>
    <button class="control-vista icono-vista primaria-vista" title="Añadir proyecto" aria-label="Añadir proyecto" onclick={() => modalProyecto = true}><Icono nombre="mas" /></button>
    {#if columnaUnica}<button bind:this={botonCerrar} class="control-vista icono-vista" title="Cerrar proyectos" aria-label="Cerrar proyectos" onclick={cerrarProyectos}><Icono nombre="cerrar" /></button>{/if}
  </header>
  {#if tareas.length}
    <div class="segmentado" role="group" aria-label="Estado de las tareas">
      {#each [{ id: 'todas', nombre: 'Todas', cantidad: tareas.length }, { id: 'trabajando', nombre: 'En curso', cantidad: trabajando }, { id: 'necesita', nombre: 'Te necesitan', cantidad: necesitan.length }] as const as opcion}
        <button aria-pressed={filtro === opcion.id} title={`${opcion.nombre}: ${opcion.cantidad}`} onclick={() => filtro = opcion.id}>{opcion.nombre}</button>
      {/each}
    </div>
  {/if}
  <div class="proyectos-lista desplazable-vista">
    <button class="todas fila-vista" aria-current={nav.seccion === 'proyectos' && !nav.proyecto ? 'page' : undefined} onclick={() => { cerrarAlNavegar(); irSeccion('proyectos'); }}>
      <Icono nombre="check" /><span>Todas las tareas</span><small>{tareas.length}</small>
    </button>
    <h3 class="seccion-lateral">Proyectos</h3>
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
            <strong>{p.nombre}</strong>
            {#if grupo.necesitan}<span class="aviso-lateral" title={`${grupo.necesitan} te necesitan`}>{grupo.necesitan}</span>{:else}<small class="contador">{grupo.total || ''}</small>{/if}
          </button>
          <button class="al-pasar" aria-label={`Nueva tarea en ${p.nombre}`} title="Nueva tarea" onclick={() => nueva(p.id)}><Icono nombre="mas" /></button>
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
  .arbol { flex:0 0 clamp(220px, 24%, 280px); height:100%; display:flex; flex-direction:column; overflow:hidden; border-right:1px solid var(--borde-vista); background:var(--lateral-vidrio); -webkit-backdrop-filter:blur(24px) saturate(1.2); backdrop-filter:blur(24px) saturate(1.2); font-size:var(--f-base); }
  :global(:root:is([data-solido], .solido)) .arbol { background:var(--lateral-vista); -webkit-backdrop-filter:none; backdrop-filter:none; }
  .arbol.columna-unica { flex:1; border-right:0; }
  .arbol .barra-vista-app { background:transparent; border-bottom:0; }
  .fila, .tarea, .abrir, .pie button, .todas { display:flex; align-items:center; gap:6px; min-width:0; }
  .fila button, .tarea button, .todas { min-height:28px; border-radius:6px; color:var(--txt2); }
  .fila > button:not(.nombre), .tarea > button { display:grid; place-items:center; min-width:24px; flex:none; }
  .fila :global(.ic), .tarea :global(.ic), .todas :global(.ic) { width:14px; height:14px; }
  .arbol :global(:is(.fila-vista, .control-vista):is([aria-current], [aria-pressed='true'])) { box-shadow:none; background:var(--segmento-activo); color:var(--txt); }
  .segmentado { flex:none; display:flex; gap:2px; margin:0 8px 6px; padding:2px; border-radius:7px; background:var(--segmento-fondo); }
  .segmentado button { flex:1; min-width:0; min-height:22px; padding:0 6px; border-radius:5px; color:var(--txt2); font-size:var(--f-sec); font-weight:550; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .segmentado button:hover { color:var(--txt); }
  .segmentado button[aria-pressed='true'] { background:var(--segmento-activo); color:var(--txt); box-shadow:0 1px 2px #00000030; }
  .arbol .proyectos-lista { padding:0 8px 6px; scroll-padding-block-end:6px; }
  .todas { width:100%; padding-inline:8px; text-align:left; }
  .todas span, .nombre strong { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .todas small, .contador { color:var(--txt3); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
  .seccion-lateral { margin:12px 8px 2px; color:var(--txt3); font-size:var(--f-etiqueta); font-weight:650; }
  .grupo { padding:0; }
  .nombre, .tarea .abrir { flex:1; text-align:left; min-width:0; }
  .abrir span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .fila .nombre { display:flex; align-items:center; gap:6px; color:var(--txt); padding-inline:4px 8px; }
  .nombre strong { font-weight:550; }
  .aviso-lateral { min-width:16px; padding:0 5px; border-radius:8px; background:color-mix(in srgb, var(--atn) 22%, transparent); color:var(--atn); font-size:var(--f-etiqueta); font-weight:650; text-align:center; }
  .plegar { color:var(--txt3)!important; }
  .plegar :global(.ic) { width:12px!important; height:12px!important; transform:rotate(90deg); }
  .plegado :global(.ic) { transform:none; }
  .tarea { margin-left:22px; }
  .tarea .abrir { display:flex; gap:6px; padding-inline:6px; }
  .tarea :global(.estado) { flex:none; width:13px; height:13px; }
  .al-pasar, .tarea > button:not(.abrir) { opacity:0; }
  .fila:hover .al-pasar, .fila:focus-within .al-pasar, .tarea:hover > button, .tarea:focus-within > button, .tarea > button.fijada { opacity:1; }
  :is(.fila, .tarea) > button:not(.nombre, .abrir):hover { background:var(--hover-vista); color:var(--txt); }
  .pie { flex:none; padding:4px 8px calc(4px + var(--reserva-launchpad, 0px)); }
  .pie button { width:100%; min-height:28px; text-align:left; }
  .pie kbd { margin-left:auto; font:var(--f-etiqueta) var(--mono); }
  @media(hover:none) { .al-pasar, .tarea > button { opacity:1; } }
  @media(any-pointer:coarse) {
    .fila button, .tarea button, .todas, .segmentado button { min-height:44px; min-width:44px; }
    .tarea { margin-left:0; }
  }
</style>
