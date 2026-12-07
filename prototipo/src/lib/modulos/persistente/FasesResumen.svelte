<script lang="ts">
  import { aparecer } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { presentarFase } from './presentacionFaseModelo';
  import { esBinario } from '../proyecto/diffModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import { getContext, tick, untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana } = usarNavegacion();
  import { adjuntarCapturaFase, leerFase, type ObjetivoPersistente, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import CaptureView from '$lib/modulos/design/CaptureView.svelte';
  import { comparable } from '$lib/modulos/design/service';
  import { duracionCorrida, duracionLegible, esConflictoIntegracion, puedeIntegrarFase } from './faseModelo';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import AccionesFase from './AccionesFase.svelte';
  import type { EjecutarAccionFase, GestionFase, ResultadoAccion } from './accionesFaseModelo';
  import { alcanceTarea } from './alcance';
  import { faseAbiertaInicial, nombreProveedor, resumirFases, textoProgreso } from './resumenFases';
  import { cargarTareas } from '$lib/estado/tareas.svelte';

  let { objetivo, avisos = [], ocupado = false, seguirNavegacion = false, gestion, ejecutarAccion, resultado, decisionCompartida }: {
    objetivo: ObjetivoPersistente;
    avisos?: string[];
    ocupado?: boolean;
    seguirNavegacion?: boolean;
    gestion?: GestionFase;
    ejecutarAccion?: EjecutarAccionFase;
    decisionCompartida?: string;
    resultado?: ResultadoAccion & { fase: string };
  } = $props();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let seccion: HTMLElement;
  let contenedorPanel = $state<HTMLElement>();
  let abierta = $state<string | null>(null);
  let vistas = $state<Record<string, VistaEvidenciaFase>>({});
  let errores = $state<Record<string, string>>({});
  let seleccion = $state<Record<string, string>>({});
  const paneles = ['Actividad', 'Cambios', 'Consigna', 'Uso', 'Evidencia'] as const;
  let panel = $state<(typeof paneles)[number]>('Actividad');
  let corridaSolicitada = $state<string | null>(null);
  let errorRevision = $state(false);
  let vistaVeredicto = $state<Promise<typeof import('../cerebro/Veredicto.svelte')> | null>(null);
  let archivoSeleccionado = $state('');
  let errorAuditoria = $state<Record<string, string>>({});
  const cargas = new Map<string, Promise<void>>();
  const corridasActivas = new Set<string>();
  let ejecutando = $state(false);
  let resultadoLocal = $state<typeof resultado>();
  const proyecto = $derived(nav.proyecto ?? '');
  const resumen = $derived(resumirFases(objetivo));

  $effect(() => {
    if (!visible()) return;
    const salto = seguirNavegacion && objetivo.id === nav.tarea && nav.pestana === 'fases' ? nav.fase : null;
    if (salto && objetivo.tareas.some(t => t.id === salto)) {
      untrack(() => {
        nav.fase = null;
        void mostrarFase(salto);
      });
    } else if (resumen.fases.length && !resumen.fases.some(fase => fase.id === abierta)) {
      const primera = resumen.fases.find(fase => fase.id === decisionCompartida)?.id ?? resumen.fases.find(fase => fase.categoria === 'enCurso')?.id
        ?? faseAbiertaInicial(resumen) ?? resumen.fases[0].id;
      untrack(() => abrir(primera));
    }
  });

  $effect(() => {
    if (!visible() || !abierta) return;
    const tarea = objetivo.tareas.find(tarea => tarea.id === abierta);
    const ultimo = tarea?.mision ?? tarea?.historial_misiones?.at(-1);
    const id = corridaSolicitada ?? ultimo;
    if (ultimo && tarea?.estado === 'en_curso') corridasActivas.add(ultimo);
    untrack(() => {
      if (ultimo && tarea?.estado !== 'en_curso' && corridasActivas.delete(ultimo)) void cargar(ultimo, true);
      for (const corrida of new Set([id, ultimo])) {
        if (corrida && !vistas[corrida] && !errores[corrida]) void cargar(corrida);
      }
    });
  });

  function enfocarFase(id: string) {
    const cabecera = Array.from(seccion?.querySelectorAll<HTMLElement>('[data-fase-id]') ?? [])
      .find(elemento => elemento.dataset.faseId === id);
    cabecera?.focus({ preventScroll: true });
    cabecera?.scrollIntoView({ block: 'nearest' });
  }

  async function mostrarFase(id: string) {
    abrir(id);
    await tick();
    if (visible()) enfocarFase(id);
  }

  function moverFase(evento: KeyboardEvent) {
    if (evento.altKey || evento.metaKey || evento.ctrlKey || evento.shiftKey) return;
    const direccion = ['j', 'ArrowDown'].includes(evento.key) ? 1 : ['k', 'ArrowUp'].includes(evento.key) ? -1 : 0;
    if (!direccion) return;
    evento.preventDefault();
    const id = evento.currentTarget instanceof HTMLElement ? evento.currentTarget.dataset.faseId : undefined;
    const siguiente = objetivo.tareas[objetivo.tareas.findIndex(tarea => tarea.id === id) + direccion];
    if (siguiente) void mostrarFase(siguiente.id);
  }

  async function verCambios() {
    panel = 'Cambios';
    await tick();
    contenedorPanel?.focus({ preventScroll: true });
  }

  async function revisarIntegracion() {
    panel = 'Evidencia';
    errorRevision = false;
    vistaVeredicto = import('../cerebro/Veredicto.svelte').catch(error => {
      errorRevision = true;
      throw error;
    });
    await tick();
    contenedorPanel?.focus({ preventScroll: true });
  }

  function entrar(nodo: HTMLElement) {
    if (document.activeElement !== document.body && document.activeElement?.matches(':focus-visible')) return;
    return aparecer(nodo, movimientoReducido()
      ? { vars: { opacidad: 0 }, dur: .12, fundirReducido: true }
      : { vars: { y: 4, opacidad: 0 }, dur: .22 });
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

  function cargar(id: string, actualizar = false): Promise<void> {
    const pendiente = cargas.get(id);
    if (pendiente) return actualizar ? pendiente.then(() => cargar(id)) : pendiente;
    delete errores[id];
    const pedido = leerFase(id, proyecto, true)
      .then(vista => { vistas[id] = vista; })
      .catch(error => { errores[id] = String(error); })
      .finally(() => { cargas.delete(id); });
    cargas.set(id, pedido);
    return pedido;
  }

  function abrir(id: string) {
    if (abierta === id) return;
    panel = 'Actividad';
    vistaVeredicto = null;
    corridaSolicitada = null;
    archivoSeleccionado = '';
    abierta = id;
  }

  async function adjuntar(run: string, momento: 'antes' | 'despues') {
    try { vistas[run] = await adjuntarCapturaFase(run, proyecto, seleccion[run], momento); delete errores[run]; }
    catch (e) { errores[run] = String(e); }
  }
</script>

<section bind:this={seccion} class="fases" aria-label="Plan de fases" use:entrar>
  <header class="resumen-fases">
    <h3>Plan de fases</h3>
    <span>{textoProgreso(resumen, objetivo.tareas.length).join(' · ')}</span>
  </header>
  <ol class="lista-fases" role="list">
    {#each objetivo.tareas as tarea, i (tarea.id)}
      {@const fase = resumen.fases[i]}
      {@const ids = [...new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter((id): id is string => !!id))]}
      {@const aviso = resultado?.fase === tarea.id ? resultado : resultadoLocal?.fase === tarea.id ? resultadoLocal : undefined}
      {@const id = corridaSolicitada && ids.includes(corridaSolicitada) ? corridaSolicitada : tarea.mision ?? ids.at(-1)}
      {@const vista = id ? vistas[id] : undefined}
      {@const ultima = tarea.mision ?? ids.at(-1)}
      {@const evidencia = ultima ? vistas[ultima]?.evidence : undefined}
      {@const uso = ultima ? tarea.uso_intentos?.find(uso => uso.mision === ultima) : tarea.uso_intentos?.at(-1)}
      {@const agente = uso?.agente ?? evidencia?.receipts.find(recibo => ['implementador', 'implementer', 'ejecutor'].includes(recibo.role))?.agent}
      {@const duracion = (evidencia && duracionCorrida(evidencia)) ?? uso?.uso_observado?.duracion_ms}
      {@const decision = presentarFase(objetivo, tarea, !!gestion, evidencia)}
      <li class="tarjeta-fase {tarea.estado}" class:seleccionada={abierta === tarea.id}
        class:espera={decision.esperaDecision}>
        {#snippet tituloFase()}
          <span class="numero">Fase {i + 1}</span>
          <span class="extracto" title={decision.titulo}>{decision.titulo}</span>
          <span class="estados">
            <span class="pildora-vista estado-fase">{decision.estado}</span>
            {#if puedeIntegrarFase(tarea)}<span class="pildora-vista por-integrar">Por integrar</span>{/if}
          </span>
        {/snippet}
        <header class="cabecera">
          <h4>
            {#if objetivo.tareas.length > 1}
              <button type="button" class="fase" data-fase-id={tarea.id} aria-current={abierta === tarea.id ? 'true' : undefined}
                onkeydown={moverFase} onclick={() => abrir(tarea.id)}>{@render tituloFase()}</button>
            {:else}
              <span class="fase" data-fase-id={tarea.id} tabindex="-1">{@render tituloFase()}</span>
            {/if}
          </h4>
          <div class="datos-fase">
            {#if agente || tarea.agentes?.length}<span><Icono nombre="agente" tamano={14} />{agente ? nombreProveedor(agente) : fase.proveedores}</span>{/if}
            {#if duracion != null}<span><Icono nombre="reloj" tamano={14} />{duracionLegible(duracion)}</span>{/if}
          </div>
          {#if decision.resumen}<p class="resultado-humano">{decision.resumen}</p>{/if}
        </header>
        {#if abierta === tarea.id}
          <div class="detalle">
            <AccionesFase {objetivo} {tarea} {gestion} {decision} ocupado={ocupado || ejecutando}
              enRevision={panel === 'Evidencia' && !!vistaVeredicto && !errorRevision}
              ejecutarAccion={(fn, mensaje) => void ejecutar(tarea.id, fn, mensaje)} resultado={aviso}
              alVerCambios={verCambios} alActualizar={() => tarea.mision ? cargar(tarea.mision, true) : undefined}
              alErrorAuditoria={(error) => errorAuditoria[tarea.id] = error}
              alRevisarIntegracion={revisarIntegracion} />
            <div class="barra-panel">
              <div class="segmentado-vista paneles" role="group" aria-label={`Contenido de la fase ${i + 1}`}>
                {#each paneles as nombre (nombre)}
                  <button type="button" aria-pressed={panel === nombre} onclick={() => { panel = nombre; }}>{nombre}</button>
                {/each}
              </div>
              {#if ids.length > 1 && panel !== 'Consigna' && panel !== 'Uso'}
                <label class="intento">Intento
                  <select value={id} onchange={(evento) => { corridaSolicitada = evento.currentTarget.value; archivoSeleccionado = ''; }}>
                    {#each ids as corrida, intento (corrida)}<option value={corrida}>Intento {intento + 1}</option>{/each}
                  </select>
                </label>
              {/if}
            </div>
            <div class="panel-fase" role="region" aria-label={panel} bind:this={contenedorPanel} tabindex="-1">
              {#if panel === 'Actividad'}
                {#if id}
                  {#key id}<ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso' && tarea.mision === id} modo={panel} evidencia={vista?.evidence} />{/key}
                {:else}
                  <EstadoVacio titulo={tarea.estado === 'en_curso' ? 'Esperando que el motor asigne una corrida…' : 'Todavía no hay actividad registrada'} icono="onda" />
                {/if}
              {:else if panel === 'Consigna'}
                <p class="consigna-completa">{tarea.criterio || 'Sin consigna registrada'}</p>
                <p>Proveedores registrados: {fase.proveedores} · {fase.cuenta}</p>
                <p>Escritura: {alcanceTarea(tarea)}</p>
                {#if tarea.depende_de?.length}<p>Depende de: {tarea.depende_de.map(id => { const indice = objetivo.tareas.findIndex(fase => fase.id === id); return indice >= 0 ? `Fase ${indice + 1}` : 'Fase no disponible'; }).join(', ')}</p>{/if}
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
              {:else if panel === 'Cambios'}
                {@const archivos = vista?.evidence.file_diffs ?? []}
                {#if seguirNavegacion}<button type="button" class="control-vista" onclick={() => irPestana('diff')}>Abrir cambios de la tarea</button>{/if}
                {#if archivos.length}
                  {@const diff = archivos.find(archivo => archivo.path === archivoSeleccionado) ?? archivos[0]}
                  <label class="archivo">Archivo
                    <select value={diff.path} onchange={(evento) => archivoSeleccionado = evento.currentTarget.value}>
                      {#each archivos as archivo (archivo.path)}<option value={archivo.path}>{archivo.path}</option>{/each}
                    </select>
                    <span class="sumas">+{diff.added_lines} / −{diff.removed_lines}</span>
                  </label>
                  {#key diff.path}
                    {#if esBinario(diff)}<p>Archivo binario</p>
                    {:else if diff.patch}
                      <!-- svelte-ignore a11y_no_noninteractive_tabindex (El parche tiene desplazamiento propio.) -->
                      <pre tabindex="0" aria-label="Parche del archivo">{diff.patch}</pre>
                    {:else}<p>El archivo no tiene un parche registrado.</p>{/if}
                  {/key}
                  {#if diff.truncated}<p>Se muestra una parte del parche registrado.</p>{/if}
                {:else if id}
                  {#key id}<ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso' && tarea.mision === id} modo={panel} evidencia={vista?.evidence} />{/key}
                {:else}<p>Esta fase todavía no tiene cambios registrados.</p>{/if}
              {:else}
                {#each avisos as aviso}<p class="aviso-captura" role="status">{aviso}</p>{/each}
                {#if decision.porIntegrar && vistaVeredicto}
                  {#await vistaVeredicto}<p role="status">Abriendo revisión…</p>
                  {:then vista}
                    <vista.default objetivo={objetivo.id} tarea={tarea.id} ocupado={ocupado || ejecutando}
                      ejecutarAccion={(fn, mensaje) => void ejecutar(tarea.id, fn, mensaje)}
                      cerrar={() => { vistaVeredicto = null; enfocarFase(tarea.id); }} />
                  {:catch}<p role="alert">No se pudo abrir la revisión. Pulsa «Revisar integración» para reintentar.</p>{/await}
                {/if}
                {#if tarea.motivo || aviso?.error || errorAuditoria[tarea.id]}
                  <h4>Diagnóstico registrado de la fase</h4>
                  {#if tarea.motivo}<pre>{tarea.motivo}</pre>{/if}
                  {#if aviso?.error}<pre>{aviso.texto}</pre>{/if}
                  {#if errorAuditoria[tarea.id]}<pre>{errorAuditoria[tarea.id]}</pre>{/if}
                {/if}
                {#if id}
                  <p>Corrida <code>{id}</code></p>
                  {#if errores[id]}
                    <p role="status">{errores[id].includes('os error 2') ? 'No hay evidencia disponible para esta corrida.' : errores[id]}</p>
                    <button type="button" class="control-vista" onclick={() => void cargar(id)}>Reintentar</button>
                  {/if}
                  {#if vista}
                    <p><strong>Veredicto registrado</strong> · {vista.evidence.audit_verdict ?? 'Sin veredicto'}</p>
                    <h4>Antes / Después</h4>
                    {#if vista.before || vista.after}
                      <div class="comparacion">
                        <figure>{#if vista.before}<CaptureView capture={vista.before} />{:else}<p>Sin captura anterior</p>{/if}<figcaption>Antes{vista.before ? ` · ${vista.before.comment.startsWith('Fase ') ? 'automática' : 'manual'}` : ''}</figcaption></figure>
                        <figure>{#if vista.after}<CaptureView capture={vista.after} />{:else}<p>Sin captura posterior</p>{/if}<figcaption>Después{vista.after ? ` · ${vista.after.comment.startsWith('Fase ') ? 'automática' : 'manual'}` : ''}</figcaption></figure>
                      </div>
                      {#if vista.before && vista.after && !comparable(vista.before.original, vista.after.original)}<p>Las capturas tienen distintas dimensiones o URL; se muestran por separado.</p>{/if}
                    {:else}<p>Esta fase no tiene capturas de una interfaz visible vinculadas.</p>{/if}
                    {#if vista.captures.length}
                      <div class="capturar"><label>Captura de Diseño <select aria-label={`Captura para fase ${i + 1}`} bind:value={seleccion[id]}><option value="">Elegir captura</option>{#each vista.captures as c}<option value={c.id}>{c.comment || c.original.title}</option>{/each}</select></label>
                        <button type="button" class="control-vista" disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'antes')}>Adjuntar como antes</button>
                        <button type="button" class="control-vista" disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'despues')}>Adjuntar como después</button>
                      </div>
                    {:else}<button type="button" class="control-vista" onclick={() => irPestana('diseno')}>Tomar captura en Diseño</button>{/if}
                  {:else if !errores[id]}<p role="status">Cargando evidencia…</p>{/if}
                  {#key id}<ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso' && tarea.mision === id} modo={panel} evidencia={vista?.evidence} />{/key}
                {:else if !tarea.motivo}<p>Esta fase todavía no tiene evidencia registrada.</p>{/if}
              {/if}
            </div>
          </div>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .fases { min-width:0; overflow-wrap:anywhere; }
  .resumen-fases { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:4px 12px; margin-bottom:8px; min-height:32px; color:var(--txt2); font-size:var(--f-sec); }
  h3, h4, .resultado-humano { margin:0; }
  .resumen-fases h3 { font-size:var(--f-base); color:var(--txt); }
  .aviso-captura { margin:4px 0; padding:7px 9px; border-radius:var(--r-control); background:var(--atnf); color:var(--atn); font-size:var(--f-sec); }
  .lista-fases { display:grid; gap:10px; list-style:none; margin:0; padding:0; }
  .tarjeta-fase { min-width:0; border:1px solid var(--borde-vista); border-radius:var(--r-tarjeta); background:var(--tarjeta-vidrio, var(--panel)); --estado:var(--txt2); --fondo-estado:var(--campo); }
  .tarjeta-fase.seleccionada { border-color:color-mix(in srgb, var(--estado) 34%, var(--borde-vista)); }
  .tarjeta-fase:is(.en_curso, .verificada) { --estado:var(--ok); --fondo-estado:var(--okf); }
  .tarjeta-fase:is(.espera, .auditoria_incompleta, .parcial, .esperando_aprobacion) { --estado:var(--atn); --fondo-estado:var(--atnf); }
  .tarjeta-fase:is(.fallida, .fallida_auditoria, .bloqueada) { --estado:var(--rojo); --fondo-estado:var(--rojof); }
  .cabecera { display:grid; gap:8px; padding:12px 14px; border-radius:inherit; background:linear-gradient(105deg, color-mix(in srgb, var(--fondo-estado) 50%, transparent), transparent 72%); }
  .fase { display:flex; align-items:center; gap:6px 10px; width:100%; font-size:var(--f-base); text-align:start; color:var(--txt); }
  button.fase { border-radius:var(--r-control); }
  button.fase:hover { background:var(--hover-vista); }
  .numero { flex:none; color:var(--estado); font-size:var(--f-etiqueta); font-variant-numeric:tabular-nums; }
  .extracto { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .estados { display:flex; flex-wrap:wrap; gap:4px; }
  .estado-fase { background:var(--fondo-estado); color:var(--estado); white-space:normal; }
  .por-integrar { background:var(--atnf); color:var(--atn); }
  .datos-fase { display:flex; flex-wrap:wrap; gap:6px 14px; color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
  .datos-fase:empty { display:none; }
  .datos-fase span { display:inline-flex; align-items:center; gap:6px; }
  .resultado-humano { font-size:var(--f-base); line-height:1.45; }
  .detalle { display:grid; gap:12px; min-width:0; padding:0 14px 14px; font-size:var(--f-sec); user-select:text; }
  .barra-panel { display:flex; align-items:center; flex-wrap:wrap; justify-content:space-between; gap:8px; padding-top:10px; border-top:1px solid var(--borde-vista); }
  .paneles { width:max-content; max-width:100%; flex-wrap:wrap; border-radius:var(--r-md); }
  .paneles button { border-radius:var(--r-sm); }
  .panel-fase { min-width:0; }
  .panel-fase h4:not(:first-child) { margin:14px 0 8px; }
  .intento, .archivo { display:flex; flex-wrap:wrap; gap:6px 8px; align-items:center; min-width:0; color:var(--txt2); }
  .archivo { margin:10px 0; }
  select { max-width:100%; min-width:0; min-height:var(--h-control); padding-inline:6px; border:1px solid var(--linea2); border-radius:var(--r-control); color:var(--txt); background:var(--campo); }
  .consigna-completa { max-width:75ch; white-space:pre-wrap; line-height:1.55; }
  .comparacion { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .comparacion figure { margin:0; min-width:0; border:1px solid var(--linea); border-radius:8px; overflow:hidden; background:var(--campo); }
  figcaption { padding:8px; font-weight:700; }
  .capturar { display:flex; flex-wrap:wrap; gap:8px; align-items:end; margin:12px 0; }
  .capturar label { display:grid; gap:4px; min-width:0; max-width:100%; }
  .sumas { color:var(--pri-t); font-variant-numeric:tabular-nums; }
  pre { overflow:auto; max-height:28rem; margin:6px 0; padding:10px; border-radius:var(--r-control); background:var(--campo); font-size:var(--f-etiqueta); line-height:1.5; }
  .fase:focus-visible, select:focus-visible, pre:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  @media (any-pointer:coarse) { .paneles button, button.fase { min-height:44px; } }
  @container ventana (max-width:520px) {
    .fase { flex-wrap:wrap; }
    .extracto { flex-basis:65%; }
    .comparacion { grid-template-columns:minmax(0,1fr); }
  }
</style>
