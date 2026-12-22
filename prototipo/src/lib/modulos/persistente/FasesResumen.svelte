<script lang="ts">
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';

  import { falloTrazaLegible, registrosFase, textoHumano } from './textoHumanoModelo';
  import { mensajeDeTraza } from './trazaHumanaModelo';
  import { lenguajeLlano } from './hechosActividadModelo';
  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import { cambio, desplazarHacia, relleno, segmentado } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';

  import { aparecer } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { corridaParaDiagnostico, fasePausadaAjustable, presentarFase, trabajoFase } from './presentacionFaseModelo';
  import { sondear } from '$lib/util/sondeo';
  import { esBinario } from '../proyecto/diffModelo';
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { accionesMenuFase, menuEntidad } from '$lib/shell/menuEntidad';
  import { getContext, tick, untrack, type Snippet } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana } = usarNavegacion();
  import { adjuntarCapturaFase, leerFase, servicioObjetivos, type ObjetivoPersistente, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import PastillaAreaFase from './PastillaAreaFase.svelte';
  import EvidenciaVisibleFase from './EvidenciaVisibleFase.svelte';
  import { duracionCorrida, duracionLegible, esConflictoIntegracion, puedeIntegrarFase } from './faseModelo';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import AccionesFase from './AccionesFase.svelte';
  import ReintentarFase from './ReintentarFase.svelte';
  import AjusteProximoIntento from './AjusteProximoIntento.svelte';
  import ReanudarProyecto from './ReanudarProyecto.svelte';
  import type { EjecutarAccionFase, GestionFase, ResultadoAccion } from './accionesFaseModelo';
  import { alcanceTarea } from './alcance';
  import { faseAbiertaInicial, etiquetaAhorroRtk, nombreProveedor, resumirFases, textoProgreso } from './resumenFases';
  import { cargarTareas } from '$lib/estado/tareas.svelte';
  import { presentarCorridaViva, type CorridaViva } from './corridaVivaModelo';
  import { observarAgentes } from '../hoy/agentesActivos.svelte';
  import { navegarPestanas } from '$lib/ui/listaEscritorio';

  let { objetivo, avisos = [], ocupado = false, seguirNavegacion = false, gestion, ejecutarAccion, resultado, decisionCompartida, modos }: {
    objetivo: ObjetivoPersistente;
    avisos?: string[];
    ocupado?: boolean;
    seguirNavegacion?: boolean;
    gestion?: GestionFase;
    ejecutarAccion?: EjecutarAccionFase;
    decisionCompartida?: string;
    /** Selector de vistas que va sobre el plan. */
    modos?: Snippet;
    resultado?: ResultadoAccion & { fase: string };
  } = $props();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  const avisosUnicos = $derived([...new Set(avisos)]);
  let seccion: HTMLElement;
  let detalleFase = $state<HTMLElement>();
  let contenedorPanel = $state<HTMLElement>();
  let abierta = $state<string | null>(null);
  let vistas = $state<Record<string, VistaEvidenciaFase>>({});
  let diagnosticos = $state<Record<string, VistaEvidenciaFase['evidence']>>({});
  const diagnosticosSolicitados = new Set<string>();
  let errores = $state<Record<string, string>>({});
  let seleccion = $state<Record<string, string>>({});
  const paneles = ['Actividad', 'Cambios', 'Consigna', 'Uso', 'Evidencia'] as const;
  const invocacionesProyecto = $derived(objetivo.tareas.flatMap(t => t.uso_intentos ?? [])
    .reduce((total, uso) => total + invocacionesObservadas(uso), 0));
  function invocacionesObservadas(uso: NonNullable<ObjetivoPersistente['tareas'][number]['uso_intentos']>[number]) {
    return Object.values(uso.uso_observado?.invocaciones_por_proveedor ?? {}).reduce((total, cantidad) => total + cantidad, 0);
  }
  let panel = $state<(typeof paneles)[number]>('Actividad');
  let pestanaEnfocada = $state<(typeof paneles)[number]>();
  const panelId = $props.id();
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
  // Una fase «en curso» solo trabaja si el motor tiene un trabajador vivo para el objetivo.
  let trabajando = $state<boolean | null>(null);
  const hayEnCurso = $derived(objetivo.tareas.some(t => t.estado === 'en_curso'));
  const compartidas = getContext<ReturnType<typeof observarAgentes> | undefined>('quimera:corridas');
  const locales = observarAgentes(() => compartidas || !visible() ? [] : objetivo.tareas.flatMap(t =>
    t.estado === 'en_curso' && t.mision ? [t.mision] : []));
  const corridas = compartidas ?? locales;
  let ahora = $state(Date.now());
  $effect(() => {
    if (visible() && hayEnCurso) return sondear(() => { ahora = Date.now(); }, 1000);
  });
  $effect(() => {
    const id = objetivo.id;
    trabajando = null;
    if (!visible() || !hayEnCurso) return;
    let vigente = true;
    const detener = sondear(async () => {
      const activo = await servicioObjetivos.trabajando(id);
      if (vigente) trabajando = activo;
    }, 3000);
    return () => { vigente = false; detener(); };
  });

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

  $effect(() => {
    if (!visible() || !abierta) return;
    const fase = objetivo.tareas.find(f => f.id === abierta);
    if (fase?.estado !== 'en_curso' || !fase.mision) return;
    const id = fase.mision;
    const reloj = setInterval(() => { if (vistas[id]?.evidence.status !== 'RUNNING' && vistas[id]) return; void cargar(id); }, 3500);
    return () => clearInterval(reloj);
  });

  $effect(() => {
    if (!visible()) return;
    const projectId = proyecto;
    for (const tarea of objetivo.tareas) {
      const id = corridaParaDiagnostico(tarea);
      if (!id || diagnosticosSolicitados.has(id)) continue;
      diagnosticosSolicitados.add(id);
      void leerFase(id, projectId, false).then(({ evidence }) => { diagnosticos[id] = evidence; }).catch(() => {});
    }
  });

  function enfocarFase(id: string) {
    const cabecera = Array.from(seccion?.querySelectorAll<HTMLElement>('[data-fase-id]') ?? [])
      .find(elemento => elemento.dataset.faseId === id);
    cabecera?.focus({ preventScroll: true });
    desplazarHacia(cabecera, { bloque: 'nearest', margen: 14, dur: .28 });
  }

  async function mostrarFase(id: string) {
    abrir(id);
    await tick();
    if (!visible()) return;
    enfocarFase(id);
    mostrarTitulo();
  }

  /** Al cambiar de fase desde un detalle ya recorrido, vuelve a verse desde su título. */
  function mostrarTitulo() {
    const contenedor = detalleFase?.closest('.desplazable-vista');
    if (detalleFase && contenedor && detalleFase.getBoundingClientRect().top < contenedor.getBoundingClientRect().top) desplazarHacia(detalleFase, { bloque: 'start', margen: 24, dur: .28 });
  }

  async function elegir(id: string) {
    abrir(id);
    await tick();
    mostrarTitulo();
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

  async function revisarIntegracion(fase?: string) {
    if (fase && fase !== abierta) abrir(fase);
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
      : { vars: { y: 4, opacidad: 0 }, dur: .15 });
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
    const pedido = leerFase(id, proyecto, true)
      .then(vista => {
        if (JSON.stringify(vistas[id]) !== JSON.stringify(vista)) vistas[id] = vista;
        delete errores[id];
      })
      .catch(error => { errores[id] = String(error); })
      .finally(() => { cargas.delete(id); });
    cargas.set(id, pedido);
    return pedido;
  }

  const faseInspector = $derived(objetivo.tareas.find(f => f.id === abierta));
  const misionInspector = $derived(corridaSolicitada ?? faseInspector?.mision ?? faseInspector?.historial_misiones?.at(-1));
  const idFaseInspector = $derived(faseInspector?.id ?? '');
  const evidenciaInspector = $derived(misionInspector ? vistas[misionInspector]?.evidence : undefined);
  const inspectorVigente = $derived(visible() && seguirNavegacion && objetivo.id === nav.tarea && nav.pestana === 'fases');
  $effect(() => {
    if (!inspectorVigente) return;
    return () => { interfaz.fase = ''; interfaz.evidencia = undefined; };
  });
  $effect(() => { if (inspectorVigente) interfaz.fase = idFaseInspector; });
  $effect(() => { if (inspectorVigente) interfaz.evidencia = evidenciaInspector; });

  function contextoFase(evento: MouseEvent, id: string, error?: string) {
    // Las acciones de una fase solo están en pantalla cuando es la elegida.
    const acciones = id === abierta && detalleFase ? accionesMenuFase(detalleFase) : [];
    if (evento.currentTarget instanceof HTMLElement && evento.currentTarget.dataset.admiteAjuste === 'true') acciones.push({
      id: 'fase-ajustar', text: 'Pedir ajuste…', action: () => {
        interfaz.ajuste = { tarea: objetivo.id, fase: objetivo.tareas.findIndex(f => f.id === id) + 1 };
        irPestana('chat');
      },
    });
    void menuEntidad(evento, { tipo: 'fase', abrir: () => void mostrarFase(id), error: error ? falloTrazaLegible(error) : undefined, acciones });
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
  /** Todo lo que se dice de una fase, en la lista y en su detalle. */
  function leerDatos(tarea: ObjetivoPersistente['tareas'][number], i: number) {
    const fase = resumen.fases[i];
    const ids = [...new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter((id): id is string => !!id))];
    const aviso = resultado?.fase === tarea.id ? resultado : resultadoLocal?.fase === tarea.id ? resultadoLocal : undefined;
    const id = corridaSolicitada && ids.includes(corridaSolicitada) ? corridaSolicitada : tarea.mision ?? ids.at(-1);
    const vista = id ? vistas[id] : undefined;
    const ultima = tarea.mision ?? ids.at(-1);
    const evidencia = ultima ? vistas[ultima]?.evidence : undefined;
    const uso = ultima ? tarea.uso_intentos?.find(uso => uso.mision === ultima) : tarea.uso_intentos?.at(-1);
    const agente = uso?.agente ?? evidencia?.receipts.find(recibo => ['implementador', 'implementer', 'ejecutor'].includes(recibo.role))?.agent;
    const ahorroRtk = etiquetaAhorroRtk(uso?.uso_observado?.rtk_tokens_ahorrados);
    const duracion = (evidencia && duracionCorrida(evidencia)) ?? uso?.uso_observado?.duracion_ms;
    const evidenciaDiagnostico = evidencia && evidencia.status !== 'RUNNING' ? evidencia : ultima ? diagnosticos[ultima] : evidencia;
    const decision = presentarFase(objetivo, tarea, !!gestion, evidenciaDiagnostico ?? evidencia);
    const corrida = tarea.estado === 'en_curso' && tarea.mision ? corridas.corridas.get(tarea.mision) : undefined;
    const pasoVivo = corrida?.paso_vivo;
    const estadoTrabajo = trabajoFase(tarea.estado, pasoVivo ? true : trabajando);
    const viendoTraza = abierta === tarea.id && panel === 'Actividad' && !!id;
    const resumenVisible = viendoTraza && !decision.reintento.length && !decision.porIntegrar && !tarea.integrada_en && !tarea.espera_cuota ? mensajeDeTraza(decision.resumen)
      || (tarea.motivo && ['fallida', 'fallida_auditoria', 'bloqueada'].includes(tarea.estado) ? falloTrazaLegible(tarea.motivo) : '')
      : decision.resumen;
    const estado = estadoTrabajo?.estado ?? decision.estado;
    const color = colorEstado(estadoTrabajo ? 'interrumpida' : decision.estado === 'Detenida' ? 'detenida' : decision.esperaDecision ? 'esperando_aprobacion' : tarea.estado);
    return { tarea, i, fase, ids, aviso, id, vista, ultima, evidencia, agente, ahorroRtk, duracion, decision, corrida, estadoTrabajo, viendoTraza, resumenVisible, estado, color };
  }
  const datosFases = $derived(objetivo.tareas.map(leerDatos));
  const elegida = $derived(datosFases.find(d => d.tarea.id === abierta));
</script>

{#snippet pasoEnVivo(corrida: CorridaViva | undefined, anunciar: boolean)}
  {@const paso = presentarCorridaViva(corrida, ahora)}
  <p class="resultado-humano seleccionable">
    <span aria-live={anunciar ? 'polite' : 'off'}>{paso.mensaje}</span>{#if paso.tiempo} · <span class="cifra-viva">{paso.tiempo}</span>{/if}
  </p>
  {#if paso.silencio}<p class="silencio-vivo"><span aria-live={anunciar ? 'polite' : 'off'}>Sin actividad desde hace</span> <span class="cifra-viva">{paso.silencio}</span></p>{/if}
{/snippet}

<section bind:this={seccion} class="fases" aria-label="Plan de fases" data-fase-entidad use:entrar>
  <div class="columna-plan">
    {@render modos?.()}
    <header class="resumen-fases">
      <h3>Plan de fases</h3>
      <span>{textoProgreso(resumen, objetivo.tareas.length).join(' · ')}</span>
      <ReanudarProyecto {objetivo} deshabilitado={ocupado || ejecutando} />
    </header>
    <ol class="lista-fases" role="list">
      {#each objetivo.tareas as tarea, i (tarea.id)}
        {@const dato = datosFases[i]}
        <li style:--estado={dato.color} data-lista={tarea.estado === 'verificada'} data-pendiente={tarea.estado === 'pendiente'}>
          <button type="button" class="fase" data-fase-id={tarea.id} data-admite-ajuste={seguirNavegacion && !objetivo.cancelado && !objetivo.vencido && tarea.estado !== 'descartada'}
            aria-current={abierta === tarea.id ? 'true' : undefined} onkeydown={moverFase}
            oncontextmenu={e => contextoFase(e, tarea.id, tarea.motivo || undefined)} onclick={() => void elegir(tarea.id)}>
            <i class="rombo" aria-hidden="true"></i>
            <span><span class="solo-lector">Fase {i + 1}. </span>{dato.decision.titulo}<small>{dato.estado}{#if puedeIntegrarFase(tarea)} · Por integrar{/if}</small></span>
          </button>
        </li>
      {/each}
    </ol>
  </div>

  {#if elegida}
    {#key elegida.tarea.id}
      {@const { tarea, i, fase, ids, aviso, id, vista, ultima, evidencia, agente, ahorroRtk, duracion, decision, corrida, estadoTrabajo, viendoTraza, resumenVisible } = elegida}
      <article class="detalle" bind:this={detalleFase} aria-labelledby={`${panelId}-titulo`} style:--estado={elegida.color} use:entrar>
        <header class="cabecera">
          <h2 id={`${panelId}-titulo`}>{decision.titulo}</h2>
          <div class="datos-fase">
            <strong class="numero">Fase {i + 1}</strong>
            <span use:cambio={{ valor: elegida.estado }}><PastillaEstado estado={elegida.estado} /></span>
            {#if puedeIntegrarFase(tarea)}<PastillaEstado estado="Por integrar" />{/if}
            <PastillaAreaFase area={tarea.plan_fase?.area} />
            {#if agente || tarea.agentes?.length}<span>{agente ? nombreProveedor(agente) : fase.proveedores}</span>{/if}
            {#if duracion != null}<span>{duracionLegible(duracion)}</span>{/if}
            {#if ahorroRtk}<span>{ahorroRtk}</span>{/if}
          </div>
          {#if tarea.plan_fase?.motivo_fase_unica}<p class="resultado-humano">{lenguajeLlano(tarea.plan_fase.motivo_fase_unica)}</p>{/if}
          {#if !viendoTraza && evidencia?.extra?.arranque_fase}<p class="resultado-humano"><strong>Resumen de arranque</strong> {lenguajeLlano(evidencia.extra.arranque_fase)}</p>{/if}
          {#if estadoTrabajo}<p class="resultado-humano seleccionable" role="status">{estadoTrabajo.resumen}</p>
            {#if gestion}
              <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado || ejecutando}
                onclick={() => { abrir(tarea.id); void ejecutar(tarea.id, () => servicioObjetivos.reanudarFase(objetivo.id, tarea.id), 'Fase en cola para reanudar.'); }}><EtiquetaRodante>Reanudar fase</EtiquetaRodante></button>
            {/if}
          {:else if tarea.estado === 'en_curso' && tarea.mision && !viendoTraza}
            {@render pasoEnVivo(corrida, true)}
          {:else if decision.porQue}<p class="resultado-humano seleccionable" aria-live="polite">{lenguajeLlano(decision.porQue)}</p>
          {:else if resumenVisible}<p class="resultado-humano seleccionable" aria-live="polite">{lenguajeLlano(resumenVisible)}</p>{/if}
          {#if tarea.destrabador?.diagnostico}
            <p class="resultado-humano seleccionable" role="status"><strong>{tarea.destrabador.aplicadas ? 'Lo destrabó Quimera' : 'Destrabador'}</strong> {tarea.destrabador.diagnostico}</p>
            {#if tarea.destrabador.aviso}<p class="resultado-humano">{tarea.destrabador.aviso}</p>{/if}
          {/if}
        </header>
        <AccionesFase {objetivo} {tarea} {gestion} {decision} ocupado={ocupado || ejecutando}
          enRevision={panel === 'Evidencia' && !!vistaVeredicto && !errorRevision}
          ejecutarAccion={(fn, mensaje) => void ejecutar(tarea.id, fn, mensaje)} resultado={aviso}
          alVerCambios={verCambios} alActualizar={() => tarea.mision ? cargar(tarea.mision, true) : undefined}
          alErrorAuditoria={(error) => errorAuditoria[tarea.id] = error}
          alRevisarIntegracion={revisarIntegracion} />
        {#if decision.reintento.length}
          <ReintentarFase {objetivo} fase={tarea} botones={decision.reintento} deshabilitado={ocupado || ejecutando} />
        {:else if fasePausadaAjustable(objetivo, tarea)}
          <AjusteProximoIntento objetivo={objetivo.id} fase={tarea.id} deshabilitado={ocupado || ejecutando} />
        {/if}
        <div class="barra-panel">
          <div class="paneles" use:segmentado={{ valor: panel, rapido: true, subrayado: true }} use:navegarPestanas
            role="tablist" aria-label={`Contenido de la fase ${i + 1}`}
            onfocusout={e => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) pestanaEnfocada = undefined; }}>
            {#each paneles as nombre (nombre)}
              <button type="button" role="tab" data-fila id={`${panelId}-${nombre}`} aria-controls={panelId}
                aria-selected={panel === nombre} tabindex={(pestanaEnfocada ?? panel) === nombre ? 0 : -1}
                onfocus={() => pestanaEnfocada = nombre} onclick={() => { panel = nombre; }}>{nombre}</button>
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
        <div class="panel-fase" role="tabpanel" id={panelId} aria-labelledby={`${panelId}-${panel}`} bind:this={contenedorPanel} tabindex="-1">
          {#if panel === 'Actividad'}
            {#if id}
              {#key id}<ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso' && tarea.mision === id}
                resultado={id !== ultima ? undefined : tarea.estado === 'verificada' ? 'Terminada'
                  : ['fallida', 'fallida_auditoria', 'bloqueada'].includes(tarea.estado) ? 'Con error' : undefined}
                motivo={id === ultima
                  ? vista?.evidence.extra?.failed_test_output || vista?.evidence.error || tarea.motivo
                  : vista?.evidence.extra?.failed_test_output || vista?.evidence.error}
                ocultarResumen={id === ultima && decision.detenidaPorFallo}
                modo={panel} evidencia={vista?.evidence} />{/key}
            {:else}
              <EstadoVacio titulo={tarea.estado === 'en_curso' ? 'Esperando que el motor asigne una corrida…' : 'Todavía no hay actividad registrada'} icono="onda" />
            {/if}
          {:else if panel === 'Consigna'}
            <p class="consigna-completa">{tarea.criterio || 'Sin consigna registrada'}</p>
            <p>Proveedores registrados: {fase.proveedores} · {fase.cuenta}</p>
            <p>Escritura: {alcanceTarea(tarea)}</p>
            {#if tarea.depende_de?.length}<p>Depende de: {tarea.depende_de.map(id => { const indice = objetivo.tareas.findIndex(fase => fase.id === id); return indice >= 0 ? `Fase ${indice + 1}` : 'Fase no disponible'; }).join(', ')}</p>{/if}
            {#if tarea.archivos_aceptacion?.length}<p>Aceptación: {tarea.archivos_aceptacion.join(', ')}</p>{/if}
            {#if tarea.prueba_aceptacion}<p>Prueba de aceptación: <code>{tarea.prueba_aceptacion}</code></p>{/if}
            {#if tarea.candidato_reversion}
              <p>Reversión preparada: <code>{tarea.candidato_reversion.commit}</code> · <code>{tarea.candidato_reversion.referencia}</code></p>
            {/if}
          {:else if panel === 'Uso'}
            <p>Invocaciones usadas en el proyecto: <strong>{invocacionesProyecto}{objetivo.politica.max_invocaciones != null ? ` de ${objetivo.politica.max_invocaciones}` : ''}</strong></p>
            <p>Intentos usados: {tarea.intentos_agente} de {objetivo.politica.intentos_por_agente} para este agente · {tarea.intentos} de {objetivo.politica.intentos_totales} en total</p>
            {#if tarea.uso_intentos?.length}
              <ul>{#each tarea.uso_intentos as uso (uso.mision)}
                <li>{uso.agente} · {uso.uso_observado ? `${invocacionesObservadas(uso)} invocaciones usadas` : `${uso.reservadas} invocaciones reservadas`}
                  {#if uso.uso_observado?.duracion_ms != null} · {duracionLegible(uso.uso_observado.duracion_ms)}{/if}
                  {#if etiquetaAhorroRtk(uso.uso_observado?.rtk_tokens_ahorrados)} · {etiquetaAhorroRtk(uso.uso_observado?.rtk_tokens_ahorrados)}{/if}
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
            {@const activa = tarea.estado === 'en_curso' && tarea.mision === id}
            {@const diagnosticos = registrosFase(activa ? null : tarea.motivo, aviso?.error ? aviso.texto : null, errorAuditoria[tarea.id])}
            {@const esperaEvidencia = activa && id && errores[id]?.includes('os error 2')}
            {#each avisosUnicos as aviso (aviso)}<p class="aviso-captura" role="status">{aviso}</p>{/each}
            {#if decision.porIntegrar && vistaVeredicto}
              {#await vistaVeredicto}<p role="status">Abriendo revisión…</p>
              {:then vista}
                <vista.default objetivo={objetivo.id} tarea={tarea.id} ocupado={ocupado || ejecutando}
                  ejecutarAccion={(fn, mensaje) => void ejecutar(tarea.id, fn, mensaje)}
                  cerrar={() => { vistaVeredicto = null; enfocarFase(tarea.id); }} />
              {:catch}<p role="alert">No se pudo abrir la revisión. Pulsa «Revisar integración» para reintentar.</p>{/await}
            {/if}
            {#if diagnosticos.length}
              <h4>Diagnóstico registrado de la fase</h4>
              {#each diagnosticos as diagnostico (diagnostico)}<p>{textoHumano(diagnostico).mensaje}</p>{/each}
            {/if}
            {#if id}
              {#if esperaEvidencia}
                <p role="status">La evidencia se guarda cuando termina la corrida.</p>
              {:else if errores[id]}
                <p role="status">{errores[id].includes('os error 2') ? 'No hay evidencia disponible para esta corrida.' : textoHumano(errores[id]).mensaje}</p>
                <button type="button" class="control-vista" onclick={() => void cargar(id)}>Reintentar</button>
              {/if}
              {#if vista}
                <p><strong>Veredicto registrado</strong> · {textoHumano(vista.evidence.audit_verdict).mensaje || 'Sin veredicto'}</p>
                <EvidenciaVisibleFase {vista} arranque={false} />
                {#if !tarea.plan_fase && !vista.before && !vista.after}<p>Esta fase no tiene capturas vinculadas.</p>{/if}
                {#if !tarea.plan_fase && vista.captures.length}
                  <div class="capturar"><label>Captura de Diseño <select aria-label={`Captura para fase ${i + 1}`} bind:value={seleccion[id]}><option value="">Elegir captura</option>{#each vista.captures as c}<option value={c.id}>{c.comment || c.original.title}</option>{/each}</select></label>
                    <button type="button" class="control-vista" disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'antes')}>Adjuntar como antes</button>
                    <button type="button" class="control-vista" disabled={!seleccion[id]} onclick={() => void adjuntar(id, 'despues')}>Adjuntar como después</button>
                  </div>
                {:else if !tarea.plan_fase}<button type="button" class="control-vista" onclick={() => irPestana('diseno')}>Tomar captura en Diseño</button>{/if}
              {:else if !errores[id]}<p role="status">Cargando evidencia…</p>{/if}
              {#key id}<ActividadEnVivo mision={id} activa={tarea.estado === 'en_curso' && tarea.mision === id} modo={panel} evidencia={vista?.evidence}
 />{/key}
            {:else if !tarea.motivo}<p>Esta fase todavía no tiene evidencia registrada.</p>{/if}
          {/if}
        </div>
      </article>
    {/key}
  {/if}
</section>

<style>
  .fases { display:grid; grid-template-columns:minmax(230px, 368fr) minmax(0, 720fr); align-items:start; gap:clamp(24px, 3.4cqi, 44px); min-width:0; color:var(--txt); overflow-wrap:anywhere; }
  .columna-plan { position:sticky; top:0; min-width:0; margin-inline-start:-14px; padding-inline-start:14px; max-block-size:calc(100dvh - 176px); overflow:auto; scrollbar-width:none; }
  .resumen-fases { display:flex; flex-wrap:wrap; align-items:baseline; gap:4px 12px; margin-bottom:8px; color:var(--txt2); font-size:14px; }
  .resumen-fases h3 { margin:0; color:var(--hoy-titulo); font-size:23px; font-weight:700; }
  .lista-fases { margin:0 0 0 -6px; padding:0; list-style:none; }
  li { position:relative; }
  .fase { display:grid; grid-template-columns:22px minmax(0, 1fr); gap:12px; inline-size:100%; padding:9px 12px 9px 6px; border-radius:12px; color:var(--txt); font-size:16px; line-height:1.35; text-align:start; }
  .fase:hover { background:var(--hoy-fila); }
  .fase[aria-current='true'] { background:var(--hoy-suave); color:var(--hoy-titulo); font-weight:600; }
  .fase small { display:block; color:var(--txt2); font-size:14px; font-weight:500; }
  /* Los rombos usan los cuatro colores de la figura. */
  li { --ok:var(--figura-lista); --traza-en-curso:var(--figura-curso); --atn:var(--figura-atencion); --rojo:var(--figura-atencion); }
  li[data-pendiente='true'] .rombo { background:var(--figura-pendiente); }
  .rombo { justify-self:center; inline-size:13px; block-size:13px; margin-top:4px; border-radius:2.5px; background:var(--estado); transform:rotate(45deg); }
  /* El camino entre fases queda lleno hasta donde ya se verificó. */
  li:not(:last-child)::after { content:''; position:absolute; z-index:1; inset-inline-start:16px; inset-block:31px -8px; inline-size:2px; background:var(--figura-pendiente); pointer-events:none; }
  li[data-lista='true']::after { background:var(--estado); }
  .solo-lector { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); }
  .detalle { display:grid; gap:14px; min-width:0; font-size:15px; user-select:text; }
  .cabecera { display:grid; gap:10px; }
  h2 { max-width:20em; margin:0; color:var(--hoy-titulo); font-size:clamp(30px, 4.2cqi, 40px); font-weight:700; line-height:1.06; letter-spacing:-.01em; text-wrap:balance; }
  .datos-fase { display:flex; flex-wrap:wrap; align-items:baseline; gap:6px 14px; color:var(--txt2); font-size:14px; font-variant-numeric:tabular-nums; }
  .numero { color:var(--txt2); font-weight:600; }
  .resultado-humano { max-width:66ch; margin:0; line-height:1.45; }
  .silencio-vivo { margin:0; color:var(--atn); font-size:14px; }
  .cifra-viva { font-variant-numeric:tabular-nums; }
  .aviso-captura { margin:4px 0; color:var(--atn); font-size:14px; }
  .barra-panel { display:flex; align-items:center; flex-wrap:wrap; justify-content:space-between; gap:8px; margin-top:8px; }
  .paneles { position:relative; display:flex; flex-wrap:wrap; gap:4px 22px; max-width:100%; }
  .paneles button { min-height:34px; padding:0; border:0; background:none; color:var(--txt2); font-size:15px; font-weight:600; white-space:nowrap; cursor:default; }
  .paneles button:is(:hover, [aria-selected='true']) { color:var(--hoy-titulo); }
  .paneles button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; border-radius:4px; }
  .panel-fase { min-width:0; contain:layout style; outline:none; }
  .panel-fase :global(:is(p, li)) { max-width:75ch; }
  .panel-fase :global(p) { margin:0 0 8px; font-size:15px; line-height:1.5; }
  .panel-fase :global(h4) { margin:0 0 8px; color:var(--hoy-titulo); font-family:var(--sans); font-size:16px; font-weight:600; letter-spacing:0; }
  .panel-fase :global(h4:not(:first-child)) { margin-top:18px; }
  .panel-fase ul { margin:0; padding:0; list-style:none; }
  .panel-fase li { padding-block:4px; }
  .intento, .archivo { display:flex; flex-wrap:wrap; gap:6px 8px; align-items:center; min-width:0; color:var(--txt2); font-size:14px; }
  .archivo { margin:10px 0; }
  select { max-width:100%; min-width:0; min-height:32px; padding-inline:8px; border:0; border-radius:9px; color:var(--txt); background:var(--hoy-fila); }
  .consigna-completa { white-space:pre-wrap; line-height:1.55; }
  .capturar { display:flex; flex-wrap:wrap; gap:8px; align-items:end; margin:12px 0; }
  .capturar label { display:grid; gap:4px; min-width:0; max-width:100%; }
  .sumas { color:var(--txt2); font-variant-numeric:tabular-nums; }
  pre { overflow:auto; overscroll-behavior:contain; contain:content; max-height:28rem; margin:6px 0; padding:12px 14px; border-radius:12px; background:var(--hoy-fila); font-size:13px; line-height:1.5; }
  .fase:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  :is(select, pre):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  @media (any-pointer:coarse) { .paneles button, button.fase { min-height:44px; } }
  @container objetivos (max-width:640px) {
    .fases { grid-template-columns:minmax(0, 1fr); }
    .columna-plan { position:static; max-block-size:none; }
  }
</style>
