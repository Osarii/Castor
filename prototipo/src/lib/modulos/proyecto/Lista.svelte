<script lang="ts">
  import { proyectos, tareasUI, tareasVisibles, irTarea, abrirPestanaTarea } from '$lib/estado';
  import { resumenTarea, siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';

  type Tarea = ReturnType<typeof tareasVisibles>[number];
  let modalProyecto = $state(false), modalTarea = $state(false), sel = $state(0);
  const tareas = $derived(tareasVisibles());
  const sinVer = (t: Tarea) => t.estado === 'hecha' && tareasUI.vistas[t.id] !== t.firma;
  const grupos = $derived([
    { id: 'necesita', titulo: 'Te necesita', color: 'var(--atn)', tareas: tareas.filter((t) => t.estado === 'necesita' || t.estado === 'error') },
    { id: 'trabajando', titulo: 'Trabajando', color: 'var(--pri-t)', tareas: tareas.filter((t) => t.estado === 'trabajando') },
    { id: 'sin-ver', titulo: 'Terminada sin ver', color: 'var(--ok)', tareas: tareas.filter(sinVer) },
    { id: 'reposo', titulo: 'En reposo', color: 'var(--txt3)', tareas: tareas.filter((t) => t.estado === 'dormida' || (t.estado === 'hecha' && !sinVer(t))) },
  ].filter((g) => g.tareas.length));
  const plana = $derived(grupos.flatMap((g) => g.tareas));
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);

  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: Tarea, el = e.currentTarget as HTMLElement) {
    const r = el.getBoundingClientRect(), m = e.type === 'contextmenu';
    e.preventDefault(); e.stopPropagation(); menu = { id: t.id, proyecto: t.proyecto.id, fijada: t.fijada, x: m ? (e as MouseEvent).clientX : r.left + 28, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function abrir(t: Tarea) { abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, tareasUI.pestanas[t.id] ?? 'chat'); }
  function siguiente() { const t = siguienteQueNecesita(tareas); if (t) abrir(t); }
  function teclas(e: KeyboardEvent) {
    if (menu || modalProyecto || modalTarea || tareasUI.buscarAbierto || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.closest('input, textarea, [contenteditable]')) return;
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

  <div class="lista" data-recorrido="bandeja" role="listbox" aria-label="Tareas por estado" tabindex="-1">
    {#if (proyectos.cargando || tareasUI.cargando) && !tareas.length && !proyectos.lista.length}
      <div class="esqueleto" role="status" aria-label="Cargando tareas"><i></i><i></i><i></i></div>
    {:else if proyectos.error}
      <div class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudieron cargar los proyectos</strong><span>Revisa la conexión con el servidor local.</span></div></div>
    {:else if !proyectos.lista.length}
      <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Todavía no hay proyectos</strong><p>Un proyecto agrupa las tareas de un mismo repositorio. Después creas una tarea y revisas sus fases antes de iniciar un agente.</p><button class="b primario" onclick={() => (modalProyecto = true)}><Icono nombre="mas" />Añadir proyecto</button></div>
    {:else if !tareas.length}
      <div class="vacio"><span class="circ"><Icono nombre="check" /></span><strong>No hay tareas</strong><p>Crea una tarea: Castor propone las fases y nada se ejecuta hasta que apruebes la primera.</p><button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button></div>
    {:else}
      {#if tareasUI.error}<div class="banda aviso" role="status"><Icono nombre="alerta" /><div class="tx"><strong>No se pudo actualizar el estado</strong><span>Se muestra lo último que se cargó.</span></div></div>{/if}
      {#each grupos as g (g.id)}
        <div class="grupo" role="group" aria-label={g.titulo}>
          <div class="grupo-cab"><span class="lbl" style:color={g.color}>{g.titulo}</span><span class="cnt">{g.tareas.length}</span></div>
          {#each g.tareas as t (t.id)}
            {@const i = plana.indexOf(t)}
            <button class="fila" class:sel={i === sel} role="option" aria-selected={i === sel} onclick={() => abrir(t)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
              {#if g.id === 'sin-ver'}<span class="punto" aria-hidden="true"></span>{:else}<IconoEstado estado={t.estado} />{/if}
              <span class="t"><strong title={t.titulo}>{t.titulo}</strong><small>{t.proyecto.nombre} · {resumenTarea(t.objetivo, t.estado)}</small></span>
              {#if t.agente}<span class="agente">{t.agente}</span>{/if}
            </button>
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
  .fila { transition: background-color .15s, box-shadow .15s; animation: entrar .35s var(--e-out) both; }
  .fila:hover { background: var(--hover); }
  .fila.sel { background: var(--hover); box-shadow: 0 0 0 1px var(--linea2) inset; }
  .grupo { animation: entrar .3s var(--e-out) both; }
  .grupo:nth-child(2) { animation-delay: 40ms; } .grupo:nth-child(3) { animation-delay: 80ms; } .grupo:nth-child(4) { animation-delay: 120ms; }
  .t { min-width: 0; display: grid; gap: 1px; }
  .t strong, .t small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .t strong { font-weight: 600; }
  .t small { font-size: var(--f-sec); color: var(--txt3); }
  .agente { font: 500 var(--f-etiqueta) var(--mono); color: var(--txt3); }
  .punto { width: 8px; height: 8px; margin: 0 4px; border-radius: 50%; background: var(--ok); }
  @media (max-width: 720px) { .trabajo { margin: -14px; height: calc(100% + 28px); } .barra-vista .acciones .fantasma { display: none; } }
</style>
