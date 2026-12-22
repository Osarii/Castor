<script module lang="ts">
  import { memoriaHoy } from '$lib/modulos/hoy/memoriaHoy';
  import type { PortadaHoy } from '$lib/servicios/planVivo';
  import type { FiltroTablero } from './tableroModelo';

  // Al cambiar de tarea la vista se vuelve a montar: conserva lo último que se vio de cada proyecto.
  const paginas = new Map<string, { pagina: number; filtro: FiltroTablero | null }>();
  const memorias = new Map<string, ReturnType<typeof memoriaHoy<PortadaHoy>>>();
  let ultimoFoco = '';
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import { cargarTareas, tareasUI } from '$lib/estado';
  import { nav } from '$lib/estado/navegacion.svelte';
  import type { PestanaTarea } from '$lib/estado/tareasModelo';
  import type { TareaVisible } from '$lib/estado/tareas.svelte';
  import BotonAccionHoy from '$lib/modulos/hoy/BotonAccionHoy.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { observarPortadaHoy } from '$lib/modulos/hoy/observarPortada.svelte';
  import { accionPendiente, notaCuota } from '$lib/modulos/hoy/portadaHoyModelo';
  import AjusteProximoIntento from '$lib/modulos/persistente/AjusteProximoIntento.svelte';
  import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import EvidenciaPortadaFase from '$lib/modulos/persistente/EvidenciaPortadaFase.svelte';
  import { fasePausadaAjustable } from '$lib/modulos/persistente/presentacionFaseModelo';
  import ReanudarProyecto from '$lib/modulos/persistente/ReanudarProyecto.svelte';
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import ReintentarFase from '$lib/modulos/persistente/ReintentarFase.svelte';
  import { falloTrazaLegible } from '$lib/modulos/persistente/textoHumanoModelo';
  import FocoFases from '$lib/modulos/tablero/FocoFases.svelte';
  import { candidatosTablero, estadoTareaTablero, faseEnJuego, ladosTarea, lineaTarea, resumenAlDia } from '$lib/modulos/tablero/fasesModelo';
  import { armarTablero } from '$lib/modulos/tablero/tableroModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { Proyecto } from '$lib/tipos';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { plegable } from '$lib/ui/transicion';
  import AvisoHuellaTarea from './AvisoHuellaTarea.svelte';
  import ResumenCierre from './cierre/ResumenCierre.svelte';
  import { ultimoIntegrado } from './cierre/recorridoModelo';
  import { usarCierre } from './cierre/usarCierre.svelte';
  import NotasProyecto from './NotasProyecto.svelte';
  import { estadoConCierre, loUltimo, textoFoco } from './portadaProyectoModelo';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import { contarTareas, filtrarTareas, filtrosTablero, paginaTablero } from './tableroModelo';
  import { decisionTarea } from './tareaInterior';

  let { proyecto, tareas, enfocada, repo = '', nuevaTarea, elegir, abrir }: {
    proyecto: Proyecto;
    tareas: TareaVisible[];
    /** Id de la tarea de la que habla la Portada. */
    enfocada: string | null;
    repo?: string;
    nuevaTarea: (criterio?: string) => void;
    elegir: (tarea: string) => void;
    abrir: (tarea: string, pestana: PestanaTarea, fase?: string, evidencia?: boolean) => void;
  } = $props();

  const memoria = untrack(() => {
    const guardada = memorias.get(proyecto.id) ?? memoriaHoy<PortadaHoy>();
    memorias.set(proyecto.id, guardada);
    return guardada;
  });
  const lecturas = observarPortadaHoy(() => candidatosTablero(tareas), () => tareas.map(t => `${t.id}:${t.firma}`).sort().join('\n'), () => tareasUI.cargado, memoria);
  const resumidos = $derived(new Map(lecturas.datos?.proyectos.map(p => [p.id, p])));
  const filas = $derived(new Map(armarTablero([proyecto], tareas, resumidos).grupos[0].filas.map(f => [f.tarea.id, f])));

  // Foco.
  const tarea = $derived(tareas.find(t => t.id === enfocada));
  const fila = $derived(enfocada ? filas.get(enfocada) : undefined);
  const lectura = $derived(enfocada ? resumidos.get(enfocada) : undefined);
  const terminada = $derived(ultimoIntegrado(tareas));
  const cierre = usarCierre(() => terminada?.id, () => proyecto.id);
  const cierreEnFoco = $derived(!!terminada && terminada.id === enfocada);
  const estadoMotor = $derived(fila ? estadoTareaTablero(fila, lectura) : 'en_espera');
  const resumen = $derived(resumenAlDia(estadoMotor, lectura));
  const estado = $derived(cierreEnFoco ? estadoConCierre(estadoMotor, cierre.datos) : estadoMotor);
  const cierreFallido = $derived(cierreEnFoco && cierre.datos?.estado === 'fallido');
  const fases = $derived(tarea?.objetivo.tareas ?? []);
  const indice = $derived(fila && faseEnJuego(fila.fases));
  const fase = $derived(indice === undefined ? undefined : fases[indice]);
  const faseAviso = $derived(resumen?.aviso?.fase || fase?.id);
  const pendiente = $derived(resumen && estado !== 'trabajando' && !cierreFallido ? accionPendiente(resumen) : undefined);
  const pausar = $derived(estado === 'trabajando' ? resumen?.acciones.find(a => a.accion === 'pausar') : undefined);
  const nota = $derived(pendiente && notaCuota(pendiente));
  const texto = $derived(textoFoco({ estado, total: fases.length, verificadas: fila?.verificadas ?? 0, indice, fase, resumen,
    tarea: tareas.length > 1 && tarea?.titulo !== proyecto.nombre ? tarea?.titulo : undefined, cierre: cierreEnFoco ? cierre.datos : undefined }));
  const recientes = $derived(loUltimo(fases, estado === 'trabajando' || estado === 'atencion' ? fase?.id : undefined));
  // Recuperar: lo que el motor permite además de la acción principal.
  const decision = $derived(tarea ? decisionTarea(tarea.objetivo) : null);
  const faseReintento = $derived(decision?.reintento.length ? fases.find(f => f.id === decision.id) : undefined);
  const botonesReintento = $derived(decision?.reintento.filter(b => !pendiente || !b.principal) ?? []);
  const faseAuditoria = $derived(tarea && !tarea.objetivo.cancelado ? faseConAuditoriaIncompleta(fases) : undefined);
  const pausado = $derived(!!tarea && tarea.objetivo.pausado && !tarea.objetivo.cancelado && !tarea.objetivo.vencido);
  const fasePausada = $derived(tarea && fases.find(f => fasePausadaAjustable(tarea.objetivo, f)));
  // La figura se arma una vez por proyecto, no en cada visita.
  const entra = untrack(() => ultimoFoco !== proyecto.id);
  $effect(() => { ultimoFoco = proyecto.id; });

  $effect(() => {
    if (nav.recorrido === proyecto.id && cierre.terminado) { cierre.abrirVisor(); nav.recorrido = null; }
  });

  // Otras tareas.
  const guardada = untrack(() => paginas.get(proyecto.id));
  let filtro = $state<FiltroTablero | null>(guardada?.filtro ?? null);
  let pagina = $state(guardada?.pagina ?? 0);
  const otras = $derived(tareas.filter(t => t.id !== enfocada));
  const conteos = $derived(contarTareas(otras));
  const filtros = $derived((Object.keys(filtrosTablero) as FiltroTablero[]).filter(f => conteos[f]));
  const vistas = $derived(paginaTablero(filtrarTareas(otras, filtro && conteos[filtro] ? filtro : null), pagina));
  $effect(() => { paginas.set(proyecto.id, { pagina: vistas.actual, filtro }); });
  $effect(() => { if (filtro && !conteos[filtro]) filtro = null; });
  const acciones = [
    { pestana: 'fases', texto: 'Revisar fases' }, { pestana: 'diff', texto: 'Ver cambios' }, { pestana: 'chat', texto: 'Abrir chat' },
  ] as const;
  const recuperables = (t: TareaVisible) => t.objetivo.tareas.filter(f => (f.estado === 'parcial' || f.estado === 'fallida') && f.checkpoint);

  let error = $state('');
  let ocupada = $state('');
  let confirmada = $state.raw<{ id: string; marca: MarcaConfirmacion }>();
  async function hacer(clave: string, accion: () => Promise<unknown>) {
    ocupada = clave;
    error = '';
    try { await accion(); await cargarTareas(true); return true; }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupada = ''; }
  }
  async function continuar(id: string) {
    if (await hacer(id, () => servicioObjetivos.continuar(id, true))) confirmada = { id, marca: marcarConfirmacion() };
  }
  function recuperar(id: string, faseId: string, reanudar: boolean) {
    if (!reanudar && !window.confirm('Se volverán a comprobar el checkpoint, HEAD y la auditoría de esta entrega sin iniciar agentes. ¿Recuperar última entrega?')) return;
    void hacer(`${id}:${faseId}`, () => reanudar ? servicioObjetivos.reanudarFase(id, faseId) : servicioObjetivos.recuperarUltima(id, faseId));
  }
</script>

<div class="portada-proyecto">
  {#if tarea && fila}
    {#key tarea.id}
      <div data-origen-tarea={tarea.id}>
        <FocoFases {fila} {estado} {entra} titulo="titulo-portada">
          {#if texto.sobre}<p class="proyecto" class:neutra={estado !== 'atencion'}>{texto.sobre}</p>{/if}
          <h2 id="titulo-portada" tabindex="-1">{texto.titulo}</h2>
          {#if texto.agente}<p class="agente">{texto.agente}</p>{/if}
          {#if texto.detalle}<p class="detalle seleccionable" aria-live={estado === 'trabajando' ? 'polite' : undefined}>{texto.detalle}</p>{/if}
          <div class="acciones-fases">
            {#if cierreFallido}
              <button type="button" class="boton-fases lleno" disabled={cierre.ocupado} onclick={() => cierre.actuar('rehacer')}>Volver a verificar</button>
              <button type="button" class="boton-fases suave" onclick={() => abrir(tarea.id, 'fases')}>Ver las fases</button>
            {:else if estado === 'trabajando'}
              <button type="button" class="boton-fases lleno" onclick={() => abrir(tarea.id, 'fases', fase?.id)}>Ver en vivo</button>
              {#if pausar}<BotonAccionHoy objetivo={tarea.id} accion={pausar} clase="boton-fases suave" />{/if}
            {:else if estado === 'terminado'}
              {#if cierreEnFoco && cierre.terminado}
                <button type="button" class="boton-fases lleno" onclick={cierre.abrirVisor}>Ver recorrido</button>
                {#if cierre.datos?.web}<button type="button" class="boton-fases suave" disabled={cierre.ocupado} onclick={() => cierre.abrirIntegrado()}>Abrir la app</button>{/if}
              {:else}<button type="button" class="boton-fases lleno" onclick={() => abrir(tarea.id, 'fases')}>Ver las fases</button>{/if}
            {:else}
              {#if pendiente}<BotonAccionHoy objetivo={tarea.id} accion={pendiente} clase="boton-fases lleno" describe={nota ? 'nota-portada' : undefined} />
              {:else if faseAuditoria}<ReauditarFase objetivo={tarea.id} fase={faseAuditoria} compacto />
              {:else if pausado && !faseReintento}<ReanudarProyecto objetivo={tarea.objetivo} />{/if}
              {#if estado === 'atencion'}
                <button type="button" class="boton-fases {pendiente || faseAuditoria || faseReintento || pausado ? 'suave' : 'lleno'}" onclick={() => abrir(tarea.id, 'fases', faseAviso)}>{pendiente ? 'Ver qué hizo' : 'Revisar la fase'}</button>
              {:else if fases.length}<button type="button" class="boton-fases suave" onclick={() => abrir(tarea.id, 'fases')}>Ver las fases</button>
              {:else}<button type="button" class="boton-fases suave" onclick={() => abrir(tarea.id, 'chat')}>Abrir chat</button>{/if}
            {/if}
          </div>
          {#if nota}<p id="nota-portada" class="nota">{nota}</p>{/if}
          {#if estado !== 'trabajando' && estado !== 'terminado'}
            {#if faseReintento}
              <div class="recuperar">{#key faseReintento.id}<ReintentarFase objetivo={tarea.objetivo} fase={faseReintento} botones={botonesReintento} />{/key}</div>
            {:else if fasePausada && (pausado || estado === 'atencion')}
              <div class="recuperar">{#key fasePausada.id}<AjusteProximoIntento objetivo={tarea.id} fase={fasePausada.id} />{/key}</div>
            {/if}
          {/if}
        </FocoFases>
      </div>
    {/key}
  {:else if tareasUI.cargado}
    <section class="sin-tareas">
      <FiguraProyecto lados={ladosTarea([])} tamano={210} />
      <h2>{tareasUI.error ? 'No se pudieron cargar las tareas' : 'Todavía no hay tareas'}</h2>
      <p>{tareasUI.error ? falloTrazaLegible(tareasUI.error) : 'Contale a Quimera qué querés construir y acá vas a ver cómo avanza.'}</p>
      {#if !tareasUI.error}<button type="button" class="control-vista primaria-vista" use:relleno onclick={() => nuevaTarea()}>Nueva tarea</button>{/if}
    </section>
  {/if}

  <div class="bajo-portada" class:sola={!tareas.length}>
    <div class="principal-portada">
      <PreparacionProyecto {repo} dependenciasLegadas={false} />
      {#if error}<p class="error" role="alert">{falloTrazaLegible(error)}</p>{/if}
      {#if terminada}<ResumenCierre id={terminada.id} {cierre} enFoco={cierreEnFoco} />{/if}
      {#if tarea && fases.length}
        <section aria-labelledby="titulo-ultimo">
          <header><h3 id="titulo-ultimo">Lo último</h3><button type="button" onclick={() => abrir(tarea.id, 'fases')}>{fases.length === 1 ? 'Ver la fase' : `Ver las ${fases.length} fases`}</button></header>
          {#each recientes as f (f.id)}
            <EvidenciaPortadaFase fase={f} tono={fila?.fases[fases.indexOf(f)] ?? 'pendiente'} proyecto={proyecto.id} abrir={() => abrir(tarea.id, 'fases', f.id, true)} />
          {:else}<p class="vacio-ultimo">Cuando termine una fase, su resultado va a aparecer acá.</p>{/each}
          <AvisoHuellaTarea {fases} abrir={f => abrir(tarea.id, 'fases', f)} />
        </section>
      {/if}
      {#if otras.length}
        <section aria-labelledby="titulo-otras">
          <header>
            <h3 id="titulo-otras">Otras tareas</h3>
            {#if filtros.length > 1}
              <div class="filtros" role="group" aria-label="Filtrar tareas por estado">
                {#each filtros as f (f)}
                  <button type="button" aria-pressed={filtro === f} onclick={() => { filtro = filtro === f ? null : f; pagina = 0; }}>{conteos[f]} {filtrosTablero[f][conteos[f] === 1 ? 0 : 1]}</button>
                {/each}
              </div>
            {/if}
          </header>
          <ul use:navegarFilas>
            {#each vistas.filas as t (t.id)}
              {@const f = filas.get(t.id)}
              {@const r = f && resumenAlDia(estadoTareaTablero(f, resumidos.get(t.id)), resumidos.get(t.id))}
              {@const linea = f && lineaTarea(estadoTareaTablero(f, resumidos.get(t.id)), f.fases, r)}
              <li data-origen-tarea={t.id} title={`Identificador ${t.id.slice(0, 8)}`}>
                <button type="button" class="tarea" data-fila onclick={() => elegir(t.id)}>
                  <FiguraProyecto lados={ladosTarea(f?.fases ?? [])} tamano={42} cambia />
                  <span><b>{t.titulo}</b><small data-tono={linea?.tono}>{linea?.texto}</small></span>
                </button>
                {#if confirmada?.id === t.id}{#key confirmada.marca}<Confirmacion marca={confirmada.marca} mensaje="Continuación confirmada" />{/key}{/if}
                <details class="popover-vista" use:plegable={{ popover: true }}>
                  <summary class="control-vista icono-vista" title="Acciones de la tarea" aria-label={`Acciones de ${t.titulo}`}><Icono nombre="ordenar" /></summary>
                  <div class="contenido-popover-vista">
                    {#each acciones as a (a.pestana)}<button type="button" class="control-vista" data-cierra-popover onclick={() => abrir(t.id, a.pestana)}>{a.texto}</button>{/each}
                    {#if t.objetivo.pausado && !t.objetivo.cancelado && !t.objetivo.vencido}
                      <button type="button" class="control-vista" disabled={!!ocupada} title="Inicia agentes y gasta cuota" onclick={() => void continuar(t.id)}>{ocupada === t.id ? 'Reanudando…' : 'Reanudar proyecto'}</button>
                    {/if}
                    {#each recuperables(t) as rec (rec.id)}
                      {@const texto = rec.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'}
                      <button type="button" class="control-vista" aria-label={`${texto} ${rec.criterio || rec.id}`} disabled={!!ocupada} onclick={() => recuperar(t.id, rec.id, rec.estado === 'fallida')}>{ocupada === `${t.id}:${rec.id}` ? 'Recuperando…' : texto}</button>
                    {/each}
                  </div>
                </details>
              </li>
            {/each}
          </ul>
          {#if vistas.cantidad > 1}
            <div class="paginas" role="group" aria-label="Páginas de tareas">
              <button type="button" class="control-vista" disabled={vistas.actual === 0} onclick={() => pagina = vistas.actual - 1}>Anterior</button>
              <span role="status">{vistas.actual + 1} de {vistas.cantidad}</span>
              <button type="button" class="control-vista" disabled={vistas.actual + 1 === vistas.cantidad} onclick={() => pagina = vistas.actual + 1}>Siguiente</button>
            </div>
          {/if}
        </section>
      {/if}
    </div>
    <NotasProyecto proyecto={proyecto.id} nuevaTarea={criterio => nuevaTarea(criterio)} />
  </div>
</div>

<style>
  .portada-proyecto { container:detalle / inline-size; min-width:0; color:var(--txt); }
  .neutra { color:var(--txt2) !important; }
  .recuperar { margin-top:14px; color:var(--txt2); font-size:14px; }
  .bajo-portada { display:grid; grid-template-columns:minmax(0, 1fr) minmax(230px, 330px); align-items:start; gap:28px clamp(32px, 5cqi, 64px); padding:10px clamp(24px, 5cqi, 64px) 40px 58px; }
  .sola { grid-template-columns:minmax(0, 560px); justify-content:center; padding-inline:24px; }
  .sola .principal-portada:not(:has(> *)) { display:none; }
  .principal-portada { display:grid; gap:28px; min-width:0; }
  section > header { display:flex; flex-wrap:wrap; align-items:baseline; justify-content:space-between; gap:4px 16px; margin-bottom:6px; }
  h3 { margin:0; color:var(--hoy-titulo); font-size:23px; font-weight:700; }
  header button { color:var(--txt2); font-size:14px; font-weight:600; }
  header button:is(:hover, [aria-pressed='true']) { color:var(--hoy-titulo); }
  .filtros { display:flex; flex-wrap:wrap; gap:4px; }
  .filtros button { padding:4px 11px; border-radius:15px; }
  .filtros [aria-pressed='true'] { background:var(--hoy-suave); }
  ul { margin:0 -12px; padding:0; list-style:none; }
  li { display:flex; align-items:center; gap:8px; padding-inline-end:10px; border-radius:12px; }
  li:is(:hover, :focus-within) { background:var(--hoy-fila); }
  .tarea { display:flex; flex:1; align-items:center; gap:14px; min-width:0; min-block-size:58px; padding:6px 12px; border-radius:12px; color:var(--txt); text-align:start; }
  .tarea span { min-width:0; }
  .tarea b { display:block; font-size:16px; font-weight:600; line-height:1.35; overflow-wrap:anywhere; }
  .tarea small { color:var(--txt2); font-size:14px; }
  small[data-tono='curso'] { color:var(--hoy-verde); }
  small[data-tono='atencion'] { color:var(--hoy-rojo-texto); }
  .paginas { display:flex; align-items:center; gap:10px; margin-top:12px; color:var(--txt2); font-size:14px; font-variant-numeric:tabular-nums; }
  :is(header button, .tarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  header button:focus-visible { outline-offset:3px; border-radius:4px; }
  .vacio-ultimo { margin:0; color:var(--txt2); }
  .error { margin:0; color:var(--hoy-rojo-texto); }
  .sin-tareas { display:grid; justify-items:center; align-content:center; min-block-size:clamp(340px, 60vh, 560px); padding:24px; text-align:center; }
  .sin-tareas h2 { margin:22px 0 0; color:var(--hoy-titulo); font-size:clamp(34px, 6cqi, 60px); font-weight:700; line-height:1.04; }
  .sin-tareas p { max-width:34em; margin:10px 0 22px; color:var(--txt2); font-size:17px; }
  @media (hover:hover) and (pointer:fine) {
    li > details:not([open]) { opacity:0; }
    li:is(:hover, :focus-within) > details { opacity:1; }
  }
  @container detalle (max-width:680px) { .bajo-portada { grid-template-columns:minmax(0, 1fr); } }
</style>
