<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  const formularioId = $props.id();
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea } = usarNavegacion();

  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { enTauri } from '$lib/util/tauri';
  import { tareasVisibles, cargarTareas, chats, tareasUI, abrirPestanaTarea } from '$lib/estado';
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { LIMITACION_MOTOR, nombreGuardado } from '$lib/modulos/permisos/modelo';
  import type { Proyecto } from '$lib/tipos';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';

  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';

  let { proyecto, repo = '', inspector = true }: { proyecto: Proyecto; repo?: string; inspector?: boolean } = $props();
  type Nota = { id: string; texto: string };
  type Paso = { id: string; texto: string; hecho: boolean };
  // Se conservan las tarjetas de kanban guardadas antes para no perder datos, aunque ya no se muestran.
  let notas = $state<Nota[]>([]), pasos = $state<Paso[]>([]);
  let kanban: unknown[] = [];
  let nuevoPaso = $state(''), error = $state(''), continuando = $state('');
  let recuperando = $state('');
  let git = $state<{ rama: string; cambios: number; adelante: number; atras: number } | null>(null);
  const tareas = $derived(tareasVisibles().filter((t) => t.proyecto.id === proyecto.id));
  const clave = $derived(`castor:tablero:${proyecto.id}`);
  const nota = $derived(notas[0]?.texto ?? '');

  let temporizadorGuardado: ReturnType<typeof setTimeout> | null = null;
  let guardadoPendiente = false;
  onMount(() => {
    try { const datos = JSON.parse(localStorage.getItem(clave) ?? '{}'); notas = datos.notas ?? []; pasos = datos.pasos ?? []; kanban = datos.kanban ?? []; }
    catch { /* Sin datos guardados: notas vacías. */ }
    const repo = proyecto.repo || chats.contextos[proyecto.id]?.repo;
    if (repo && enTauri()) void invoke<typeof git>('estado_git', { repo }).then((res) => { git = res; gitProyecto[proyecto.id] = res; }).catch(() => { git = null; gitProyecto[proyecto.id] = null; });
    return () => guardarSiPendiente();
  });
  function cancelarGuardadoPendiente() {
    if (temporizadorGuardado !== null) {
      clearTimeout(temporizadorGuardado);
      temporizadorGuardado = null;
    }
    guardadoPendiente = false;
  }
  function guardar() {
    cancelarGuardadoPendiente();
    try { localStorage.setItem(clave, JSON.stringify({ notas: $state.snapshot(notas), pasos: $state.snapshot(pasos), kanban })); }
    catch { error = 'No se pudieron guardar las notas en este equipo.'; }
  }
  function guardarSiPendiente() {
    if (guardadoPendiente) guardar();
  }
  function programarGuardado() {
    if (temporizadorGuardado !== null) clearTimeout(temporizadorGuardado);
    guardadoPendiente = true;
    temporizadorGuardado = setTimeout(guardar, 300);
  }
  function escribirNota(texto: string) {
    notas = notas.length ? [{ ...notas[0], texto }, ...notas.slice(1)] : [{ id: crypto.randomUUID(), texto }];
    programarGuardado();
  }
  function agregarPaso() { if (nuevoPaso.trim()) { pasos = [...pasos, { id: crypto.randomUUID(), texto: nuevoPaso.trim(), hecho: false }]; nuevoPaso = ''; guardar(); } }
  function quitarPaso(id: string) { pasos = pasos.filter((p) => p.id !== id); guardar(); }
  function abrir(id: string) { abrirPestanaTarea(id); irTarea(proyecto.id, id, tareasUI.pestanas[id] ?? 'chat'); }
  async function continuar(id: string) {
    const objetivo = tareasUI.objetivos.find(o => o.id === id);
    if (objetivo?.politica.permisos !== 'completo' && !window.confirm('Esta fase usará cuota de los agentes. ¿Continuar?')) return;
    continuando = id; error = '';
    try { await servicioObjetivos.continuar(id, true); await cargarTareas(true); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { continuando = ''; }
  }
  async function recuperar(id: string, faseId: string) {
    if (!window.confirm('Se volverán a comprobar el checkpoint, HEAD y la auditoría de esta entrega sin iniciar agentes. ¿Recuperar última entrega?')) return;
    recuperando = `${id}:${faseId}`; error = '';
    try { await servicioObjetivos.recuperarUltima(id, faseId); await cargarTareas(true); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { recuperando = ''; }
  }
</script>

<section transition:suave|global={{ soloOpacidad:true }} class="tablero" class:con-inspector={inspector} aria-label={`Proyecto ${proyecto.nombre}`}>
  <section class="tareas" aria-label="Tareas del proyecto">
    <PreparacionProyecto {repo} />
    {#if error}<EstadoVacio tipo="error" titulo="No se pudo completar la acción"><details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details></EstadoVacio>{/if}
    {#if !tareas.length}
      <div class="vacio">
        <p>Sin tareas</p>
        <small>Quimera propone las fases y no se ejecuta nada hasta que las apruebes.</small>
        <span class="pista"><kbd>⌘N</kbd> Nueva tarea</span>
      </div>
    {:else}
      <div class="filas-proyecto">
        {#each tareas as t (t.id)}
          {@const puedeSeguir = t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}
          {@const recuperables = t.objetivo.tareas.filter((fase) => (fase.estado === 'parcial' || fase.estado === 'fallida') && fase.checkpoint)}
          <div class="fila-proyecto">
            <IconoEstado estado={t.estado} />
            <button class="t fila-vista" onclick={() => abrir(t.id)}><strong title={t.titulo}>{t.titulo}</strong><small title={resumenTarea(t.objetivo, t.estado)}>{resumenTarea(t.objetivo, t.estado)}</small></button>
            <div class="acc">
              <span class="meta" title={`Permisos: ${nombreGuardado(t.objetivo.politica.permisos)}. ${LIMITACION_MOTOR}`}><Icono nombre="escudo" />{nombreGuardado(t.objetivo.politica.permisos)}</span>
              {#if t.agente}<span class="meta agente" title={t.agente}><Icono nombre="agente" />{t.agente}</span>{/if}
            </div>
            {#if puedeSeguir || recuperables.length}
              <details class="acciones-tarea" use:plegable>
                <summary class="control-vista icono-vista" title="Acciones de la tarea" aria-label={`Acciones de ${t.titulo}`}><Icono nombre="ordenar" /></summary>
                <div class="acciones-disponibles">
              {#if puedeSeguir}<button class="b" disabled={!!continuando} title="Inicia agentes y gasta cuota" onclick={() => void continuar(t.id)}><Icono nombre="play" />{continuando === t.id ? 'Continuando…' : 'Continuar'}</button>{/if}
              {#each recuperables as fase (fase.id)}
                <button class="b" aria-label={`${fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'} ${fase.criterio || fase.id}`} disabled={!!recuperando} onclick={() => void recuperar(t.id, fase.id)}>
                  <Icono nombre="play" />{recuperando === `${t.id}:${fase.id}` ? 'Recuperando…' : fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'}
                </button>
              {/each}
                </div>
              </details>
            {/if}
          </div>
        {/each}
      </div>
      <p class="pista"><kbd>⌘N</kbd> Nueva tarea</p>
    {/if}
  </section>

  {#if inspector}
  <aside class="lateral" aria-label="Notas y pendientes">
    <div class="cuaderno">
    <div class="bloque">
      <label class="etiqueta-notas" for={`${formularioId}-nota-proyecto`}>Notas</label>
      <textarea id={`${formularioId}-nota-proyecto`} value={nota} oninput={(e) => escribirNota(e.currentTarget.value)} onblur={guardarSiPendiente} placeholder="Acuerdos con el cliente, accesos, ideas…" rows="6"></textarea>
    </div>
    <div class="bloque">
      <span class="etiqueta-notas">Pendientes {#if pasos.length}<span class="cnt">{pasos.filter((p) => p.hecho).length}/{pasos.length}</span>{/if}</span>
      {#each pasos as paso (paso.id)}
        <div class="paso" class:hecho={paso.hecho}><label><input type="checkbox" bind:checked={paso.hecho} onchange={guardar} /><span>{paso.texto}</span></label><button class="quitar" aria-label={`Quitar ${paso.texto}`} onclick={() => quitarPaso(paso.id)}><Icono nombre="cerrar" /></button></div>
      {/each}
      <form class="entrada" onsubmit={(e) => { e.preventDefault(); agregarPaso(); }}><Icono nombre="mas" /><input bind:value={nuevoPaso} aria-label="Nuevo pendiente" placeholder="Añadir pendiente y Enter" /></form>
    </div>
    <p class="ayuda">Se guardan solo en este equipo.</p>
    </div>
  </aside>
  {/if}
</section>

<style>
  .tablero { display:grid; grid-template-columns:minmax(0, 1fr); align-items:stretch; min-width:0; min-height:100%; }
  .tablero.con-inspector { grid-template-columns:minmax(0, 1fr) minmax(200px, 30%); }
  .tareas { min-width:0; padding:6px 8px; }
  pre { white-space:pre-wrap; overflow-wrap:anywhere; }
  .cnt { font:500 var(--f-etiqueta) var(--mono); color:var(--txt3); }
  .fila-proyecto { display:flex; align-items:center; flex-wrap:wrap; gap:6px; padding-inline:6px; border-radius:6px; }
  .fila-proyecto:hover { background:var(--hover-vista); }
  .fila-proyecto:has(.acciones-tarea[open]) { padding-block-end:6px; }
  .t { display:grid; flex:1; gap:1px; min-width:80px; min-height:40px; align-content:center; padding-inline:4px; border-radius:6px; text-align:left; line-height:1.25; }
  .t:hover { background:transparent!important; }
  .t :is(strong, small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .t strong { font-weight:550; }
  .t small { color:var(--txt3); font-size:var(--f-sec); }
  .acc { display:flex; align-items:center; gap:10px; min-width:0; }
  .meta { display:inline-flex; align-items:center; gap:4px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--txt3); font-size:var(--f-sec); }
  .meta :global(.ic) { flex:none; width:12px; height:12px; }
  .acc .agente { max-width:14ch; }
  .acciones-tarea:not([open]) { flex:none; }
  .acciones-tarea[open] { flex-basis:100%; }
  .acciones-tarea summary { list-style:none; cursor:pointer; }
  .acciones-tarea summary::-webkit-details-marker { display:none; }
  .acciones-disponibles { display:flex; flex-wrap:wrap; gap:4px; }
  .vacio { display:grid; justify-items:center; gap:4px; padding:18vh 16px 0; text-align:center; color:var(--txt3); }
  .vacio p { margin:0; color:var(--txt2); font-size:var(--f-vista); font-weight:600; }
  .vacio small { font-size:var(--f-sec); }
  .vacio .pista { margin-top:14px; }
  .pista { display:block; margin:24px 0 0; text-align:center; color:var(--txt3); font-size:var(--f-sec); }
  .pista kbd { margin-inline-end:4px; }
  .lateral { min-width:0; padding:10px 12px; border-inline-start:1px solid var(--borde-vista); background:var(--lateral-vista); }
  .cuaderno { display:grid; gap:12px; }
  @container proyecto (max-width:720px) {
    .tablero.con-inspector { grid-template-columns:minmax(0, 1fr); }
    .lateral { border-inline-start:0; border-block-start:1px solid var(--borde-vista); }
  }
  @container proyecto (max-width:420px) {
    .acc { max-width:36%; }
    .acc .meta { flex:1 1 auto; }
    .acc .agente { max-width:35%; }
  }
  @media (any-pointer:coarse) { .paso label { min-height:44px; } }
  .bloque { display: grid; gap: 6px; }
  .etiqueta-notas { font-size:var(--f-etiqueta); font-weight:650; color:var(--txt3); display: flex; align-items: center; gap: 6px; }
  textarea { width: 100%; padding: 8px 10px; border: 1px solid var(--linea2); border-radius: var(--r-panel); background: var(--campo); color: var(--txt); font: var(--f-base)/1.5 var(--sans); resize: vertical; user-select: text; }
  textarea:focus-visible { outline-offset:1px; }
  textarea::placeholder { color: var(--txt3); }
  .paso { display: flex; align-items: center; gap: 4px; min-height: 26px; border-radius: var(--r-control); }
  .paso label { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; font-size: var(--f-base); }
  .paso label span { overflow-wrap: anywhere; }
  .paso.hecho label span { color: var(--txt3); text-decoration: line-through; }
  .paso input { margin: 0; }
  .quitar { width: 22px; min-height: 1.75rem;max-width:100%;overflow-wrap:anywhere; display: grid; place-items: center; border-radius: 4px; color: var(--txt3); opacity: 0; }
  .paso:hover .quitar, .quitar:focus-visible { opacity: 1; }
  .quitar:hover { background: var(--hover); color: var(--txt); }
  .quitar :global(.ic) { width: 13px; height: 13px; }
  .entrada { height: var(--h-control); }
  .entrada :global(.ic) { width: 14px; height: 14px; }
  .ayuda { margin: 0; }
  @media (hover:none) { .quitar { opacity: 1; width:44px; } }
</style>
