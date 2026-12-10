<script lang="ts">
  import { onMount } from 'svelte';
  import { actividadImportacion } from '$lib/estado/chats.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import DetalleTecnico from '$lib/modulos/persistente/DetalleTecnico.svelte';
  import { irTarea } from '$lib/estado/navegacion.svelte';
  import { tareasUI } from '$lib/estado/tareas.svelte';
  import { apertura, alternarMovimiento, desde, relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { informar } from '$lib/shell/escritorio.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import type { Proyecto } from '$lib/tipos';
  import {
    agenteNombre, agentesAnalisis, analizarImportado, aprobarImportacion,
    leerInforme, type OpcionAnalisis,
  } from './estadoImportacion.svelte';
  import PermitirDependencias from '$lib/modulos/apps/PermitirDependencias.svelte';
  import DatosClaveInforme from './DatosClaveInforme.svelte';
  import ValorCopiableInforme from './ValorCopiableInforme.svelte';
  import {
    alternarFiltroSeveridad, clasificacionesHallazgos, contarHallazgos, hallazgosVisibles,
    objetivosSeleccionados, rechazoFases, tiempoAnalisis,
    type Analisis, type ClasificacionHallazgo, type ImportacionProyecto,
  } from './importacionModelo';

  let { proyecto, importacion, inspector = false, alRevisar }: {
    proyecto: Proyecto; importacion: ImportacionProyecto; inspector?: boolean; alRevisar?: () => void;
  } = $props();
  const titulo = $props.id();
  const listaHallazgos = `${titulo}-hallazgos`;
  const fechaInforme = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
  const areas: Record<string, string> = {
    frontend: 'Interfaz', backend: 'Backend', integracion: 'Integración',
    pruebas: 'Pruebas', docs: 'Documentación', datos: 'Datos', otro: 'Otro',
  };
  let analisis = $state<Analisis | null>();
  let errorLectura = $state('');
  let error = $state('');
  let aprobando = $state(false);
  let agentes = $state<OpcionAnalisis[]>([]);
  let agente = $state('');
  let consultando = $state(false);
  let filtro = $state('');
  let filtroSeveridad = $state<ClasificacionHallazgo | null>(null);
  let seleccion = $state<Record<string, boolean>>({});
  let ediciones = $state<Record<string, string>>({});
  const activo = $derived(actividadImportacion[proyecto.id]);
  let ahora = $state(Date.now());
  const etapas = { preparando: 'Preparando el análisis', leyendo: 'Leyendo el repositorio', validando: 'Comprobando la revisión y preparando el informe' };
  sondearVisible(() => { ahora = Date.now(); }, 1000, () => !!activo);
  const detalleFallo = $derived([importacion.error, errorLectura].filter(Boolean).join('\n'));
  const informe = $derived(analisis?.informe);
  const conteo = $derived(contarHallazgos(informe?.hallazgos ?? []));
  const resumenSeveridad = $derived(clasificacionesHallazgos.filter(grupo => conteo[grupo.id] > 0));
  const visibles = $derived(hallazgosVisibles(informe?.hallazgos ?? [], filtro, filtroSeveridad));
  const rechazo = $derived(informe && rechazoFases(informe));
  const puedeAceptar = $derived(!!informe?.fases.length && importacion.estado !== 'aceptado');
  const objetivoAprobado = $derived(tareasUI.objetivos.find(o => o.id === importacion.id));
  const plan = $derived(objetivosSeleccionados(informe?.fases ?? [], seleccion, ediciones));

  $effect(() => {
    const repo = importacion.repo;
    const estado = importacion.estado;
    analisis = undefined;
    errorLectura = '';
    if (activo || estado === 'error') return;
    let vigente = true;
    void leerInforme(repo).then(valor => {
      if (!vigente) return;
      analisis = valor;
      filtro = '';
      filtroSeveridad = null;
      seleccion = {};
      ediciones = {};
    }).catch(e => { if (vigente) errorLectura = String(e); });
    return () => { vigente = false; };
  });
  onMount(() => { if (!inspector) void consultar(); });

  async function consultar() {
    consultando = true;
    error = '';
    try {
      agentes = await agentesAnalisis();
      agente = agentes.find(a => a.id === importacion.agente)?.id ?? agentes[0]?.id ?? '';
    } catch { error = 'No se pudieron consultar los agentes.'; }
    finally { consultando = false; }
  }

  async function analizar() {
    const opcion = agentes.find(a => a.id === agente);
    if (!opcion) return;
    error = '';
    await analizarImportado(proyecto.id, opcion);
  }

  async function aprobar() {
    if (aprobando || activo || !analisis || plan.error) return;
    aprobando = true;
    error = '';
    try { await aprobarImportacion(proyecto, importacion, analisis, plan.objetivos); }
    catch (e) {
      error = String(e);
      informar(e);
    } finally { aprobando = false; }
  }

  function seleccionar(id: string, casilla: HTMLInputElement) {
    seleccion = { ...seleccion, [id]: casilla.checked };
    if (casilla.checked) desde(casilla, { escala: .84 }, { dur: .12 });
  }
</script>

<section class="informe" class:inspector aria-labelledby={titulo}>
  <header>
    <h2 id={titulo}>Informe de importación</h2>
    {#if activo}
      <div class="analisis-activo">
        {#await import('$lib/ui/orbe/Orbe.svelte') then modulo}
          <modulo.default estado="pensando" tamano={inspector ? 20 : 32} decorativo />
        {/await}
        <div>
          <div role="status">
            <p>{agenteNombre[activo.agente]} está analizando el repositorio en solo lectura.</p>
            <p class="metadato">{etapas[activo.etapa]}</p>
          </div>
          <p class="metadato">Tiempo transcurrido · {tiempoAnalisis(activo.inicio, ahora)}</p>
        </div>
      </div>
    {:else if analisis}
      {#if conteo.critico}
        <p class="aviso-critico seleccionable">{conteo.critico === 1
          ? 'La revisión encontró 1 problema crítico.'
          : `La revisión encontró ${conteo.critico} problemas críticos.`}</p>
      {/if}
      <p class="metadato seleccionable">
        {agenteNombre[analisis.agente]}{#if analisis.modelo} · {analisis.modelo}{/if}
        {#if analisis.head} · Commit <code>{analisis.head.slice(0, 12)}</code>{/if}
        {#if analisis.fecha_ms != null} · {fechaInforme.format(analisis.fecha_ms)}{/if}
      </p>
    {:else if !detalleFallo && importacion.estado !== 'error'}
      <p class="metadato" role="status">{analisis === undefined && ['listo', 'aceptado'].includes(importacion.estado)
        ? 'Abriendo el informe…' : 'Informe pendiente.'}</p>
    {/if}
    {#if importacion.nota}<p class="metadato seleccionable">{importacion.nota}</p>{/if}
  </header>

  {#if !activo && (detalleFallo || importacion.estado === 'error')}
    <p class="fallo" role="alert">{importacion.error || importacion.estado === 'error'
      ? 'El análisis no terminó bien. Puedes volver a intentarlo o elegir otro agente.'
      : 'No se pudo abrir el informe de importación.'}</p>
    {#if detalleFallo}<DetalleTecnico texto={detalleFallo} />{/if}
  {/if}

  {#if informe && !activo}
    {#key importacion.repo}
      <PermitirDependencias repo={importacion.repo} revision={analisis?.revision} />
    {/key}
    {#snippet fichas()}{@render tecnologias(informe!.stack)}{/snippet}
    {#if inspector}
      <div class="bloque">
        <p class="resumen seleccionable">{informe.resumen}</p>
        <p class="metadato">{informe.hallazgos.length} hallazgos · {informe.fases.length} fases disponibles</p>
        {#if informe.fases_descartadas}<p class="metadato">{informe.fases_descartadas} fases omitidas</p>{/if}
        {#if importacion.estado === 'aceptado'}<p class="metadato">Plan aceptado</p>{/if}
        {@render tecnologias(informe.stack)}
        {#if alRevisar}<button class="control-vista" onclick={alRevisar}>Abrir informe en el proyecto</button>{/if}
      </div>
    {:else}
      <div in:alternarMovimiento={{ ...apertura, dur: .14, durReducida: 0 }}>
        <section class="bloque">
          <h3>Resumen</h3>
          <p class="resumen seleccionable">{informe.resumen}</p>
        </section>
        <section class="bloque datos">
          <h3>Datos clave</h3>
          <DatosClaveInforme {informe} rama={importacion.rama} pruebasBase={analisis?.pruebas_base}
            tecnologias={fichas} />
        </section>
        <section class="bloque">
          <div class="barra-bloque">
            <h3>Hallazgos</h3>
            {#if informe.hallazgos.length}
              <input class="control-vista filtro" type="search" aria-label="Buscar en hallazgos"
                placeholder="Buscar en hallazgos" bind:value={filtro} />
            {/if}
          </div>
          {#if resumenSeveridad.length}
            <div class="resumen-severidad" role="group" aria-label="Filtrar hallazgos por severidad">
              {#each resumenSeveridad as grupo, indice (grupo.id)}
                {#if indice > 0}<span aria-hidden="true">·</span>{/if}
                <button type="button" class="pastilla {grupo.id}" aria-controls={listaHallazgos}
                  aria-pressed={filtroSeveridad === grupo.id}
                  onclick={() => filtroSeveridad = alternarFiltroSeveridad(filtroSeveridad, grupo.id)}>
                  {conteo[grupo.id]} {conteo[grupo.id] === 1 ? grupo.singular : grupo.plural}
                </button>
              {/each}
            </div>
          {/if}
          <div id={listaHallazgos}>
            {#if visibles.length}
              <ul class="hallazgos" role="list">
                {#each visibles as { hallazgo: h, clasificacion }}
                  <li>
                    <div class="cabecera-hallazgo">
                      <span class="pastilla {clasificacion.id}">{clasificacion.etiqueta}</span>
                      <span class="metadato seleccionable">{h.categoria}</span>
                      <ValorCopiableInforme valor={`${h.archivo}:${h.linea}`} tipo="ruta" rutaEditor={`${importacion.repo}/${h.archivo}`} />
                    </div>
                    <p class="seleccionable">{h.detalle}</p>
                  </li>
                {/each}
              </ul>
            {:else}
              <p role="status">{informe.hallazgos.length ? 'No hay hallazgos que coincidan con los filtros.' : 'El agente no registró hallazgos.'}</p>
            {/if}
          </div>
          {#if informe.hallazgos_descartados}
            <p class="metadato">{informe.hallazgos_descartados === 1
              ? 'Se omitió 1 hallazgo que no se pudo comprobar en el repositorio.'
              : `Se omitieron ${informe.hallazgos_descartados} hallazgos que no se pudieron comprobar en el repositorio.`}</p>
          {/if}
        </section>
        <section class="bloque">
          <h3>Fases propuestas</h3>
          {#if importacion.estado === 'aceptado'}
            <p role="status">Plan aceptado.</p>
            {#if objetivoAprobado}<button class="control-vista" onclick={() => irTarea(proyecto.id, importacion.id, 'fases')}>Ver fases aceptadas</button>{/if}
          {/if}
          {#if informe.fases_descartadas && !rechazo}
            <p class="metadato">{informe.fases_descartadas === 1
              ? 'Se omitió 1 fase que no cumplía el formato del plan.'
              : `Se omitieron ${informe.fases_descartadas} fases que no cumplían el formato del plan.`}</p>
          {/if}
          {#if rechazo}
            <p class="fallo seleccionable" role="status">{rechazo}</p>
          {:else if !informe.fases.length}
            <p>El agente no propuso fases con la evidencia disponible.</p>
          {:else if informe.motivo_fases}
            <p class="metadato seleccionable">{informe.motivo_fases}</p>
          {/if}
          {#each informe.fases as fase, indice (fase.id)}
            {@const dependencias = fase.depende_de ?? (indice > 0 ? [informe.fases[indice - 1].id] : [])}
            {@const incluida = Object.hasOwn(seleccion, fase.id) && seleccion[fase.id]}
            {@const casilla = `${titulo}-fase-${indice}`}
            <div class="fase" class:incluida>
              <div class="cabecera-fase">
                {#if puedeAceptar}
                  <input id={casilla} type="checkbox" aria-label={`Incluir fase ${indice + 1}: ${fase.titulo}`}
                    checked={incluida} onchange={e => seleccionar(fase.id, e.currentTarget)} disabled={aprobando} />
                {/if}
                <span class="metadato">{indice + 1}</span>
                <h4>{#if puedeAceptar}<label for={casilla}>{fase.titulo}</label>{:else}{fase.titulo}{/if}</h4>
                <span class="ficha">{areas[fase.area] ?? fase.area}</span>
              </div>
              <div class="detalle-fase">
                {#if puedeAceptar}
                  <label class="objetivo">Objetivo
                    <textarea maxlength="600" rows="2" disabled={aprobando} aria-label={`Objetivo de ${fase.titulo}`}
                      value={Object.hasOwn(ediciones, fase.id) ? ediciones[fase.id] : fase.objetivo ?? ''}
                      oninput={e => ediciones = { ...ediciones, [fase.id]: e.currentTarget.value }}></textarea>
                  </label>
                {:else}<p class="seleccionable">{fase.objetivo}</p>{/if}
                {#if dependencias.length}
                  <p class="metadato seleccionable">Depende de {dependencias.map(id => informe?.fases.find(f => f.id === id)?.titulo ?? id).join(', ')}</p>
                {/if}
                <details use:plegable>
                  <summary>Ver contrato de la fase</summary>
                  <p class="seleccionable">{fase.detalle}</p>
                  <dl>
                    <dt>Pasos</dt>
                    <dd>{@render lista(fase.pasos)}</dd>
                    <dt>Criterios del auditor</dt>
                    <dd>{@render lista(fase.criterios)}</dd>
                    <dt>Archivos</dt>
                    <dd>{#each fase.archivos as archivo}<div><ValorCopiableInforme valor={archivo} tipo="ruta" /></div>{:else}Sin archivos registrados.{/each}</dd>
                    <dt>Pruebas previstas</dt>
                    <dd>
                      {@render lista(fase.pruebas)}
                      {#if fase.comando_pruebas}<ValorCopiableInforme valor={fase.comando_pruebas} tipo="comando" />{/if}
                    </dd>
                    {#if fase.ruta_captura}
                      <dt>Ruta de captura</dt><dd><ValorCopiableInforme valor={fase.ruta_captura} tipo="ruta" /></dd>
                    {/if}
                    {#if fase.endpoints?.length}
                      <dt>Rutas de API</dt><dd>{#each fase.endpoints as ruta}<div><ValorCopiableInforme valor={ruta} tipo="ruta" /></div>{/each}</dd>
                    {/if}
                  </dl>
                </details>
              </div>
            </div>
          {/each}
          {#if puedeAceptar}
            <footer>
              {#if plan.error && Object.values(seleccion).includes(true)}<p class="fallo seleccionable" role="status">{plan.error}</p>{/if}
              <button class="control-vista primaria-vista" use:relleno disabled={!!plan.error || aprobando} onclick={aprobar}>
                <EtiquetaRodante>{aprobando ? 'Guardando plan…' : 'Aceptar fases seleccionadas'}</EtiquetaRodante>
              </button>
              <p class="metadato">Cada fase pedirá tu aprobación antes de comenzar y pasará por el auditor.</p>
            </footer>
          {/if}
        </section>
      </div>
    {/if}
  {/if}

  {#if !inspector && !activo && importacion.estado !== 'aceptado'}
    <div class="analizar">
      <label>Agente para el análisis
        <select bind:value={agente} disabled={consultando || aprobando || !agentes.length}>
          {#each agentes as opcion (opcion.id)}<option value={opcion.id}>{opcion.nombre}</option>
          {:else}<option value="">{consultando ? 'Consultando agentes…' : 'Sin agente disponible'}</option>{/each}
        </select>
      </label>
      {#if !consultando && !agentes.length}
        <button class="control-vista" onclick={consultar}>Volver a consultar</button>
      {:else if puedeAceptar}
        <button class="control-vista" disabled={!agente || aprobando} onclick={analizar}>Volver a analizar</button>
      {:else}
        <button class="control-vista primaria-vista" use:relleno disabled={!agente || aprobando} onclick={analizar}>
          <EtiquetaRodante>{informe || importacion.estado === 'error' ? 'Volver a analizar' : 'Analizar repositorio'}</EtiquetaRodante>
        </button>
      {/if}
    </div>
  {/if}
  {#if error}<p class="fallo seleccionable" role="alert">{error}</p>{/if}
</section>

{#snippet tecnologias(stack: string[])}
  {#if stack.length}
    <ul class="fichas seleccionable" aria-label="Tecnologías">
      {#each stack as tecnologia}<li class="ficha seleccionable">{tecnologia}</li>{/each}
    </ul>
  {:else}<p>Sin tecnologías identificadas.</p>{/if}
{/snippet}

{#snippet lista(puntos?: string[])}
  {#if puntos?.length}
    <ul class="seleccionable">{#each puntos as punto}<li>{punto}</li>{/each}</ul>
  {:else}Sin datos registrados.{/if}
{/snippet}

<style>
  .informe { min-width:0; min-height:0; overflow:auto; font-size:13px; font-variant-numeric:tabular-nums; }
  header, .bloque, .analizar { padding:12px 16px; border-bottom:1px solid var(--linea); }
  header, .datos { background:var(--superficie); }
  .informe.inspector { border-top:1px solid var(--linea); }
  .inspector header, .inspector .bloque { padding:9px 14px; background:none; }
  .inspector button { margin-top:8px; }
  .analizar { display:flex; align-items:end; flex-wrap:wrap; gap:8px; }
  .analizar select { appearance:auto; -webkit-appearance:menulist; background-image:none; padding:2px 6px; font:inherit; }
  .analisis-activo, .barra-bloque, .cabecera-fase { display:flex; align-items:center; gap:8px; }
  .barra-bloque { justify-content:space-between; flex-wrap:wrap; }
  .analisis-activo p { margin:3px 0; }
  h2 { margin:0; font-size:16px; }
  .inspector h2 { font-size:13px; }
  h3 { margin:0; font-size:13px; }
  p { margin:5px 0 0; overflow-wrap:anywhere; white-space:pre-wrap; }
  .resumen { line-height:1.55; }
  .inspector .resumen { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:5; line-clamp:5; overflow:hidden; }
  .metadato, dt, code { font-size:12px; color:var(--txt2); }
  .fichas { list-style:none; display:flex; flex-wrap:wrap; gap:4px; margin:4px 0 0; padding:0; }
  .ficha { padding:1px 6px; border:1px solid var(--linea2); border-radius:4px; background:var(--panel); color:var(--txt2); font-size:11px; }
  .fase { margin-top:8px; border-top:1px solid var(--linea); }
  .resumen-severidad, .cabecera-hallazgo { display:flex; align-items:center; flex-wrap:wrap; gap:4px 8px; min-width:0; }
  .resumen-severidad { margin-top:8px; color:var(--txt2); }
  .pastilla { display:inline-block; padding:1px 7px; border:1px solid transparent; border-radius:var(--r-capsula); font-size:var(--f-sec); font-weight:600; color:var(--txt2); background:var(--panel-2); }
  .pastilla.critico { color:var(--error); background:var(--error-fondo); }
  .pastilla.medio { color:var(--atencion); background:var(--atencion-fondo); filter:hue-rotate(36deg); }
  .pastilla.leve { color:color-mix(in srgb, var(--traza-en-curso) 45%, var(--txt2)); background:color-mix(in srgb, currentColor 14%, transparent); }
  button.pastilla { cursor:pointer; min-height:24px; }
  button.pastilla:hover, button.pastilla[aria-pressed="true"] { border-color:currentColor; }
  button.pastilla[aria-pressed="true"] { text-decoration:underline; text-underline-offset:2px; }
  .aviso-critico { color:var(--error); font-weight:600; }
  .hallazgos { list-style:none; padding:0; margin:8px 0 0; border-top:1px solid var(--linea); }
  .hallazgos li { padding:7px 8px; overflow-wrap:anywhere; }
  .hallazgos li + li { border-top:1px solid var(--linea); }
  .cabecera-fase { min-height:30px; padding:3px 8px; background:var(--superficie); }
  .cabecera-fase .ficha { margin-inline-start:auto; }
  .cabecera-fase:hover { background:var(--hover); }
  .incluida .cabecera-fase { background:var(--sel); }
  .detalle-fase { padding:2px 8px 5px; }
  .objetivo, .analizar label { display:grid; gap:3px; margin-top:5px; }
  textarea { width:100%; min-width:0; resize:vertical; font:inherit; }
  dl { margin:6px 0; display:grid; grid-template-columns:minmax(90px, 24%) minmax(0, 1fr); gap:4px 8px; }
  dt { user-select:none; }
  dd { margin:0; overflow-wrap:anywhere; }
  dd ul { padding-inline-start:16px; margin:0; }
  .filtro { width:min(230px, 100%); }
  .fallo { color:var(--atn); }
  .informe > .fallo { margin:8px 16px; }
  details { margin:6px 0 0; }
  footer { padding-top:8px; }
</style>
