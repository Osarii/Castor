<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { recordarOrigen } from '$lib/ui/animar';
  import { getContext, type Snippet } from 'svelte';
  let { controlProyectos }: { controlProyectos?: Snippet } = $props();
  import { usarNavegacion, esNavegacionEnfocada } from '$lib/estado/navegacion.svelte';
  const { nav, irTarea } = usarNavegacion();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);

  import { proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, cargarProyectos } from '$lib/estado';
  // Si la carga falló (p. ej. el llavero no respondió con la Mac en reposo), se reintenta al volver a la app.
  function reintentarSiFallo() { if (proyectos.error && !proyectos.cargando && document.visibilityState === 'visible') void cargarProyectos(); }
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Cuadricula from './Cuadricula.svelte';
  import { usarMarcoVentana } from '$lib/shell/marcoVentana';
  const marco = usarMarcoVentana();
  $effect(() => marco.unificar());

  // Todo en un solo lugar, como el Launchpad: arriba lo que te necesita (o lo que coincide al buscar)
  // y debajo los proyectos como íconos. Sin pestañas que separen proyectos de tareas.
  type Tarea = ReturnType<typeof tareasVisibles>[number];
  let modalProyecto = $state(false), modalTarea = $state(false), sel = $state(0);
  let busqueda = $state('');
  const todas = $derived(tareasVisibles());
  const consulta = $derived(busqueda.trim().toLocaleLowerCase('es'));
  const filas = $derived(consulta
    ? todas.filter((t) => `${t.titulo} ${t.proyecto.nombre}`.toLocaleLowerCase('es').includes(consulta))
    : todas.filter((t) => t.estado === 'necesita' || t.estado === 'error'));
  $effect(() => { sel = Math.min(sel, Math.max(0, filas.length - 1)); });

  let lista = $state<HTMLElement>();
  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: Tarea, el = e.currentTarget as HTMLElement) {
    const r = el.getBoundingClientRect(), m = e.type === 'contextmenu';
    e.preventDefault(); e.stopPropagation(); menu = { id: t.id, proyecto: t.proyecto.id, fijada: t.fijada, titulo: t.titulo, x: m ? (e as MouseEvent).clientX : r.left + 28, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function abrir(t: Tarea, pestana: 'chat' | 'fases' | 'diff' | 'diseno' = tareasUI.pestanas[t.id] ?? 'chat', e?: Event) {
    recordarOrigen((e?.currentTarget as HTMLElement | undefined)?.closest('.aviso'));
    abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, pestana);
  }
  function teclas(e: KeyboardEvent) {
    if (!visible() || !esNavegacionEnfocada(nav) || e.defaultPrevented) return;
    if (menu || modalProyecto || modalTarea || tareasUI.buscarAbierto || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.closest('input, textarea, select, [contenteditable], button:not(.fila), a')) return;
    if (!filas.length) return;
    const botones = lista?.querySelectorAll<HTMLButtonElement>('.fila');
    if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
      const fila = botones?.[sel];
      if (fila) { fila.focus(); abrirMenu(e, filas[sel], fila); }
      return;
    }
    if (e.key === 'j' || e.key === 'ArrowDown') sel = Math.min(sel + 1, filas.length - 1);
    else if (e.key === 'k' || e.key === 'ArrowUp') sel = Math.max(sel - 1, 0);
    else if (e.key === 'Enter') { abrir(filas[sel]); e.preventDefault(); return; }
    else return;
    e.preventDefault();
    botones?.[sel]?.focus();
  }
</script>

<svelte:window onkeydown={teclas} onfocus={reintentarSiFallo} />
<svelte:document onvisibilitychange={reintentarSiFallo} />

<section class="trabajo vista-escritorio vidrio-vista" aria-label="Proyectos" transition:suave|global={{ soloOpacidad:true }}>
  <header class="barra-vista-app" use:marco.arrastrar>
    {@render controlProyectos?.()}
    <h2 class="titulo-vista-app">Proyectos</h2>
    <span class="relleno-vista"></span>
    {#if proyectos.lista.length}
      <label class="entrada buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar proyectos y tareas" placeholder="Buscar proyectos y tareas" bind:value={busqueda} /></label>
    {/if}
    {#if proyectos.lista.length}
      <button class="control-vista agregar" title="Nueva tarea (⌘N)" onclick={() => (modalTarea = true)}><Icono nombre="mas" /><span>Nueva tarea</span></button>
    {/if}
    {#if marco.activo}{@render marco.controles()?.()}{/if}
  </header>
  <div class="desplazable-vista" data-recorrido="bandeja">
    {#if tareasUI.error}<EstadoVacio tipo="error" titulo="No se pudo actualizar el estado" detalle="Se muestra lo último que se cargó." />{/if}
    {#if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
    {:else if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje}>
        <button class="b" disabled={proyectos.cargando} onclick={() => void cargarProyectos()}>{proyectos.cargando ? 'Cargando…' : 'Reintentar'}</button>
      </EstadoVacio>
    {:else if !proyectos.lista.length}
      <EstadoVacio icono="maletin" titulo="Todavía no hay proyectos" detalle="Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente.">
        <button class="b" onclick={() => (modalProyecto = true)}>Añadir proyecto</button>
      </EstadoVacio>
    {:else}
      {#if filas.length}
        <section class="avisos" aria-label={consulta ? 'Tareas que coinciden' : 'Te necesita'}>
          <h3>{consulta ? 'Tareas' : 'Te necesita'}</h3>
          <ul bind:this={lista}>
            {#each filas as t, i (t.id)}
              <li class="aviso" class:activa-vista={i === sel}>
                <button class="fila" onclick={(e) => abrir(t, undefined, e)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
                  <IconoEstado estado={t.estado} />
                  <strong title={t.titulo}>{t.titulo}</strong>
                  <small title={resumenTarea(t.objetivo, t.estado)}>{t.proyecto.nombre} · {resumenTarea(t.objetivo, t.estado)}</small>
                </button>
                {#if t.estado === 'necesita'}<button class="control-vista revisar" onclick={(e) => abrir(t, 'fases', e)}>Revisar</button>{/if}
                <button class="control-vista icono-vista mas-acciones" aria-label="Acciones de {t.titulo}" aria-haspopup="menu" aria-expanded={menu?.id === t.id} onclick={(e) => { sel = i; abrirMenu(e, t); }}><Icono nombre="ordenar" /></button>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      <Cuadricula {busqueda} alAnadir={() => (modalProyecto = true)} />
    {/if}
  </div>
</section>

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<MenuTarea {menu} alCerrar={() => (menu = null)} />
<NuevaTarea abierto={modalTarea} alCerrar={() => (modalTarea = false)} />

<style>
  .trabajo { display:flex; flex-direction:column; height:100%; container:trabajo / inline-size; }
  .buscar { flex:0 1 260px; height:28px; min-width:60px; border-radius:7px; background:var(--segmento-fondo); border-color:transparent; }
  .buscar :global(.ic) { width:14px; height:14px; flex:none; }
  .avisos { margin:14px 24px 0; }
  h3 { margin:0 0 6px; padding-inline:2px; color:var(--txt3); font-size:var(--f-etiqueta); font-weight:650; }
  ul { list-style:none; margin:0; padding:0; border:1px solid var(--linea); border-radius:12px; background:color-mix(in srgb, var(--panel) 45%, transparent); overflow:hidden; }
  .aviso { display:flex; align-items:center; gap:6px; min-width:0; padding-inline-end:6px; }
  .aviso + .aviso { border-top:1px solid var(--linea); }
  .aviso.activa-vista { background:var(--hover-vista); }
  .fila { display:grid; grid-template-columns:auto minmax(0, auto) minmax(0, 1fr); align-items:center; gap:10px; flex:1; min-width:0; min-height:40px; padding:0 12px; border:0; border-radius:0; background:transparent; color:var(--txt); text-align:left; translate:none!important; }
  .fila :global(.estado) { width:14px; height:14px; }
  .fila strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:var(--f-base); font-weight:600; }
  .fila small { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--txt3); font-size:var(--f-sec); }
  .fila:focus-visible { outline:2px solid var(--focus-line); outline-offset:-2px; }
  .revisar { flex:none; min-height:26px; padding:0 12px; }
  .mas-acciones { flex:none; min-height:26px!important; width:26px!important; opacity:0; transition:opacity .15s var(--e-out); }
  .aviso:hover .mas-acciones, .aviso:focus-within .mas-acciones, .mas-acciones[aria-expanded='true'] { opacity:1; }
  @media (hover:none) { .mas-acciones { opacity:1; } }
  @container trabajo (max-width:560px) {
    .fila { grid-template-columns:auto minmax(0, 1fr); }
    .fila small { display:none; }
    .agregar span { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
  }
  @media (any-pointer:coarse) { .buscar { height:44px; } .fila { min-height:44px; } }
</style>
