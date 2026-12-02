<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { getContext, tick, untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana } = usarNavegacion();
  import { adjuntarCapturaFase, etiquetaEstadoTarea, leerFase, type ObjetivoPersistente, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import CaptureView from '$lib/modulos/design/CaptureView.svelte';
  import { comparable } from '$lib/modulos/design/service';
  import { duracionCorrida, puedeCancelarFase, puedeIntegrarFase, puedeReejecutarFase } from './faseModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import { alcanceTarea, puedeAmpliarAlcance } from './alcance';
  import { resumirFases } from './resumenFases';
  import PermisosTarea from '$lib/modulos/permisos/PermisosTarea.svelte';

  let { objetivo, avisos = [], ocupado = false, seguirNavegacion = false, ejecutarAccion = (fn) => void fn() }: { objetivo: ObjetivoPersistente; avisos?: string[]; ocupado?: boolean; seguirNavegacion?: boolean; ejecutarAccion?: (fn: () => Promise<unknown>, mensaje?: string) => void } = $props();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  let seccion: HTMLElement;
  let abierta = $state<string | null>(null);
  let vistas = $state<Record<string, VistaEvidenciaFase>>({});
  let errores = $state<Record<string, string>>({});
  let seleccion = $state<Record<string, string>>({});
  let revisionFase = $state<string | null>(null);
  let vistaVeredicto = $state<Promise<typeof import('$lib/modulos/cerebro/Veredicto.svelte')> | null>(null);
  const proyecto = $derived(nav.proyecto ?? '');
  const resumen = $derived(resumirFases(objetivo));

  $effect(() => {
    if (!seguirNavegacion || !visible() || objetivo.id !== nav.tarea || nav.pestana !== 'fases' || !nav.fase) return;
    const id = nav.fase;
    if (!objetivo.tareas.some(t => t.id === id)) return;
    untrack(() => {
      nav.fase = null;
      void mostrarFase(id);
    });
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

<section bind:this={seccion} class="fases" aria-label="Línea de tiempo de fases">
  <PermisosTarea {objetivo} {ocupado} {ejecutarAccion} />
  <h2 class="lbl">Fases · {resumen.verificadas}/{objetivo.tareas.length} verificadas</h2>
  <div class="resumen-fases">
    <p>{resumen.enCurso} fases en curso · {resumen.revision} para revisar · {resumen.bloqueadas} bloqueadas</p>
    {#if resumen.accesos.length}
      <div class="accesos-fases" role="group" aria-label="Ir a fases en curso o que necesitan atención">
        {#each resumen.accesos as fase (fase.id)}
          <button type="button" onclick={() => void mostrarFase(fase.id)} aria-label={`Ver fase ${fase.nombre}: ${etiquetaEstadoTarea(fase.estado)}`}>
            {fase.nombre} · {etiquetaEstadoTarea(fase.estado)}
          </button>
        {/each}
      </div>
    {/if}
    <p class="nota-proveedores">Los proveedores son datos registrados; no indican procesos activos.</p>
  </div>
  {#each avisos as aviso (aviso)}<p class="aviso-captura" role="status">{aviso}</p>{/each}
  <ol>
    {#each objetivo.tareas as tarea, i (tarea.id)}
      {@const fase = resumen.fases[i]}
      {@const ids = [...new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter((id): id is string => !!id))]}
      <li>
        <button type="button" class="fase" data-fase-id={tarea.id} aria-expanded={abierta === tarea.id} onclick={() => void abrir(tarea.id)}>
          <span class="numero {tarea.estado}">{tarea.estado === 'verificada' ? '✓' : i + 1}</span><span><strong title={tarea.criterio}>{fase.nombre}</strong><small>{etiquetaEstadoTarea(tarea.estado)}</small><small>Proveedores registrados: {fase.proveedores} · {fase.cuenta}</small></span><span aria-hidden="true">{abierta === tarea.id ? '−' : '+'}</span>
        </button>
        <p>Escritura: {alcanceTarea(tarea)}</p>
        {#if objetivo.politica.permisos == null && objetivo.pausado && !objetivo.cancelado && !objetivo.tareas.some(t => t.estado === 'en_curso') && puedeAmpliarAlcance(tarea)}
          <button type="button" class="accion-fase" disabled={ocupado} onclick={() => ampliar(tarea.id)}>Permitir todo el proyecto</button>
        {/if}
        {#if abierta === tarea.id}
          <div class="detalle" transition:suave>
            <p><strong>Se pidió:</strong> {tarea.criterio}</p>
            <p><strong>Agentes registrados:</strong> {tarea.agentes?.length ? tarea.agentes.join(', ') : 'Sin agente informado'}</p>
            {#if tarea.cuenta}<p role="status"><strong>Cuenta de esta fase:</strong> {tarea.cuenta}</p>{/if}
            {#if puedeIntegrarFase(tarea)}
              <button type="button" class="accion-fase" disabled={ocupado} aria-label={`Integrar fase ${tarea.criterio || tarea.id}`} onclick={() => integrar(tarea.id)}>Integrar fase</button>
              {#if revisionFase === tarea.id && vistaVeredicto}
                {#await vistaVeredicto}<p role="status">Abriendo revisión…</p>
                {:then vista}
                  {#key `${objetivo.id}:${tarea.id}`}
                    <vista.default objetivo={objetivo.id} tarea={tarea.id} {ocupado} {ejecutarAccion} cerrar={() => cerrarRevision(tarea.id)} />
                  {/key}
                {:catch}<p role="alert">No se pudo abrir la revisión. Pulsa Integrar fase para reintentar.</p>{/await}
              {/if}
              {#if puedeReejecutarFase(tarea)}
                <button type="button" class="accion-fase" disabled={ocupado} aria-label={`Reejecutar fase ${tarea.criterio || tarea.id}`} onclick={() => reejecutar(tarea.id)}>Reejecutar fase</button>
              {/if}
            {:else if puedeCancelarFase(tarea)}
              <button type="button" class="accion-fase cancelar-fase" disabled={ocupado} aria-label={`Cancelar fase ${tarea.criterio || tarea.id}`} onclick={() => cancelar(tarea.id)}>Cancelar fase</button>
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
  .resumen-fases { margin-bottom:12px; font-size:var(--f-sec); overflow-wrap:anywhere; }
  .resumen-fases p { margin:4px 0; }
  .nota-proveedores { color:var(--txt3); }
  .accesos-fases { display:flex; flex-wrap:wrap; gap:6px; margin:8px 0; }
  .accesos-fases button { max-width:100%; padding:7px 8px; text-align:left; overflow-wrap:anywhere; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font-size:var(--f-sec); cursor:pointer; }
  .accesos-fases button:hover { background:var(--hover); }
  .accesos-fases button:focus-visible { outline:2px solid var(--focus-line); outline-offset:3px; }
  .fase > span > strong { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:3; line-clamp:3; overflow:hidden; }
  .fases{margin:18px 0;padding:18px;background:var(--panel);border:1px solid var(--linea);border-radius:12px}h2{margin:0 0 10px}.aviso-captura{margin:4px 0;padding:7px 9px;border-radius:7px;background:var(--atnf);color:var(--atn);font-size: var(--f-sec)}ol{list-style:none;margin:0;padding:0;border-left:2px solid var(--linea2)}ol>li{margin-left:10px;padding:0 0 6px}.fase{width:100%;display:flex;align-items:center;gap:10px;text-align:left;padding:7px 8px;border:1px solid transparent;border-radius:var(--r-panel);color:var(--txt)}.fase:hover{background:var(--hover)}.fase[aria-expanded=true]{background:var(--campo);border-color:var(--linea)}.fase span:nth-child(2){flex:1;min-width:0}.fase strong,.fase small{display:block;overflow-wrap:anywhere}.fase strong{font-weight:600;font-size: var(--f-base)}.fase small{color:var(--txt3);margin-top:1px;font-size: var(--f-sec)}.numero{width:22px;height:22px;display:grid;place-items:center;background:var(--hover);color:var(--txt2);border-radius:50%;font: 600 0.6875rem var(--mono);flex:none}.numero.verificada{background:var(--okf);color:var(--ok)}.numero.esperando_aprobacion,.numero.bloqueada{background:var(--atnf);color:var(--atn)}.numero.en_curso{background:var(--prif);color:var(--pri-t)}.numero.fallida{background:var(--rojof);color:var(--rojo)}.numero.parcial{background:var(--atnf);color:var(--atn)}.detalle{padding:8px 10px 12px;overflow-wrap:anywhere;font-size: var(--f-sec);user-select:text}.accion-fase{margin:0 0 8px;padding:8px 12px;border:1px solid var(--linea2);border-radius:7px;color:var(--txt);background:var(--campo);cursor:pointer}.accion-fase.cancelar-fase{color:var(--rojo)}.accion-fase:focus-visible{outline:2px solid var(--focus-line);outline-offset:3px}.corrida{border-top:1px solid var(--linea);padding-top:12px;margin-top:12px}.corrida h3{font-size: 0.9375rem}.corrida h4{margin:20px 0 8px}.comparacion{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.comparacion figure{margin:0;min-width:0;border:1px solid var(--linea);border-radius:8px;overflow:hidden;background:var(--campo)}figcaption{padding:8px;font-weight:700}.capturar{display:flex;flex-wrap:wrap;gap:8px;align-items:end;margin:12px 0}.capturar label{display:grid;gap:4px}.capturar select,.capturar button{padding:8px;border:1px solid var(--linea2);border-radius:7px;color:var(--txt);background:var(--campo)}button:disabled{opacity:.5}details{border-top:1px solid var(--linea);padding:10px 0}summary{cursor:pointer;overflow-wrap:anywhere}.sumas{color: var(--pri-t);margin-left:8px}pre{overflow:auto;max-height:360px;padding:12px;background:var(--campo);font-size: 0.75rem;line-height:1.5}.fase:focus-visible,summary:focus-visible,select:focus-visible,.capturar button:focus-visible{outline:2px solid var(--focus-line);outline-offset:3px}@container ventana (max-width:720px){.fases{padding:12px}.detalle{padding:10px}.comparacion{grid-template-columns:1fr}}@media(prefers-reduced-motion:reduce){.fase{scroll-behavior:auto}}
</style>
