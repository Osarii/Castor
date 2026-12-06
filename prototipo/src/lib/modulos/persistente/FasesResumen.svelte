<script lang="ts">
  import ReauditarFase from './ReauditarFase.svelte';
  import { progreso } from '$lib/ui/movimiento';
  import { esBinario } from '../proyecto/diffModelo';
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { getContext, tick, untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana } = usarNavegacion();
  import { adjuntarCapturaFase, etiquetaEstadoTarea, leerFase, servicioObjetivos, type ObjetivoPersistente, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import CaptureView from '$lib/modulos/design/CaptureView.svelte';
  import { comparable } from '$lib/modulos/design/service';
  import { duracionCorrida, duracionLegible, esConflictoIntegracion, puedeIntegrarFase } from './faseModelo';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import AccionesFase, { confirmarCancelacionFase } from './AccionesFase.svelte';
  import { extractoConsigna, type EjecutarAccionFase, type GestionFase, type ResultadoAccion } from './accionesFaseModelo';
  import { alcanceTarea } from './alcance';
  import { faseAbiertaInicial, resumirFases } from './resumenFases';
  import { cargarTareas } from '$lib/estado/tareas.svelte';

  let { objetivo, avisos = [], ocupado = false, seguirNavegacion = false, gestion, ejecutarAccion, resultado, decisionCompartida, avances = new Map<string, number>() }: {
    objetivo: ObjetivoPersistente;
    avisos?: string[];
    ocupado?: boolean;
    seguirNavegacion?: boolean;
    gestion?: GestionFase;
    ejecutarAccion?: EjecutarAccionFase;
    decisionCompartida?: string;
    resultado?: ResultadoAccion & { fase: string };
    avances?: Map<string, number>;
  } = $props();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let seccion: HTMLElement;
  let abierta = $state<string | null>(null);
  let inicializada = false;
  let vistas = $state<Record<string, VistaEvidenciaFase>>({});
  let errores = $state<Record<string, string>>({});
  let seleccion = $state<Record<string, string>>({});
  const paneles = ['Actividad', 'Cambios', 'Consigna', 'Uso', 'Evidencia'] as const;
  let panel = $state<(typeof paneles)[number]>('Actividad');
  let corridaSolicitada = $state<string | null>(null);
  let actividad: HTMLElement | undefined = $state();
  let ejecutando = $state(false);
  let resultadoLocal = $state<typeof resultado>();
  const proyecto = $derived(nav.proyecto ?? '');
  const resumen = $derived(resumirFases(objetivo));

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
      const primera = decisionCompartida ?? resumen.fases.find(fase => fase.categoria === 'enCurso')?.id ?? faseAbiertaInicial(resumen);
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

  async function verActividad(id: string) {
    panel = 'Actividad';
    corridaSolicitada = id;
    await tick();
    actividad?.focus();
  }

  function cerrarRevision(id: string) {
    Array.from(seccion?.querySelectorAll<HTMLButtonElement>('[data-fase-id]') ?? [])
      .find(b => b.dataset.faseId === id)?.focus({ preventScroll: true });
  }

  async function ejecutar(id: string, fn: () => Promise<unknown>, mensaje?: string) {
    if (ejecutarAccion) return ejecutarAccion(id, fn, mensaje);
    if (ejecutando) return;
    ejecutando = true;
    resultadoLocal = undefined;
    try {
      await fn();
      await cargarTareas(true);
      if (mensaje) resultadoLocal = { fase: id, texto: mensaje };
    } catch (e) {
      if (esConflictoIntegracion(e)) await cargarTareas(true);
      resultadoLocal = { fase: id, texto: e instanceof Error ? e.message : String(e), error: true };
    } finally { ejecutando = false; }
  }

  async function cargar(id: string) {
    try { vistas[id] = await leerFase(id, proyecto, true); delete errores[id]; }
    catch (e) { errores[id] = String(e).includes('os error 2') ? 'No hay evidencia disponible para esta corrida.' : String(e); }
  }
  async function abrir(id: string, forzar = false) {
    if (abierta !== id) {
      panel = 'Actividad';
      corridaSolicitada = null;
    }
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

<section bind:this={seccion} class="fases" aria-label="Plan de fases">
  <header class="resumen-fases">
    <h3>Plan <span>· {resumen.verificadas} de {objetivo.tareas.length} verificadas</span></h3>
  </header>
  {#each avisos as aviso (aviso)}<p class="aviso-captura" role="status">{aviso}</p>{/each}
  <ol>
    {#each objetivo.tareas as tarea, i (tarea.id)}
      {@const fase = resumen.fases[i]}
      {@const ids = [...new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter((id): id is string => !!id))]}
      {@const { extracto } = extractoConsigna(tarea.criterio ?? '')}
      {@const aviso = resultado ?? resultadoLocal}
      {@const corridaActiva = tarea.estado === 'en_curso' ? tarea.mision : null}
      {@const id = corridaSolicitada && ids.includes(corridaSolicitada) ? corridaSolicitada : tarea.mision ?? ids.at(-1)}
      {@const vista = id ? vistas[id] : undefined}
      {@const evidenciaActual = tarea.mision ? vistas[tarea.mision]?.evidence : undefined}
      {@const duracion = evidenciaActual ? duracionCorrida(evidenciaActual) : tarea.uso_intentos?.at(-1)?.uso_observado?.duracion_ms}
      {@const compartida = decisionCompartida === tarea.id}
      <li class="tarjeta-fase {tarea.estado}" class:requiere-decision={compartida}>
        <button type="button" class="fase" data-fase-id={tarea.id} aria-expanded={abierta === tarea.id} onclick={() => void abrir(tarea.id)}>
          <span class="consigna-fase">
            <strong>Fase {i + 1} <span class="extracto" title={extracto}>{extracto || 'Sin consigna registrada'}</span></strong>
          </span>
          <span class="estados">
            <span class="pildora-vista estado-fase {tarea.estado}">{etiquetaEstadoTarea(tarea.estado)}</span>
            {#if puedeIntegrarFase(tarea)}<span class="pildora-vista por-integrar">Por integrar</span>{/if}
          </span>
          <span class="indicador"><Icono nombre={abierta === tarea.id ? 'menos' : 'mas'} /></span>
        </button>
        <div class="avance">
          <div class="barra-fase" class:indeterminada={tarea.estado === 'en_curso'} role="progressbar"
            aria-valuemin={0} aria-valuemax={1} aria-valuenow={tarea.estado === 'en_curso' ? undefined : Number(tarea.estado === 'verificada')}
            aria-label={`Progreso de la fase ${i + 1}`}>
            <span class="relleno-progreso" use:progreso={{ id: JSON.stringify([objetivo.id, tarea.id]), valores: avances,
              valor: Number(tarea.estado === 'verificada') }}></span>
          </div>
          <span>{fase.proveedores} · {duracion == null ? 'Duración sin registrar' : duracionLegible(duracion)}</span>
        </div>
        {#if abierta === tarea.id}
          <div class="detalle">
            {#if tarea.estado === 'auditoria_incompleta'}
              <ReauditarFase objetivo={objetivo.id} fase={tarea}
                alActualizar={() => tarea.mision ? cargar(tarea.mision) : undefined} />
            {/if}
            <AccionesFase {objetivo} {tarea} {gestion} ocupado={ocupado || ejecutando}
              decisionCompartida={compartida}
              ejecutarAccion={(fn, mensaje) => void ejecutar(tarea.id, fn, mensaje)}
              resultado={aviso?.fase === tarea.id ? aviso : undefined}
              alVerActividad={() => { if (tarea.mision) void verActividad(tarea.mision); }}
              alCerrarRevision={() => cerrarRevision(tarea.id)} />
            <div class="segmentado-vista paneles" role="group" aria-label={`Contenido de la fase ${i + 1}`}>
              {#each paneles as nombre (nombre)}
                <button type="button" aria-pressed={panel === nombre} onclick={() => { panel = nombre; }}>{nombre}</button>
              {/each}
            </div>
            {#key panel}
              <div class="panel-fase">
                {#if ids.length > 1 && (panel === 'Actividad' || panel === 'Cambios' || panel === 'Evidencia')}
                  <label>Corrida <select value={id} onchange={(evento) => corridaSolicitada = evento.currentTarget.value}>
                    {#each ids as corrida, intento (corrida)}<option value={corrida}>Intento {intento + 1} · {corrida}</option>{/each}
                  </select></label>
                {/if}
                {#if panel === 'Actividad'}
                  <div tabindex="-1" bind:this={actividad}>
                    {#if id}
                      {#key id}
                        <ActividadEnVivo mision={id} activa={corridaActiva === id}
                          fase={`Fase ${i + 1}`} intento={ids.indexOf(id) + 1}
                          titulo="Actividad de la corrida" cancelando={ocupado || ejecutando}
                          alCancelar={() => confirmarCancelacionFase(objetivo.id, tarea.id, (fn, mensaje) => void ejecutar(tarea.id, fn, mensaje))}
                          criterio={tarea.criterio} promptBase={objetivo.titulo} />
                      {/key}
                    {:else}<p>Esta fase todavía no tiene una corrida vinculada.</p>{/if}
                  </div>
                {:else if panel === 'Consigna'}
                  <p class="consigna-completa">{tarea.criterio || 'Sin consigna registrada'}</p>
                  <p>Proveedores registrados: {fase.proveedores} · {fase.cuenta}</p>
                  <p>Escritura: {alcanceTarea(tarea)}</p>
                  {#if tarea.depende_de?.length}<p>Depende de: {tarea.depende_de.join(', ')}</p>{/if}
                  {#if tarea.revision_manual}<p>Revisión manual activa</p>{/if}
                  {#if tarea.archivos_aceptacion?.length}<p>Aceptación: {tarea.archivos_aceptacion.join(', ')}</p>{/if}
                  {#if tarea.prueba_aceptacion}<p>Prueba de aceptación: <code>{tarea.prueba_aceptacion}</code></p>{/if}
                  {#if tarea.candidato_reversion}
                    <p>Reversión preparada: <code>{tarea.candidato_reversion.commit}</code> · <code>{tarea.candidato_reversion.referencia}</code></p>
                  {/if}
                {:else if panel === 'Uso'}
                  <p>Intentos usados: {tarea.intentos_agente} de {objetivo.politica.intentos_por_agente} para este agente · {tarea.intentos} de {objetivo.politica.intentos_totales} en total</p>
                  {#if tarea.uso_intentos?.length}
                    <ul>{#each tarea.uso_intentos as uso (uso.mision)}
                      <li>{uso.agente} · {uso.reservadas} invocaciones reservadas
                        {#if uso.uso_observado?.duracion_ms != null} · {duracionLegible(uso.uso_observado.duracion_ms)}{/if}
                      </li>
                    {/each}</ul>
                  {/if}
                {:else if id}
                {#if errores[id]}
                  {#if errores[id] === 'No hay evidencia disponible para esta corrida.'}
                    <p role="status">No hay evidencia disponible para esta corrida.</p>
                  {:else}
                    <p role="alert">No se pudo leer la evidencia: {errores[id]}</p>
                  {/if}
                {/if}
                {#if vista && panel === 'Cambios'}
                  {#if seguirNavegacion}<button type="button" class="control-vista" onclick={() => irPestana('diff')}>Ver cambios de la tarea</button>{/if}
                  {#each vista.evidence.file_diffs ?? [] as diff (diff.path)}
                    {#if esBinario(diff)}<p><Icono nombre="adjunto" /> <code>{diff.path}</code></p>
                    {:else}
                      <details use:plegable><summary><code>{diff.path}</code> <span class="sumas">+{diff.added_lines} / −{diff.removed_lines}</span></summary><pre>{diff.patch}</pre>{#if diff.truncated}<p>Parche truncado a 32 KiB.</p>{/if}</details>
                    {/if}
                  {:else}<p>Esta corrida no registró cambios de archivos.</p>{/each}
                {:else if vista}
                  <p><strong>Auditoría:</strong> {tarea.estado === 'auditoria_incompleta' ? 'Incompleta' : vista.evidence.audit_verdict ?? 'Sin veredicto'} · <strong>Duración:</strong> {duracionCorrida(vista.evidence) === null ? 'No disponible' : duracionLegible(duracionCorrida(vista.evidence)!)}</p>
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
                {:else if !errores[id]}<p role="status">Cargando datos de la corrida…</p>{/if}
                {:else}<p>Esta fase todavía no tiene una corrida vinculada.</p>{/if}
              </div>
            {/key}
          </div>
        {:else if aviso?.fase === tarea.id}
          <p class="resultado-fase" class:error={aviso.error} role={aviso.error ? 'alert' : 'status'}>{aviso.texto}</p>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .fases { min-width:0; overflow-wrap:anywhere; }
  .resumen-fases { display:flex; flex-wrap:wrap; align-items:center; gap:8px; margin-bottom:5px; min-height:32px; color:var(--txt2); }
  .resumen-fases h3 { margin:0; font-size:var(--f-base); color:var(--txt); }
  .resumen-fases h3 span { font-weight:400; color:var(--txt2); }
  .aviso-captura { margin:4px 0; padding:7px 9px; border-radius:var(--r-control); background:var(--atnf); color:var(--atn); font-size:var(--f-sec); }
  ol { display:grid; gap:8px; list-style:none; margin:0 0 0 6px; padding:0 0 0 16px; border-inline-start:1px solid var(--borde-vista); }
  .tarjeta-fase { position:relative; min-width:0; border:1px solid var(--borde-vista); border-radius:var(--r-md); background:var(--panel); --estado-fase:var(--txt3); }
  .tarjeta-fase::before { content:''; position:absolute; inset:15px auto auto -21px; width:7px; height:7px; border-radius:50%; background:var(--estado-fase); }
  .tarjeta-fase.en_curso { --estado-fase:var(--pri-t); }
  .tarjeta-fase.verificada { --estado-fase:var(--ok); }
  .tarjeta-fase.parcial { --estado-fase:var(--atn); }
  .tarjeta-fase:is(.requiere-decision, .esperando_aprobacion, .bloqueada, .fallida) { --estado-fase:var(--rojo); }
  .fase { display:grid; grid-template-columns:minmax(0,1fr) auto auto; align-items:center; gap:6px 12px; width:100%; min-height:38px; padding:6px 12px; text-align:start; color:var(--txt); border-radius:var(--r-md); }
  .fase:hover { background:var(--hover-vista); }
  .consigna-fase { min-width:0; font-size:var(--f-base); }
  .consigna-fase strong { display:flex; align-items:baseline; gap:7px; min-width:0; white-space:nowrap; }
  .extracto { color:var(--txt2); font-weight:500; overflow:hidden; text-overflow:ellipsis; }
  .indicador { color:var(--txt2); display:grid; place-items:center; }
  .estados { display:flex; flex-wrap:wrap; gap:4px; }
  .estado-fase { white-space:normal; }
  .avance { display:flex; align-items:center; flex-wrap:wrap; gap:4px 10px; padding:0 12px 8px; color:var(--txt2); font-size:var(--f-etiqueta); }
  .barra-fase { width:4rem; height:5px; border-radius:var(--r-boton); overflow:hidden; background:var(--campo); }
  .barra-fase .relleno-progreso { background:var(--estado-fase); }
  .barra-fase.indeterminada { background:color-mix(in srgb, var(--estado-fase) 45%, var(--campo)); }
  .paneles { width:max-content; max-width:100%; flex-wrap:wrap; border-radius:var(--r-md); }
  .paneles button { border-radius:var(--r-sm); }
  .panel-fase { margin-top:10px; min-width:0; }
  .panel-fase select { max-width:100%; }
  .por-integrar { background:var(--atnf); color:var(--atn); }
  .estado-fase.verificada { background:var(--okf); color:var(--ok); }
  .estado-fase.esperando_aprobacion, .estado-fase.bloqueada, .estado-fase.parcial { background:var(--atnf); color:var(--atn); }
  .estado-fase.en_curso { background:var(--okf); color:var(--ok); }
  .estado-fase.fallida { background:var(--rojof); color:var(--rojo); }
  .detalle { min-width:0; padding:4px 12px 12px; font-size:var(--f-sec); user-select:text; }
  .consigna-completa { max-width:75ch; white-space:pre-wrap; }
  .resultado-fase { margin:8px 12px; color:var(--ok); }
  .resultado-fase.error { color:var(--rojo); }
  .panel-fase h4 { margin:20px 0 8px; }
  .comparacion { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .comparacion figure { margin:0; min-width:0; border:1px solid var(--linea); border-radius:8px; overflow:hidden; background:var(--campo); }
  figcaption { padding:8px; font-weight:700; }
  .capturar { display:flex; flex-wrap:wrap; gap:8px; align-items:end; margin:12px 0; }
  .capturar label { display:grid; gap:4px; min-width:0; max-width:100%; }
  .capturar select, .capturar button { padding:8px; border:1px solid var(--linea2); border-radius:7px; color:var(--txt); background:var(--campo); }
  .capturar select { min-width:0; }
  button:disabled { opacity:.5; }
  details { border-top:1px solid var(--linea); }
  summary { cursor:pointer; min-height:32px; align-content:center; }
  @media (any-pointer:coarse) { summary, .paneles button, .fase { min-height:44px; } }
  .sumas { color:var(--pri-t); margin-left:8px; }
  pre { overflow-x:auto; padding:12px; background:var(--campo); font-size:0.75rem; line-height:1.5; }
  .fase:focus-visible, summary:focus-visible, select:focus-visible, .capturar button:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  @container ventana (max-width:720px) {
    .fase { grid-template-columns:minmax(0,1fr) auto; }
    .indicador { grid-column:2; grid-row:1; }
    .estados { grid-column:1/-1; }
    .comparacion { grid-template-columns:minmax(0,1fr); }
  }
</style>
