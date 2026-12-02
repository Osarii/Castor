<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  const formularioId = $props.id();
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea } = usarNavegacion();

  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { tareasVisibles, cargarTareas, chats, tareasUI, abrirPestanaTarea } from '$lib/estado';
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { LIMITACION_MOTOR, nombreGuardado } from '$lib/modulos/permisos/modelo';
  import type { Proyecto } from '$lib/tipos';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';

  let { proyecto }: { proyecto: Proyecto } = $props();
  type Nota = { id: string; texto: string };
  type Paso = { id: string; texto: string; hecho: boolean };
  // Se conservan las tarjetas de kanban guardadas antes para no perder datos, aunque ya no se muestran.
  let notas = $state<Nota[]>([]), pasos = $state<Paso[]>([]), kanban = $state<unknown[]>([]);
  let nuevoPaso = $state(''), error = $state(''), continuando = $state(''), modalTarea = $state(false);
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
    if (repo && '__TAURI_INTERNALS__' in window) void invoke<typeof git>('estado_git', { repo }).then((res) => { git = res; gitProyecto[proyecto.id] = res; }).catch(() => { git = null; gitProyecto[proyecto.id] = null; });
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
    try { localStorage.setItem(clave, JSON.stringify({ notas: $state.snapshot(notas), pasos: $state.snapshot(pasos), kanban: $state.snapshot(kanban) })); }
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

<section transition:suave|global={{ soloOpacidad:true }} class="tablero" aria-label={`Proyecto ${proyecto.nombre}`}>
  <div class="principal">
    <div class="cab">
      <span class="lbl">Tareas</span><span class="cnt">{tareas.length}</span>
      {#if git}<span class="git" title={`${git.cambios} cambios sin guardar · ${git.adelante} por subir · ${git.atras} por bajar`}><Icono nombre="nodo" />{git.rama}{#if git.cambios}<b>· {git.cambios} cambios</b>{/if}{#if git.adelante}<b>↑{git.adelante}</b>{/if}{#if git.atras}<b>↓{git.atras}</b>{/if}</span>{/if}
      <button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button>
    </div>
    {#if error}<div transition:suave|global class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudo completar la acción</strong><details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details></div></div>{/if}
    {#if !tareas.length}
      <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Este proyecto todavía no tiene tareas</strong><p>Crea una: Quimera propone las fases. Al continuar se aplica el modo de permisos elegido.</p><button class="b primario" onclick={() => (modalTarea = true)}><Icono nombre="mas" />Nueva tarea</button></div>
    {:else}
      <div class="filas filas-registros">
        {#each tareas as t (t.id)}
          {@const puedeSeguir = t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}
          {@const recuperables = t.objetivo.tareas.filter((fase) => (fase.estado === 'parcial' || fase.estado === 'fallida') && fase.checkpoint)}
          <div class="fila-lista">
            <IconoEstado estado={t.estado} />
            <button class="t" onclick={() => abrir(t.id)}><strong title={t.titulo}>{t.titulo}</strong><small>{resumenTarea(t.objetivo, t.estado)}</small></button>
            <span class="acc">
              <span class="dato" title={LIMITACION_MOTOR}>Permisos: {nombreGuardado(t.objetivo.politica.permisos)}</span>
              {#if t.agente}<span class="dato">{t.agente}</span>{/if}
              {#if puedeSeguir}<button class="b" disabled={!!continuando} title="Inicia agentes y gasta cuota" onclick={() => void continuar(t.id)}><Icono nombre="play" />{continuando === t.id ? 'Continuando…' : 'Continuar'}</button>{/if}
              {#each recuperables as fase (fase.id)}
                <button class="b" aria-label={`${fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'} ${fase.criterio || fase.id}`} disabled={!!recuperando} onclick={() => void recuperar(t.id, fase.id)}>
                  <Icono nombre="play" />{recuperando === `${t.id}:${fase.id}` ? 'Recuperando…' : fase.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'}
                </button>
              {/each}
              <button class="b fantasma" onclick={() => abrir(t.id)}>Abrir</button>
            </span>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <aside class="lateral" aria-label="Notas del proyecto">
    <div class="bloque">
      <label class="lbl" for={`${formularioId}-nota-proyecto`}>Notas</label>
      <textarea id={`${formularioId}-nota-proyecto`} value={nota} oninput={(e) => escribirNota(e.currentTarget.value)} onblur={guardarSiPendiente} placeholder="Acuerdos con el cliente, accesos, ideas…" rows="6"></textarea>
    </div>
    <div class="bloque">
      <span class="lbl">Pendientes {#if pasos.length}<span class="cnt">{pasos.filter((p) => p.hecho).length}/{pasos.length}</span>{/if}</span>
      {#each pasos as paso (paso.id)}
        <div class="paso" class:hecho={paso.hecho}><label><input type="checkbox" bind:checked={paso.hecho} onchange={guardar} /><span>{paso.texto}</span></label><button class="quitar" aria-label={`Quitar ${paso.texto}`} onclick={() => quitarPaso(paso.id)}><Icono nombre="cerrar" /></button></div>
      {/each}
      <form class="entrada" onsubmit={(e) => { e.preventDefault(); agregarPaso(); }}><Icono nombre="mas" /><input bind:value={nuevoPaso} aria-label="Nuevo pendiente" placeholder="Añadir pendiente y Enter" /></form>
    </div>
    <p class="ayuda">Se guardan solo en este equipo.</p>
  </aside>
</section>

<NuevaTarea abierto={modalTarea} proyectoInicial={proyecto.id} alCerrar={() => (modalTarea = false)} />

<style>
  .tablero { display: grid; grid-template-columns: minmax(0, 1fr) 280px; gap: 20px; align-items: start; min-width: 0; }
  .principal { min-width: 0; display: grid; gap: 16px; }
  .cab { display: flex; align-items: center; gap: 8px; flex-wrap:wrap; min-height: 2.5rem; padding: 0 2px 0 10px; }
  .cab .b { margin-left: auto; }
  .cnt { font: 500 var(--f-etiqueta) var(--mono); color: var(--txt3); }
  .git { display: inline-flex; align-items: center; gap: 5px; min-height: 1.75rem;max-width:100%;overflow-wrap:anywhere; padding: 0 8px; margin-left: 6px; border-radius: 11px; background: var(--hover); font: 500 var(--f-etiqueta) var(--mono); color: var(--txt2); }
  .git :global(.ic) { width: 12px; height: 12px; }
  .git b { font-weight: 500; color: var(--atn); }
  .fila-lista .t { text-align: left; }
  .acc { display: flex;flex-wrap:wrap;justify-content:flex-end; align-items: center; gap: 6px; }
  .lateral { padding:20px;border:1px solid var(--linea);border-radius:var(--r-panel);background:var(--panel);display: grid; gap: 16px; position: sticky; top: 0; }
  .bloque { display: grid; gap: 6px; }
  .bloque .lbl { display: flex; align-items: center; gap: 6px; }
  textarea { width: 100%; padding: 8px 10px; border: 1px solid var(--linea2); border-radius: var(--r-panel); background: var(--campo); color: var(--txt); font: var(--f-base)/1.5 var(--sans); resize: vertical; user-select: text; }
  textarea:focus { outline: none; border-color: var(--pri-t); box-shadow: 0 0 0 3px var(--prif); }
  textarea::placeholder { color: var(--txt3); }
  .paso { display: flex; align-items: center; gap: 4px; min-height: 26px; border-radius: var(--r-control); }
  .paso label { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; font-size: var(--f-base); }
  .paso label span { overflow-wrap: anywhere; }
  .paso.hecho label span { color: var(--txt3); text-decoration: line-through; }
  .paso input { accent-color: var(--pri); margin: 0; }
  .quitar { width: 22px; min-height: 1.75rem;max-width:100%;overflow-wrap:anywhere; display: grid; place-items: center; border-radius: 4px; color: var(--txt3); opacity: 0; }
  .paso:hover .quitar, .quitar:focus-visible { opacity: 1; }
  .quitar:hover { background: var(--hover); color: var(--txt); }
  .quitar :global(.ic) { width: 13px; height: 13px; }
  .entrada { height: var(--h-control); }
  .entrada :global(.ic) { width: 14px; height: 14px; }
  .ayuda { margin: 0; }
  @container ventana (max-width:1100px) { .tablero { grid-template-columns: 1fr; } .lateral { position: static; } }
</style>
