<script lang="ts">
  import { getContext } from 'svelte';
  import { usarNavegacion, esNavegacionEnfocada } from '$lib/estado/navegacion.svelte';
  const { nav, irTarea } = usarNavegacion();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);

  import { proyectos, tareasUI, tareasVisibles, abrirPestanaTarea } from '$lib/estado';
  import { resumenTarea, siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';

  type Tarea = ReturnType<typeof tareasVisibles>[number];
  let modalProyecto = $state(false), modalTarea = $state(false), sel = $state(0);
  let busqueda = $state(''), filtro = $state('todas');
  let vista = $state<'todas' | 'activas' | 'pausa'>('todas');
  const vistas = [{ id: 'todas', nombre: 'Todas' }, { id: 'activas', nombre: 'Activas' }, { id: 'pausa', nombre: 'En pausa' }] as const;
  const todas = $derived(tareasVisibles());
  const tareas = $derived(todas.filter((t) =>
    (vista === 'todas' || (vista === 'pausa' ? t.estado === 'dormida' : ['necesita', 'error', 'trabajando'].includes(t.estado))) &&
    (filtro === 'todas' || t.estado === filtro) &&
    `${t.titulo} ${t.proyecto.nombre}`.toLocaleLowerCase('es').includes(busqueda.trim().toLocaleLowerCase('es'))
  ));
  const sinVer = (t: Tarea) => t.estado === 'hecha' && tareasUI.vistas[t.id] !== t.firma;
  const grupos = $derived([
    { id: 'necesita', titulo: 'Te necesita', color: 'var(--atn)', tareas: tareas.filter((t) => t.estado === 'necesita' || t.estado === 'error') },
    { id: 'trabajando', titulo: 'Trabajando', color: 'var(--pri-t)', tareas: tareas.filter((t) => t.estado === 'trabajando') },
    { id: 'sin-ver', titulo: 'Terminada sin ver', color: 'var(--ok)', tareas: tareas.filter(sinVer) },
    { id: 'reposo', titulo: 'En reposo', color: 'var(--txt3)', tareas: tareas.filter((t) => t.estado === 'dormida' || (t.estado === 'hecha' && !sinVer(t))) },
  ].filter((g) => g.tareas.length));
  const plana = $derived(grupos.flatMap((g) => g.tareas));
  $effect(() => { sel = Math.min(sel, Math.max(0, plana.length - 1)); });
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);

  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: Tarea, el = e.currentTarget as HTMLElement) {
    const r = el.getBoundingClientRect(), m = e.type === 'contextmenu';
    e.preventDefault(); e.stopPropagation(); menu = { id: t.id, proyecto: t.proyecto.id, fijada: t.fijada, titulo: t.titulo, x: m ? (e as MouseEvent).clientX : r.left + 28, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function abrir(t: Tarea) { abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, tareasUI.pestanas[t.id] ?? 'chat'); }
  function siguiente() { const t = siguienteQueNecesita(tareas); if (t) abrir(t); }
  function teclas(e: KeyboardEvent) {
    if (!visible() || !esNavegacionEnfocada(nav) || e.defaultPrevented) return;
    if (menu || modalProyecto || modalTarea || tareasUI.buscarAbierto || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.closest('input, textarea, select, [contenteditable], button:not(.fila), a')) return;
    if ((e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) && plana[sel]) { const f = document.querySelectorAll<HTMLElement>('.trabajo .fila')[sel]; if (f) { f.focus(); abrirMenu(e, plana[sel], f); } return; }
    if (e.key === 'j' || e.key === 'ArrowDown') { sel = Math.min(sel + 1, plana.length - 1); e.preventDefault(); }
    else if (e.key === 'k' || e.key === 'ArrowUp') { sel = Math.max(sel - 1, 0); e.preventDefault(); }
    else if (e.key === 'Enter' && plana[sel]) { abrir(plana[sel]); e.preventDefault(); }
  }
</script>

<svelte:window onkeydown={teclas} />

<section class="trabajo">
  <header class="barra-vista">
    <h1>Trabajo</h1>
    {#if tareas.length}<span class="sub">{tareas.length} {tareas.length === 1 ? 'tarea' : 'tareas'}{necesitan ? ` · ${necesitan} te ${necesitan === 1 ? 'necesita' : 'necesitan'}` : ''}</span>{/if}
    <div class="acciones">
      {#if necesitan}<button class="b fantasma" onclick={siguiente}>Siguiente que me necesita <kbd>⌘⇧J</kbd></button>{/if}
      {#if proyectos.lista.length}<button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button>{/if}
    </div>
  </header>

  <div class="work-views" role="group" aria-label="Vistas del tablero">
    <span class="board-label"><Icono nombre="maletin" />Tablero</span>
    {#each vistas as v (v.id)}
      <button class:activa={vista === v.id} aria-pressed={vista === v.id} onclick={() => { vista = v.id; filtro = 'todas'; }}>{v.nombre}</button>
    {/each}
  </div>
  <div class="work-filters">
    <label class="work-search"><Icono nombre="buscar" /><input aria-label="Buscar tareas" placeholder="Buscar una tarea o proyecto…" bind:value={busqueda} /></label>
    <select aria-label="Filtrar tareas por estado" bind:value={filtro}><option value="todas">Todos los estados</option><option value="necesita">Te necesita</option><option value="trabajando">Trabajando</option><option value="hecha">Terminadas</option><option value="dormida">En pausa</option><option value="error">Con errores</option></select>
    <span>{tareas.length} {tareas.length === 1 ? 'tarea' : 'tareas'}</span>
  </div>
  <div class="lista" data-recorrido="bandeja" role="listbox" aria-label="Tareas por estado" tabindex="-1">
    {#if !proyectos.cargado && !proyectos.lista.length}
      <div class="esqueleto" role="status" aria-label="Cargando tareas"><i></i><i></i><i></i></div>
    {:else if proyectos.error}
      <div class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudieron cargar los proyectos</strong><span>Revisa la conexión con el servidor local.</span></div></div>
    {:else if !proyectos.lista.length}
      <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Todavía no hay proyectos</strong><p>Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente.</p><button class="b primario" onclick={() => (modalProyecto = true)}><Icono nombre="mas" />Añadir proyecto</button></div>
    {:else if !tareas.length && todas.length}
      <div class="vacio"><span class="circ"><Icono nombre="buscar" /></span><strong>No hay coincidencias</strong><p>Prueba otra búsqueda o cambia el filtro de estado.</p><button class="b" onclick={() => { busqueda = ''; filtro = 'todas'; vista = 'todas'; }}>Limpiar filtros</button></div>
    {:else if !tareas.length}
      <div class="vacio"><span class="circ"><Icono nombre="check" /></span><strong>No hay tareas</strong><p>Crea una tarea: Quimera propone las fases y nada se ejecuta hasta que apruebes la primera.</p><button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button></div>
    {:else}
      {#if tareasUI.error}<div class="banda aviso" role="status"><Icono nombre="alerta" /><div class="tx"><strong>No se pudo actualizar el estado</strong><span>Se muestra lo último que se cargó.</span></div></div>{/if}
      {#each grupos as g (g.id)}
        <div class="grupo" role="group" aria-label={g.titulo}>
          <div class="grupo-cab"><span class="lbl" style:color={g.color}>{g.titulo}</span><span class="cnt">{g.tareas.length}</span></div>
          {#each g.tareas as t (t.id)}
            {@const i = plana.indexOf(t)}
            <div class="ticket">
            <button class="fila" class:sel={i === sel} role="option" aria-selected={i === sel} onclick={() => abrir(t)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
              {#if g.id === 'sin-ver'}<span class="punto" aria-hidden="true"></span>{:else}<IconoEstado estado={t.estado} />{/if}
              <span class="t"><span class="ticket-project">{t.proyecto.nombre}</span><strong title={t.titulo}>{t.titulo}</strong><small>{resumenTarea(t.objetivo, t.estado)}</small></span>
              {#if t.agente}<span class="agente">{t.agente}</span>{/if}
            </button>
            <button class="ticket-menu" aria-label="Acciones de {t.titulo}" aria-haspopup="menu" aria-expanded={menu?.id === t.id} onclick={(e) => { sel = i; abrirMenu(e, t); }}><Icono nombre="ordenar" /></button>
            </div>
          {/each}
        </div>
      {/each}
    {/if}
  </div>
</section>

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<MenuTarea {menu} alCerrar={() => (menu = null)} />
<NuevaTarea abierto={modalTarea} alCerrar={() => (modalTarea = false)} />

<style>
  .trabajo { display: flex; flex-direction: column; height: calc(100% + 42px); margin: -18px -24px -24px; min-width: 0; }
  .lista { flex: 1; min-height: 0; overflow: auto; padding: 8px 8px 16px; outline: none; }
  .lista > .esqueleto, .lista > .banda { margin: 8px; }
  .grupo + .grupo { margin-top: 8px; }
  .grupo-cab { display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 10px; }
  .cnt { font: 500 var(--f-etiqueta) var(--mono); color: var(--txt3); }
  .fila { display: grid; grid-template-columns: 16px minmax(0, 1fr) auto; align-items: center; gap: 10px; width: 100%; min-height: 44px; padding: 4px 10px; border-radius: var(--r-panel); text-align: left; }
  .fila { transition: background-color var(--t-rapido); animation: entrar var(--t-medio) var(--e-out) both; }
  .fila:hover { background: var(--hover); }
  .fila.sel { background: var(--hover); box-shadow: 0 0 0 1px var(--linea2) inset; }
  .grupo { animation: entrar var(--t-medio) var(--e-out) both; }
  .grupo:nth-child(2) { animation-delay: 40ms; } .grupo:nth-child(3) { animation-delay: 80ms; } .grupo:nth-child(4) { animation-delay: 120ms; }
  .t { min-width: 0; display: grid; gap: 1px; }
  .t strong, .t small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .t strong { font-weight: 600; }
  .t small { font-size: var(--f-sec); color: var(--txt3); }
  .agente { font: 500 var(--f-etiqueta) var(--mono); color: var(--txt3); }
  .punto { width: 8px; height: 8px; margin: 0 4px; border-radius: 50%; background: var(--ok); }
  @container ventana (max-width:720px) { .trabajo { margin: -14px; height: calc(100% + 28px); } .barra-vista .acciones .fantasma { display: none; } }

  .trabajo .barra-vista { flex-wrap:wrap; min-height:68px; gap:10px; padding:18px 20px 12px; border:0; background:transparent; }
  .trabajo .barra-vista h1 { font-size:1.5rem; letter-spacing:-.055em; line-height:1.1; }
  .work-filters { display:flex; align-items:center; flex-wrap:wrap; gap:10px; padding:0 20px 16px; }
  .work-search { position:relative; display:flex; align-items:center; width:min(340px,100%); }
  .work-search :global(.ic) { position:absolute; left:12px; width:15px; height:15px; color:var(--txt3); }
  .work-search input, .work-filters select { border:1px solid var(--linea2); border-radius:8px; background:var(--panel); color:var(--txt); font: inherit; min-height:36px; padding:7px 11px; max-width:100%; }
  .work-search input { width:100%; padding-left:36px; }
  .work-filters > span { color:var(--txt3); font-size: 0.75rem; margin-left:auto; }
  .lista { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(220px,100%),1fr)); align-content:start; align-items:start; gap:14px; padding:0 20px 20px; }
  .lista > .vacio, .lista > .esqueleto, .lista > .banda { grid-column:1/-1; }
  .grupo, .grupo + .grupo { margin:0; min-height:220px; padding:8px; border:1px solid var(--lane-border); border-radius:9px; background:var(--lane-surface); animation:none; }
  .grupo-cab { justify-content:space-between; height:36px; padding:4px 6px 10px; }
  .grupo-cab .lbl { font: 650 0.6875rem var(--sans); letter-spacing:.01em; }
  .cnt { background:var(--panel); border:1px solid var(--linea); border-radius:6px; padding:1px 5px; }
  .fila { grid-template-columns:16px minmax(0,1fr); gap:9px; padding:13px 11px; min-height:84px; margin-bottom:8px; border:1px solid var(--ticket-line); background:var(--ticket-surface); border-radius:8px; box-shadow:0 1px 0 var(--resalte) inset; animation:none; }
  .fila.sel { box-shadow:0 0 0 1px var(--focus-line) inset; border-color:var(--focus-line); background:var(--focus-surface); }
  .fila .t strong { white-space:normal; overflow-wrap:anywhere; line-height:1.35; }
  .fila .t small { margin-top:5px; font-size: 0.6875rem; }
  .fila .agente { grid-column:2; justify-self:start; font-size: 0.625rem; border-radius:5px; padding:2px 5px; background:var(--panel-2); }
  .work-views { display:flex; align-items:center; flex-wrap:wrap; gap:5px; padding:0 20px 12px; border-bottom:1px solid var(--linea); margin-bottom:12px; }
  .board-label { display:flex; align-items:center; gap:7px; margin-right:12px; font-weight:650; font-size:.8125rem; }
  .board-label :global(.ic) { width:15px; color:var(--pri-t); }
  .work-views button { padding:5px 10px; border:1px solid transparent; border-radius:6px; color:var(--txt2); font-size:.75rem; }
  .work-views button:hover { background:var(--hover); }
  .work-views button.activa { background:var(--panel-2); border-color:var(--linea2); color:var(--txt); }
  .ticket { position:relative; margin-bottom:8px; }
  .ticket .fila { margin:0; align-items:start; padding-top:32px; min-height:116px; }
  .ticket-project { position:absolute; top:11px; left:12px; right:45px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:var(--f-sec); color:var(--txt3); }
  .ticket-menu { position:absolute; top:5px; right:5px; display:grid; place-items:center; width:36px; height:36px; border-radius:5px; color:var(--txt2); }
  .ticket-menu:hover, .ticket-menu[aria-expanded="true"] { background:var(--hover); color:var(--txt); }
  .ticket-menu :global(.ic) { width:15px; height:15px; }
  @container ventana (max-width:720px) { .work-views { padding-left:14px; padding-right:14px; } }
  @container ventana (max-width:720px) { .trabajo .barra-vista { padding:18px 14px 12px; } .work-filters { padding:0 14px 14px; } .lista { padding:0 14px 14px; grid-template-columns:1fr; } }
</style>
