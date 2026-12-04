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
  import PaginaPanel from '$lib/ui/PaginaPanel.svelte';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import SeccionPanel from '$lib/ui/SeccionPanel.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
    { id: 'necesita', titulo: 'Te necesita', tareas: tareas.filter((t) => t.estado === 'necesita' || t.estado === 'error') },
    { id: 'trabajando', titulo: 'Trabajando', tareas: tareas.filter((t) => t.estado === 'trabajando') },
    { id: 'sin-ver', titulo: 'Terminada sin ver', tareas: tareas.filter(sinVer) },
    { id: 'reposo', titulo: 'En reposo', tareas: tareas.filter((t) => t.estado === 'dormida' || (t.estado === 'hecha' && !sinVer(t))) },
  ].filter((g) => g.tareas.length));
  const plana = $derived(grupos.flatMap((g) => g.tareas));
  $effect(() => { sel = Math.min(sel, Math.max(0, plana.length - 1)); });
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);

  let lista = $state<HTMLDivElement>();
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

<svelte:window onkeydown={teclas} />

{#snippet barraFiltros()}
  <div class="filtros">
    <BarraAcciones etiqueta="Buscar y filtrar tareas">
      <label class="entrada buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar tareas" placeholder="Buscar una tarea o proyecto…" bind:value={busqueda} /></label>
      <select aria-label="Filtrar tareas por estado" bind:value={filtro}><option value="todas">Todos los estados</option><option value="necesita">Te necesita</option><option value="trabajando">Trabajando</option><option value="hecha">Terminadas</option><option value="dormida">En pausa</option><option value="error">Con errores</option></select>
    </BarraAcciones>
    <BarraAcciones etiqueta="Vistas del tablero">
      {#each vistas as v (v.id)}
        <button class="vista" aria-pressed={vista === v.id} onclick={() => { vista = v.id; filtro = 'todas'; }}>{v.nombre}</button>
      {/each}
      {#snippet acciones()}
        {#if necesitan}<button class="b fantasma" onclick={siguiente}>Siguiente que me necesita <kbd>⌘⇧J</kbd></button>{/if}
      {/snippet}
    </BarraAcciones>
  </div>
{/snippet}

<div class="trabajo" transition:suave|global={{ soloOpacidad:true }}>
  <PaginaPanel titulo="Trabajo" icono="maletin" barra={todas.length ? barraFiltros : undefined}
    detalle={tareas.length ? `${tareas.length} ${tareas.length === 1 ? 'tarea' : 'tareas'}${necesitan ? ` · ${necesitan} te ${necesitan === 1 ? 'necesita' : 'necesitan'}` : ''}` : undefined}>
    {#snippet acciones()}
      {#if proyectos.lista.length}<button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button>
      {:else if proyectos.cargado && !proyectos.error}<button class="b primario" onclick={() => (modalProyecto = true)}><Icono nombre="mas" />Añadir proyecto</button>{/if}
    {/snippet}
    {#if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando tareas…" />
    {:else if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje} />
    {:else if !proyectos.lista.length}
      <EstadoVacio icono="maletin" titulo="Todavía no hay proyectos" detalle="Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente." />
    {:else if !tareas.length && todas.length}
      <EstadoVacio icono="buscar" titulo="No hay coincidencias" detalle="Prueba otra búsqueda o cambia el filtro de estado.">
        <button class="b" onclick={() => { busqueda = ''; filtro = 'todas'; vista = 'todas'; }}>Limpiar filtros</button>
      </EstadoVacio>
    {:else if !tareas.length}
      <EstadoVacio icono="check" titulo="No hay tareas" detalle="Crea una tarea: Quimera propone las fases y nada se ejecuta hasta que apruebes la primera." />
    {:else}
      {#if tareasUI.error}<div transition:suave|global class="banda aviso" role="status"><Icono nombre="alerta" /><div class="tx"><strong>No se pudo actualizar el estado</strong><span>Se muestra lo último que se cargó.</span></div></div>{/if}
      <div class="lista" bind:this={lista} data-recorrido="bandeja" role="region" aria-label="Tareas por estado">
        {#each grupos as g (g.id)}
          <SeccionPanel titulo={g.titulo} detalle={String(g.tareas.length)}>
            <ul class="grupo">
              {#each g.tareas as t (t.id)}
                {@const i = plana.indexOf(t)}
                <li class="ticket">
                  <button class="fila" class:sel={i === sel} onclick={() => abrir(t)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
                      {#if g.id === 'sin-ver'}<span class="punto" aria-hidden="true"></span>{:else}<IconoEstado estado={t.estado} />{/if}
                      <span class="t"><strong title={t.titulo}>{t.titulo}</strong><small>{t.proyecto.nombre} · {resumenTarea(t.objetivo, t.estado)}</small></span>
                      {#if t.agente}<span class="agente">{t.agente}</span>{/if}
                  </button>
                  <button class="ticket-menu" aria-label="Acciones de {t.titulo}" aria-haspopup="menu" aria-expanded={menu?.id === t.id} onclick={(e) => { sel = i; abrirMenu(e, t); }}><Icono nombre="ordenar" /></button>
                </li>
              {/each}
            </ul>
          </SeccionPanel>
        {/each}
      </div>
    {/if}
  </PaginaPanel>
</div>

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<MenuTarea {menu} alCerrar={() => (menu = null)} />
<NuevaTarea abierto={modalTarea} alCerrar={() => (modalTarea = false)} />

<style>
  .trabajo { height: calc(100% + 42px); margin: -18px -24px -24px; min-width: 0; }
  .filtros, .lista { display: grid; gap: var(--s2); }
  .lista { gap: var(--s4); }
  .buscar { flex: 1 1 15rem; }
  .buscar :global(.ic) { width: 16px; }
  select { min-height: var(--h-control-g); max-width: 100%; padding-inline: var(--s2); border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--campo); }
  .vista { min-height: var(--h-control); padding: var(--s1) var(--s2); border-radius: var(--r-sm); color: var(--txt2); }
  .vista:hover, .vista[aria-pressed='true'] { background: var(--sel); color: var(--txt); }
  .vista[aria-pressed='true'] { font-weight: 700; }
  .grupo { list-style: none; margin: 0; padding: 0; border: 1px solid var(--linea); border-radius: var(--r-md); }
  .ticket { display: flex; align-items: center; gap: var(--s1); min-width: 0; padding: 0 var(--s2); }
  .ticket + .ticket { border-top: 1px solid var(--linea); }
  .ticket:has(.fila.sel) { background: var(--sel); }
  .ticket:first-child { border-start-start-radius: inherit; border-start-end-radius: inherit; }
  .ticket:last-child { border-end-start-radius: inherit; border-end-end-radius: inherit; }
  .fila { display: grid; grid-template-columns: 16px minmax(0, 1fr) auto; align-items: center; flex: 1; min-width: 0; min-height: 52px; gap: var(--s2); padding: var(--s2); text-align: left; border-radius: var(--r-sm); }
  .fila:hover, .ticket-menu:hover { background: var(--hover); }
  .t { display: grid; min-width: 0; gap: var(--s1); overflow-wrap: anywhere; }
  .t small, .agente { color: var(--txt2); font-size: var(--f-sec); }
  .agente { max-width: 10ch; overflow-wrap: anywhere; }
  .punto { width: 8px; height: 8px; margin: 4px; border-radius: 50%; background: var(--ok); }
  .ticket-menu { display:grid; place-items:center; min-width:var(--h-control); min-height:var(--h-control); border-radius: var(--r-sm); }
  .ticket-menu :global(.ic) { width: 16px; }
  @media (max-width:720px) { .trabajo { margin:-14px; height:calc(100% + 28px); } }
  @container ventana (max-width:720px) { .trabajo { margin:-14px; height:calc(100% + 28px); } }
  @container pagina (max-width:420px) {
    .fila { grid-template-columns: 16px minmax(0, 1fr); }
    .agente { grid-column: 2; max-width: none; }
  }
</style>
