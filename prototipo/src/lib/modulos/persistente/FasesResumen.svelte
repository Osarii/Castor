<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { getContext, tick, untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana } = usarNavegacion();
  import { adjuntarCapturaFase, etiquetaEstadoTarea, leerFase, servicioObjetivos, type ObjetivoPersistente, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import CaptureView from '$lib/modulos/design/CaptureView.svelte';
  import { comparable } from '$lib/modulos/design/service';
  import { duracionCorrida, puedeCancelarFase, puedeIntegrarFase, puedeReejecutarFase } from './faseModelo';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import { alcanceTarea, puedeAmpliarAlcance } from './alcance';
  import { faseAbiertaInicial, resumirFases, textoProgreso } from './resumenFases';

  let { objetivo, avisos = [], ocupado = false, seguirNavegacion = false, ejecutarAccion = (fn) => void fn() }: { objetivo: ObjetivoPersistente; avisos?: string[]; ocupado?: boolean; seguirNavegacion?: boolean; ejecutarAccion?: (fn: () => Promise<unknown>, mensaje?: string) => void } = $props();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  let seccion: HTMLElement;
  let abierta = $state<string | null>(null);
  let inicializada = false;
  let vistas = $state<Record<string, VistaEvidenciaFase>>({});
  let errores = $state<Record<string, string>>({});
  let seleccion = $state<Record<string, string>>({});
  let revisionFase = $state<string | null>(null);
  let vistaVeredicto = $state<Promise<typeof import('$lib/modulos/cerebro/Veredicto.svelte')> | null>(null);
  const proyecto = $derived(nav.proyecto ?? '');
  const resumen = $derived(resumirFases(objetivo));
  const progreso = $derived(textoProgreso(resumen, objetivo.tareas.length));

  $effect(() => {
    if (!visible()) return;
    const salto = seguirNavegacion && objetivo.id === nav.tarea && nav.pestana === 'fases' ? nav.fase : null;
    if (salto && objetivo.tareas.some(t => t.id === salto)) {
      inicializada = true;
      untrack(() => {
        nav.fase = null;
        void mostrarFase(salto);
      });
    } else if (!inicializada && resumen.fases.length) {
      inicializada = true;
      const primera = faseAbiertaInicial(resumen);
      if (primera) untrack(() => void abrir(primera, true));
    }
  });

  async function mostrarFase(id: string) {
    void abrir(id, true);
    await tick();
    if (!visible()) return;
    const boton = Array.from(seccion?.querySelectorAll<HTMLButtonElement>('[data-fase-id]') ?? [])
      .find(b => b.dataset.faseId === id);
    boton?.focus({ preventScroll: true });
    boton?.scrollIntoView({ block: 'nearest' });
  }

  function integrar(tareaId: string) {
    revisionFase = tareaId;
    vistaVeredicto = import('$lib/modulos/cerebro/Veredicto.svelte');
  }

  function cerrarRevision(id: string) {
    revisionFase = null;
    Array.from(seccion?.querySelectorAll<HTMLButtonElement>('[data-fase-id]') ?? [])
      .find(b => b.dataset.faseId === id)?.focus({ preventScroll: true });
  }

  function reejecutar(tareaId: string) {
    if (!window.confirm(`¿Reejecutar la fase «${tareaId}»? Se descarta el trabajo de su rama, se ejecuta de nuevo sobre la base actual y consume cuota.`)) return;
    ejecutarAccion(() => servicioObjetivos.reejecutarFase(objetivo.id, tareaId), `Fase «${tareaId}» enviada a reejecutar.`);
  }

  function ampliar(tareaId: string) {
    if (!window.confirm('¿Permitir crear y modificar archivos en todo el proyecto? Git, secretos, enlaces y rutas externas siguen protegidos. La tarea seguirá en pausa y requerirá aprobación para ejecutar.')) return;
    ejecutarAccion(() => servicioObjetivos.ampliarAlcance(objetivo.id, tareaId), 'Alcance ampliado a todo el proyecto.');
  }

  function cancelar(tareaId: string) {
    if (!window.confirm(`¿Cancelar la fase en curso «${tareaId}»?`)) return;
    ejecutarAccion(() => servicioObjetivos.cancelarFase(objetivo.id, tareaId), `Fase «${tareaId}» cancelada.`);
  }

  async function cargar(id: string) {
    try { vistas[id] = await leerFase(id, proyecto, true); delete errores[id]; }
    catch (e) { errores[id] = String(e).includes('os error 2') ? 'No hay evidencia disponible para esta corrida.' : String(e); }
  }
  async function abrir(id: string, forzar = false) {
    abierta = !forzar && abierta === id ? null : id;
    if (!abierta) return;
    const tarea = objetivo.tareas.find((t) => t.id === id);
    const pendientes = new Set<string>();
    for (const run of tarea?.historial_misiones ?? []) {
      if (!vistas[run]) pendientes.add(run);
    }
    if (tarea?.mision && !vistas[tarea.mision]) pendientes.add(tarea.mision);
    if (pendientes.size) await Promise.all([...pendientes].map((run) => cargar(run)));
  }
  async function adjuntar(run: string, momento: 'antes' | 'despues') {
    try { vistas[run] = await adjuntarCapturaFase(run, proyecto, seleccion[run], momento); delete errores[run]; }
    catch (e) { errores[run] = String(e); }
  }
</script>

<section bind:this={seccion} class="fases tarjeta" aria-label="Plan de fases">
  <header class="resumen-fases">
    <h2>{progreso[0]}</h2>
    {#each progreso.slice(1) as texto}<span class="pil">{texto}</span>{/each}
  </header>
  {#each avisos as aviso (aviso)}<p class="aviso-captura" role="status">{aviso}</p>{/each}
  <ol>
    {#each objetivo.tareas as tarea, i (tarea.id)}
      {@const fase = resumen.fases[i]}
      {@const ids = [...new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter((id): id is string => !!id))]}
      <li>
        <button type="button" class="fase" data-fase-id={tarea.id} aria-expanded={abierta === tarea.id} onclick={() => void abrir(tarea.id)}>
          <span class="consigna-fase">
            <strong>Fase {i + 1}</strong>
            <span class="extracto">{tarea.criterio?.trim() || 'Sin consigna registrada'}</span>
          </span>
          <span class="pil estado-fase {tarea.estado}">{etiquetaEstadoTarea(tarea.estado)}</span>
          <span class="indicador"><Icono nombre={abierta === tarea.id ? 'menos' : 'mas'} /></span>
        </button>
        {#if abierta === tarea.id}
          <div class="detalle" in:suave>
            <p class="consigna-completa"><strong>Se pidió:</strong> {tarea.criterio}</p>
            <p class="datos-fase">Proveedores registrados: {fase.proveedores} · {fase.cuenta}</p>
            <p>Escritura: {alcanceTarea(tarea)}</p>
            {#if objetivo.politica.permisos == null && objetivo.pausado && !objetivo.cancelado && !objetivo.tareas.some(t => t.estado === 'en_curso') && puedeAmpliarAlcance(tarea)}
              <button type="button" class="b accion-fase" disabled={ocupado} onclick={() => ampliar(tarea.id)}>Permitir todo el proyecto</button>
            {/if}
            {#if puedeIntegrarFase(tarea)}
              <button type="button" class="b accion-fase" disabled={ocupado} aria-label={`Integrar fase ${tarea.criterio || tarea.id}`} onclick={() => integrar(tarea.id)}>Integrar fase</button>
              {#if revisionFase === tarea.id && vistaVeredicto}
                {#await vistaVeredicto}<p role="status">Abriendo revisión…</p>
                {:then vista}
                  {#key `${objetivo.id}:${tarea.id}`}
                    <vista.default objetivo={objetivo.id} tarea={tarea.id} {ocupado} {ejecutarAccion} cerrar={() => cerrarRevision(tarea.id)} />
                  {/key}
                {:catch}<p role="alert">No se pudo abrir la revisión. Pulsa Integrar fase para reintentar.</p>{/await}
              {/if}
              {#if puedeReejecutarFase(tarea)}
                <button type="button" class="b accion-fase" disabled={ocupado} aria-label={`Reejecutar fase ${tarea.criterio || tarea.id}`} onclick={() => reejecutar(tarea.id)}>Reejecutar fase</button>
              {/if}
            {:else if puedeCancelarFase(tarea)}
              <button type="button" class="b accion-fase cancelar-fase" disabled={ocupado} aria-label={`Cancelar fase ${tarea.criterio || tarea.id}`} onclick={() => cancelar(tarea.id)}>Cancelar fase</button>
            {/if}
            {#each ids as id (id)}
              {@const vista = vistas[id]}
              <article class="corrida">
                <h3>Corrida <code>{id}</code></h3>
                {#if errores[id]}
                  {#if errores[id] === 'No hay evidencia disponible para esta corrida.'}
                    <p role="status">No hay evidencia disponible para esta corrida.</p>
                    <ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso'} criterio={tarea.criterio} promptBase={objetivo.titulo} />
                  {:else}
                    <p transition:suave|global role="alert">No se pudo leer la evidencia: {errores[id]}</p>
                  {/if}
                {:else if tarea.estado === 'en_curso' && !vista}
                  <ActividadEnVivo mision={id} activa={true} criterio={tarea.criterio} promptBase={objetivo.titulo} />
                {/if}
                {#if vista}
                  <p><strong>Auditoría:</strong> {vista.evidence.audit_verdict ?? 'Sin veredicto'} · <strong>Duración:</strong> {duracionCorrida(vista.evidence) === null ? 'No disponible' : `${(duracionCorrida(vista.evidence)! / 1000).toFixed(1)} s`}</p>
                  <h4>Antes / Después</h4>
                  {#if vista.before || vista.after}
                    <div class="comparacion">
                      <figure>{#if vista.before}<CaptureView capture={vista.before} />{:else}<p>Sin captura anterior</p>{/if}<figcaption>Antes{vista.before ? ` · ${vista.before.comment.startsWith('Fase ') ? 'automática' : 'manual'}` : ''}</figcaption></figure>
                      <figure>{#if vista.after}<CaptureView capture={vista.after} />{:else}<p>Sin captura posterior</p>{/if}<figcaption>Después{vista.after ? ` · ${vista.after.comment.startsWith('Fase ') ? 'automática' : 'manual'}` : ''}</figcaption></figure>
                    </div>
                    {#if vista.before && vista.after && !comparable(vista.before.original, vista.after.original)}<p>Las capturas tienen distintas dimensiones o URL; se muestran por separado.</p>{/if}
                  {:else}<p>Esta fase no tiene capturas de una interfaz visible vinculadas.</p>{/if}
                  {#if vista.captures.length}
                    <div class="capturar"><label>Captura de Diseño <select aria-label={`Captura para ${tarea.id}`} bind:value={seleccion[id]}><option value="">Elegir captura</option>{#each vista.captures as c}<option value={c.id}>{c.comment || c.original.title}</option>{/each}</select></label>
                      <button disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'antes')}>Adjuntar como antes</button>
                      <button disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'despues')}>Adjuntar como después</button>
                    </div>
                  {:else}<button type="button" onclick={() => irPestana('diseno')}>Tomar captura en Diseño</button>{/if}
                  <h4>Cambios por archivo</h4>
                  {#each vista.evidence.file_diffs ?? [] as diff (diff.path)}
                    <details use:plegable><summary><code>{diff.path}</code> <span class="sumas">+{diff.added_lines} / −{diff.removed_lines}</span></summary><pre>{diff.patch}</pre>{#if diff.truncated}<p>Parche truncado a 32 KiB.</p>{/if}</details>
                  {:else}<p>Esta corrida no registró cambios de líneas.</p>{/each}
                {/if}
              </article>
            {:else}<p>Esta fase todavía no tiene una corrida Fiber vinculada.</p>{/each}
          </div>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .fases { min-width:0; padding:16px; overflow-wrap:anywhere; }
  .resumen-fases { display:flex; flex-wrap:wrap; align-items:center; gap:8px; margin-bottom:12px; color:var(--txt2); }
  .resumen-fases h2 { margin:0 4px 0 0; font-size:1rem; color:var(--txt); }
  .aviso-captura { margin:4px 0; padding:7px 9px; border-radius:var(--r-control); background:var(--atnf); color:var(--atn); font-size:var(--f-sec); }
  ol { display:grid; gap:6px; list-style:none; margin:0; padding:0; }
  li { min-width:0; }
  .fase {
    display:grid; grid-template-columns:minmax(0,1fr) auto auto; align-items:center; gap:8px 12px;
    width:100%; min-height:44px; padding:10px 12px; text-align:left;
    color:var(--txt); border:1px solid var(--linea); border-radius:var(--r-control);
  }
  .fase:hover { background:var(--hover); }
  .fase[aria-expanded=true] { background:var(--campo); }
  .consigna-fase { display:grid; gap:2px; min-width:0; font-size:var(--f-base); }
  .extracto {
    display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; line-clamp:2;
    overflow:hidden; color:var(--txt2);
  }
  .indicador { color:var(--txt2); display:grid; place-items:center; }
  .estado-fase { justify-self:start; white-space:normal; }
  .estado-fase.verificada { background:var(--okf); color:var(--ok); }
  .estado-fase.esperando_aprobacion, .estado-fase.bloqueada, .estado-fase.parcial { background:var(--atnf); color:var(--atn); }
  .estado-fase.en_curso { background:var(--prif); color:var(--pri-t); }
  .estado-fase.fallida { background:var(--rojof); color:var(--rojo); }
  .detalle { min-width:0; padding:4px 12px 12px; font-size:var(--f-sec); user-select:text; }
  .consigna-completa { max-width:75ch; white-space:pre-wrap; }
  .datos-fase { color:var(--txt2); }
  .accion-fase { margin:0 0 8px; }
  .accion-fase.cancelar-fase { color:var(--rojo); }
  .corrida { border-top:1px solid var(--linea); padding-top:12px; margin-top:12px; }
  .corrida h3 { font-size:0.9375rem; }
  .corrida h4 { margin:20px 0 8px; }
  .comparacion { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .comparacion figure { margin:0; min-width:0; border:1px solid var(--linea); border-radius:8px; overflow:hidden; background:var(--campo); }
  figcaption { padding:8px; font-weight:700; }
  .capturar { display:flex; flex-wrap:wrap; gap:8px; align-items:end; margin:12px 0; }
  .capturar label { display:grid; gap:4px; min-width:0; max-width:100%; }
  .capturar select, .capturar button { padding:8px; border:1px solid var(--linea2); border-radius:7px; color:var(--txt); background:var(--campo); }
  .capturar select { min-width:0; }
  button:disabled { opacity:.5; }
  details { border-top:1px solid var(--linea); padding:10px 0; }
  summary { cursor:pointer; }
  .sumas { color:var(--pri-t); margin-left:8px; }
  pre { overflow-x:auto; padding:12px; background:var(--campo); font-size:0.75rem; line-height:1.5; }
  .fase:focus-visible, summary:focus-visible, select:focus-visible, .capturar button:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  @container ventana (max-width:720px) {
    .fases { padding:12px; }
    .fase { grid-template-columns:minmax(0,1fr) auto; }
    .indicador { grid-column:2; grid-row:1; }
    .comparacion { grid-template-columns:minmax(0,1fr); }
  }
</style>
