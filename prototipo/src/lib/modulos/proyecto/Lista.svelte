<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { getContext, type Snippet } from 'svelte';
  let { controlProyectos }: { controlProyectos?: Snippet } = $props();
  import { usarNavegacion, esNavegacionEnfocada } from '$lib/estado/navegacion.svelte';
  const { nav, irTarea } = usarNavegacion();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);

  import { proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, cargarProyectos } from '$lib/estado';
  // Si la carga falló (p. ej. el llavero no respondió con la Mac en reposo), se reintenta al volver a la app.
  function reintentarSiFallo() { if (proyectos.error && !proyectos.cargando && document.visibilityState === 'visible') void cargarProyectos(); }
  import { resumenTarea, siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Cuadricula from './Cuadricula.svelte';
  const CLAVE_MODO = 'quimera:inicio-trabajo';
  let modo = $state<'proyectos' | 'tareas'>(typeof localStorage !== 'undefined' && localStorage.getItem(CLAVE_MODO) === 'tareas' ? 'tareas' : 'proyectos');
  function cambiarModo(siguiente: typeof modo) {
    modo = siguiente;
    try { localStorage.setItem(CLAVE_MODO, siguiente); } catch { /* Solo esta sesión. */ }
  }
  let buscarProyecto = $state('');
  import { usarMarcoVentana } from '$lib/shell/marcoVentana';
  const marco = usarMarcoVentana();
  $effect(() => marco.unificar());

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
    { id: 'necesita', titulo: 'Te necesita', tareas: tareas.filter((t) => t.estado === 'necesita' || t.estado === 'error') },
    { id: 'trabajando', titulo: 'Trabajando', tareas: tareas.filter((t) => t.estado === 'trabajando') },
    { id: 'sin-ver', titulo: 'Terminada sin ver', tareas: tareas.filter(sinVer) },
    { id: 'reposo', titulo: 'En reposo', tareas: tareas.filter((t) => t.estado === 'dormida' || (t.estado === 'hecha' && !sinVer(t))) },
  ].filter((g) => g.tareas.length));
  const plana = $derived(grupos.flatMap((g) => g.tareas));
  $effect(() => { sel = Math.min(sel, Math.max(0, plana.length - 1)); });
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);
  const necesitanTodas = $derived(todas.filter((t) => t.estado === 'necesita').length);

  let lista = $state<HTMLDivElement>();
  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: Tarea, el = e.currentTarget as HTMLElement) {
    const r = el.getBoundingClientRect(), m = e.type === 'contextmenu';
    e.preventDefault(); e.stopPropagation(); menu = { id: t.id, proyecto: t.proyecto.id, fijada: t.fijada, titulo: t.titulo, x: m ? (e as MouseEvent).clientX : r.left + 28, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function abrir(t: Tarea) { abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, tareasUI.pestanas[t.id] ?? 'chat'); }
  function siguiente() { const t = siguienteQueNecesita(tareas); if (t) abrir(t); }
  function teclas(e: KeyboardEvent) {
    if (modo !== 'tareas' || !visible() || !esNavegacionEnfocada(nav) || e.defaultPrevented) return;
    if (menu || modalProyecto || modalTarea || tareasUI.buscarAbierto || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.closest('input, textarea, select, [contenteditable], button:not(.fila), a')) return;
    if (!plana.length) return;
    const filas = lista?.querySelectorAll<HTMLButtonElement>('.fila');
    if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
      const fila = filas?.[sel];
      if (fila) { fila.focus(); abrirMenu(e, plana[sel], fila); }
      return;
    }
    if (e.key === 'j' || e.key === 'ArrowDown') sel = Math.min(sel + 1, plana.length - 1);
    else if (e.key === 'k' || e.key === 'ArrowUp') sel = Math.max(sel - 1, 0);
    else if (e.key === 'Enter') { abrir(plana[sel]); e.preventDefault(); return; }
    else return;
    e.preventDefault();
    filas?.[sel]?.focus();
  }
</script>

<svelte:window onkeydown={teclas} onfocus={reintentarSiFallo} />
<svelte:document onvisibilitychange={reintentarSiFallo} />

<section class="trabajo vista-escritorio vidrio-vista" aria-label="Trabajo" transition:suave|global={{ soloOpacidad:true }}>
  <header class="barra-vista-app" use:marco.arrastrar>
    {@render controlProyectos?.()}
    <h2 class="solo-lector">{modo === 'proyectos' ? 'Proyectos' : 'Tareas'}</h2>
    <div class="segmentado-vista" role="group" aria-label="Mostrar">
      <button aria-pressed={modo === 'proyectos'} onclick={() => cambiarModo('proyectos')}>Proyectos</button>
      <button aria-pressed={modo === 'tareas'} onclick={() => cambiarModo('tareas')}>Tareas{#if necesitanTodas}<span class="aviso-seg">{necesitanTodas}</span>{/if}</button>
    </div>
    {#if modo === 'proyectos'}
      <span class="relleno-vista"></span>
      {#if proyectos.lista.length}<label class="entrada buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar proyectos" placeholder="Buscar proyectos…" bind:value={buscarProyecto} /></label>
      {/if}
      {#if proyectos.cargado && !proyectos.error}<button class="control-vista icono-vista primaria-vista" aria-label="Añadir proyecto" title="Añadir proyecto" onclick={() => (modalProyecto = true)}><Icono nombre="mas" /></button>{/if}
    {:else if todas.length}
      <span class="relleno-vista"></span>
      <label class="entrada buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar tareas" placeholder="Buscar tareas…" bind:value={busqueda} /></label>
      <select class="control-vista estado" aria-label="Filtrar tareas por estado" bind:value={filtro}><option value="todas">Todos los estados</option><option value="necesita">Te necesita</option><option value="trabajando">Trabajando</option><option value="hecha">Terminadas</option><option value="dormida">En pausa</option><option value="error">Con errores</option></select>
      <details class="popover-vista" use:plegable={{ popover:true }}>
        <summary class="control-vista icono-vista" aria-label="Vistas de tareas" title="Vistas de tareas"><Icono nombre="ordenar" /></summary>
        <div class="contenido-popover-vista vistas" role="group" aria-label="Vistas del tablero">
          {#each vistas as v (v.id)}
            <button class="control-vista" aria-pressed={vista === v.id} onclick={() => { vista = v.id; filtro = 'todas'; }}>{v.nombre}</button>
          {/each}
        </div>
      </details>
      {#if necesitan}<button class="control-vista icono-vista" aria-label="Siguiente que me necesita" title="Siguiente que me necesita (⌘⇧J)" onclick={siguiente}><Icono nombre="campana" /></button>{/if}
    {:else}
      <span class="relleno-vista"></span>
    {/if}
    {#if modo === 'tareas' && proyectos.lista.length}
      <button class="control-vista primaria-vista agregar" aria-label="Nueva tarea" title="Nueva tarea" onclick={() => (modalTarea = true)}><Icono nombre="mas" /><span>Nueva tarea</span></button>
    {:else if modo === 'tareas' && proyectos.cargado && !proyectos.error}
      <button class="control-vista primaria-vista agregar" aria-label="Añadir proyecto" title="Añadir proyecto" onclick={() => (modalProyecto = true)}><Icono nombre="mas" /><span>Añadir proyecto</span></button>
    {/if}
    {#if marco.activo}{@render marco.controles()?.()}{/if}
  </header>
  <div class="desplazable-vista">
    {#if tareasUI.error}<EstadoVacio tipo="error" titulo="No se pudo actualizar el estado" detalle="Se muestra lo último que se cargó." />{/if}
    {#if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando tareas…" />
    {:else if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje}>
        <button class="b" disabled={proyectos.cargando} onclick={() => void cargarProyectos()}>{proyectos.cargando ? 'Cargando…' : 'Reintentar'}</button>
      </EstadoVacio>
    {:else if modo === 'proyectos' && proyectos.lista.length}
      <Cuadricula busqueda={buscarProyecto} alAnadir={() => (modalProyecto = true)} />
    {:else if !proyectos.lista.length}
      <EstadoVacio icono="maletin" titulo="Todavía no hay proyectos" detalle="Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente." />
    {:else if !tareas.length && todas.length}
      <EstadoVacio icono="buscar" titulo="No hay coincidencias" detalle="Prueba otra búsqueda o cambia el filtro de estado.">
        <button class="b" onclick={() => { busqueda = ''; filtro = 'todas'; vista = 'todas'; }}>Limpiar filtros</button>
      </EstadoVacio>
    {:else if !tareas.length}
      <EstadoVacio icono="check" titulo="No hay tareas" detalle="Crea una tarea: Quimera propone las fases y nada se ejecuta hasta que apruebes la primera." />
    {:else}
      <div class="lista" bind:this={lista} data-recorrido="bandeja" role="region" aria-label="Tareas por estado">
        {#each grupos as g (g.id)}
          <section>
            <h3>{g.titulo} <span class="pildora-vista">{g.tareas.length}</span></h3>
            <ul class="grupo tarjetas">
              {#each g.tareas as t (t.id)}
                {@const i = plana.indexOf(t)}
                <li class="ticket">
                  <button class="fila tarjeta" class:activa-vista={i === sel} onclick={() => abrir(t)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
                    <span class="cabeza">
                      <span class="proyecto-nombre">{t.proyecto.nombre}</span>
                      {#if g.id === 'sin-ver'}<span class="punto" aria-label="Terminada sin ver"></span>{:else}<IconoEstado estado={t.estado} />{/if}
                    </span>
                    <strong title={t.titulo}>{t.titulo}</strong>
                    <small title={resumenTarea(t.objetivo, t.estado)}>{resumenTarea(t.objetivo, t.estado)}</small>
                    {#if t.agente}<span class="agente"><Icono nombre="agente" />{t.agente}</span>{/if}
                  </button>
                  <button class="control-vista icono-vista ticket-menu" aria-label="Acciones de {t.titulo}" aria-haspopup="menu" aria-expanded={menu?.id === t.id} onclick={(e) => { sel = i; abrirMenu(e, t); }}><Icono nombre="ordenar" /></button>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
    {/if}
  </div>
</section>

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<MenuTarea {menu} alCerrar={() => (menu = null)} />
<NuevaTarea abierto={modalTarea} alCerrar={() => (modalTarea = false)} />

<style>
  .trabajo { display:flex; flex-direction:column; height:100%; container:trabajo / inline-size; }
  .buscar { flex:0 1 240px; height:28px; min-width:60px; border-radius:7px; background:var(--segmento-fondo); border-color:transparent; }
  .solo-lector { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); margin:0; }
  .buscar :global(.ic) { width:14px; height:14px; flex:none; }
  .estado { max-width:28%; }
  .vistas { display:grid; gap:2px; width:max-content; }
  .vistas button { justify-content:flex-start; }
  .lista { padding:10px 18px 18px; }
  h3 { display:flex; align-items:center; gap:6px; min-height:30px; margin:8px 0 4px; padding-inline:2px; font-size:var(--f-sec); font-weight:650; color:var(--txt2); }
  .tarjetas { list-style:none; display:grid; grid-template-columns:repeat(auto-fill, minmax(260px, 1fr)); gap:10px; margin:0; padding:0; }
  .ticket { position:relative; min-width:0; }
  .tarjeta { display:grid; align-content:start; gap:6px; width:100%; min-width:0; min-height:124px; padding:12px 14px; border:1px solid var(--tarjeta-vidrio-borde); border-radius:14px; text-align:left; color:var(--txt); background:var(--tarjeta-vidrio);
    transition:border-color .2s var(--e-out), background-color .2s var(--e-out); }
  @media (hover:hover) and (pointer:fine) { .tarjeta:hover { border-color:var(--tarjeta-vidrio-borde-hover); background-color:var(--tarjeta-vidrio-hover); } }
  .tarjeta.activa-vista { border-color:var(--vidrio-pri-borde-hover); }
  .tarjeta:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .cabeza { display:flex; align-items:center; gap:7px; min-width:0; padding-inline-end:26px; }
  .proyecto-nombre { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--txt2); font-size:var(--f-sec); }
  .cabeza :global(.estado) { flex:none; width:14px; height:14px; }
  .tarjeta strong { display:-webkit-box; -webkit-line-clamp:2; line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; font-size:var(--f-base); font-weight:600; line-height:1.35; }
  .tarjeta small { display:-webkit-box; -webkit-line-clamp:2; line-clamp:2; -webkit-box-orient:vertical; overflow:hidden; color:var(--txt3); font-size:var(--f-sec); line-height:1.4; }
  .agente { display:inline-flex; align-items:center; gap:4px; align-self:end; width:fit-content; max-width:100%; margin-top:2px; padding:1px 8px; border-radius:10px; background:var(--segmento-fondo); color:var(--txt2); font-size:var(--f-etiqueta); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .agente :global(.ic) { width:11px; height:11px; flex:none; }
  .ticket-menu { position:absolute; top:8px; right:8px; min-height:26px!important; width:26px!important; border-radius:7px; opacity:0; transition:opacity .18s var(--e-out); }
  .ticket:hover .ticket-menu, .ticket:focus-within .ticket-menu, .ticket-menu[aria-expanded='true'] { opacity:1; }
  @media (prefers-reduced-motion:reduce) { .tarjeta { transition:none; } }
  @media (hover:none) { .ticket-menu { opacity:1; } }
  .aviso-seg { margin-inline-start:5px; padding:0 5px; border-radius:8px; background:color-mix(in srgb, var(--atn) 22%, transparent); color:var(--atn); font-size:var(--f-etiqueta); font-weight:650; }
  .punto { width:6px; height:6px; margin-inline:4px; border-radius:50%; background:var(--ok); }
  @container trabajo (max-width:480px) {
    .agregar span { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
    .agregar { padding-inline:8px; }
  }
  @media (any-pointer:coarse) { .buscar { height:44px; } .agregar { min-width:44px; } }
</style>
