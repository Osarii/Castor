<script lang="ts">
  import { suave } from '$lib/ui/transicion';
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
    { id: 'trabajando', titulo: 'Trabajando', color: 'var(--ok)', tareas: tareas.filter((t) => t.estado === 'trabajando') },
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

<section transition:suave|global={{ soloOpacidad:true }} class="trabajo">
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
      <div transition:suave|global class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudieron cargar los proyectos</strong><span>{proyectos.error.mensaje}</span></div></div>
    {:else if !proyectos.lista.length}
      <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Todavía no hay proyectos</strong><p>Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente.</p><button class="b primario" onclick={() => (modalProyecto = true)}><Icono nombre="mas" />Añadir proyecto</button></div>
    {:else if !tareas.length && todas.length}
      <div class="vacio"><span class="circ"><Icono nombre="buscar" /></span><strong>No hay coincidencias</strong><p>Prueba otra búsqueda o cambia el filtro de estado.</p><button class="b" onclick={() => { busqueda = ''; filtro = 'todas'; vista = 'todas'; }}>Limpiar filtros</button></div>
    {:else if !tareas.length}
      <div class="vacio"><span class="circ"><Icono nombre="check" /></span><strong>No hay tareas</strong><p>Crea una tarea: Quimera propone las fases y nada se ejecuta hasta que apruebes la primera.</p><button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button></div>
    {:else}
      {#if tareasUI.error}<div transition:suave|global class="banda aviso" role="status"><Icono nombre="alerta" /><div class="tx"><strong>No se pudo actualizar el estado</strong><span>Se muestra lo último que se cargó.</span></div></div>{/if}
      {#each grupos as g (g.id)}
        <div class="grupo" role="group" aria-label={g.titulo}>
          <div class="grupo-cab"><span class="lbl" style:color={g.color}>{g.titulo}</span><span class="cnt">{g.tareas.length}</span></div>
          {#each g.tareas as t (t.id)}
            {@const i = plana.indexOf(t)}
            <div transition:suave={{ lista:tareas.length }} class="ticket">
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
  .trabajo{display:flex;flex-direction:column;height:calc(100% + 42px);margin:-18px -24px -24px;min-width:0;container:trabajo / inline-size}
  .trabajo .barra-vista{flex-wrap:wrap;min-height:4.5rem;gap:10px;padding:20px 24px 12px;border:0;background:transparent}
  .trabajo .barra-vista h1{font-size:1.5rem;letter-spacing:-.025em;line-height:1.2}
  .work-views{display:flex;align-items:center;flex-wrap:wrap;gap:4px;padding:0 24px 16px}
  .board-label{display:flex;align-items:center;gap:7px;margin-right:12px;font-weight:650;font-size:var(--f-base)}.board-label :global(.ic){width:16px;color:var(--pri-t)}
  .work-views button{min-height:2.25rem;padding:5px 12px;border:1px solid transparent;border-radius:var(--r-control);color:var(--txt2);font-size:var(--f-sec)}.work-views button:hover{background:var(--hover)}.work-views button.activa{background:var(--panel-2);color:var(--txt)}
  .work-filters{display:flex;align-items:center;flex-wrap:wrap;gap:10px;padding:0 24px 20px}
  .work-search{position:relative;display:flex;align-items:center;width:min(22rem,100%)}.work-search :global(.ic){position:absolute;left:12px;width:16px;height:16px;color:var(--txt2)}
  .work-search input,.work-filters select{border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;min-height:2.5rem;padding:7px 11px;max-width:100%;min-width:0}
  .work-search input{width:100%;padding-left:36px}.work-search input::placeholder{color:var(--txt2)}.work-filters>span{color:var(--txt2);font-size:var(--f-sec);margin-left:auto}
  .lista{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(15rem,100%),1fr));align-content:start;align-items:start;gap:20px;flex:1;min-height:0;overflow:auto;padding:0 24px 24px}.lista>.vacio,.lista>.esqueleto,.lista>.banda{grid-column:1/-1}
  .grupo{min-width:0}.grupo-cab{display:flex;align-items:center;gap:8px;min-height:2.5rem;padding:0 4px 10px}.grupo-cab .lbl{font:650 var(--f-base) var(--sans);letter-spacing:0}.cnt{color:var(--txt2);font-size:var(--f-sec);font-variant-numeric:tabular-nums}
  .ticket{position:relative;margin-bottom:12px}.fila{display:grid;grid-template-columns:16px minmax(0,1fr);align-items:start;gap:10px;width:100%;min-height:8rem;padding:2.5rem 16px 16px;text-align:left;border:1px solid var(--ticket-line);border-radius:var(--r-panel);background:var(--ticket-surface);transition:none}
  .fila:hover{background:var(--hover)}.fila.sel{border-color:var(--focus-line)}.fila:focus-visible,.ticket-menu:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  .t{min-width:0;display:grid;gap:8px}.t strong{font-size:var(--f-base);font-weight:600;overflow-wrap:anywhere;line-height:1.4}.t small{color:var(--txt2);font-size:var(--f-sec);overflow-wrap:anywhere;line-height:1.5}
  .ticket-project{position:absolute;top:13px;left:16px;right:48px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:var(--f-sec);color:var(--txt2)}
  .agente{grid-column:2;justify-self:start;max-width:100%;overflow-wrap:anywhere;color:var(--txt2);font-size:var(--f-sec)}.punto{width:8px;height:8px;margin:4px;border-radius:50%;background:var(--ok)}
  .ticket-menu{position:absolute;top:5px;right:5px;display:grid;place-items:center;width:2.25rem;height:2.25rem;border-radius:var(--r-control);color:var(--txt2)}.ticket-menu:hover,.ticket-menu[aria-expanded='true']{background:var(--hover);color:var(--txt)}.ticket-menu :global(.ic){width:16px;height:16px}
  @container ventana (max-width:720px){.trabajo{margin:-14px;height:calc(100% + 28px)}.trabajo .barra-vista{padding:18px 14px 12px}.work-views{padding-inline:14px}.work-filters{padding:0 14px 16px}.lista{padding:0 14px 14px}.barra-vista .acciones{flex-wrap:wrap;margin-left:0}.barra-vista .acciones .fantasma{white-space:normal}}
  .lista:focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px}
  @media(pointer:coarse){
    .work-views button,.work-search input,.work-filters select{min-height:44px}
    .ticket-menu{width:44px;height:44px}
    .ticket-project{right:56px}
    .fila{padding-top:3.25rem}
  }
</style>
