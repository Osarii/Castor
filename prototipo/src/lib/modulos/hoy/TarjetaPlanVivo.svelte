<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { TareaVisible } from '$lib/estado';
  import type { MensajeBot } from '$lib/modulos/asistente/conversacionModelo';
  import { estadoAvisoSesion } from '$lib/modulos/asistente/compositor/compositorModelo';
  import CajaPreguntaIA from '$lib/modulos/asistente/compositor/CajaPreguntaIA.svelte';
  import type { crearEstadoProveedorConversar } from '$lib/modulos/asistente/compositor/proveedorConversar.svelte';
  import MensajeHilo from '$lib/modulos/asistente/hilo/MensajeHilo.svelte';
  import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
  import { AcumuladorTraza, type SpanTraza } from '$lib/modulos/persistente/trazaModelo';
  import { preguntarFaseEnCurso, type AvanceFaseActiva } from '$lib/servicios/planVivo';
  import { actividadCorrida } from '$lib/servicios/vistaFases';
  import Icono from '$lib/ui/Icono.svelte';
  import { anilloProgreso, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import TrazaAgente from '$lib/ui/TrazaAgente.svelte';
  import { sondear } from '$lib/util/sondeo';
  import { claveFilaHoy, type FilaHoy } from './colaHoyModelo';
  import { esAvanceDemo } from './planVivoDemoModelo';
  import { nombreAgenteFase, nombreRevisorFase, progresoPlanVivo } from './planVivoHoyModelo';

  const RADIO = 23;
  const CIRCUNFERENCIA = 2 * Math.PI * RADIO;
  const NOTA_PRIVACIDAD_FASE = 'Al enviar, el proveedor elegido en Conversar recibe tu pregunta y el resumen de solo lectura de esta fase, sin detener al agente constructor.';

  let {
    tarea,
    fase,
    indice,
    total,
    fila,
    avance,
    tiempo,
    modelo,
    abierta = true,
    supuestosRevisados = false,
    proveedorIA,
    alAlternar,
    alAbrirFase,
    alMenu,
    alRevisarSupuestos,
  }: {
    tarea: TareaVisible;
    fase: TareaObjetivo;
    indice: number;
    total: number;
    fila: FilaHoy;
    avance?: AvanceFaseActiva;
    tiempo?: string;
    modelo?: string;
    abierta?: boolean;
    supuestosRevisados?: boolean;
    proveedorIA: ReturnType<typeof crearEstadoProveedorConversar>;
    alAlternar: () => void;
    alAbrirFase: (evento: MouseEvent) => void;
    alMenu: (evento: MouseEvent) => void;
    alRevisarSupuestos: () => void;
  } = $props();

  const clave = $derived(`${tarea.id}:${fase.id}`);
  const enDemo = $derived(
    typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__ ? esAvanceDemo(avance) : false,
  );
  const proveedorEfectivo = $derived(proveedorIA.proveedor || (enDemo ? ('claude' as const) : ''));
  const proveedoresEfectivos = $derived(
    proveedorIA.proveedores.length ? proveedorIA.proveedores : enDemo ? (['claude'] as const) : proveedorIA.proveedores,
  );
  const constructorNombre = $derived(nombreAgenteFase(fase, avance));
  const revisorNombre = $derived(nombreRevisorFase(fase, avance));
  const tituloFase = $derived(avance?.fase_titulo || fase.plan_fase?.titulo || fase.criterio || `Fase ${indice + 1}`);
  const pasosPlan = $derived.by(() => {
    if (avance?.avance.pasos.length) return avance.avance.pasos;
    return (fase.plan_fase?.pasos ?? []).map((texto, idx) => ({
      indice: idx,
      texto,
      estado: 'pendiente' as const,
      evidencia: [],
    }));
  });
  const progreso = $derived(progresoPlanVivo(avance?.avance, 35));
  const fraseAhora = $derived(avance?.ahora.frase || 'Preparando el trabajo de la fase.');
  const ultimosEventos = $derived(avance?.ahora.ultimos_eventos ?? []);
  const supuestos = $derived(avance?.avance.supuestos ?? []);

  let verSupuestos = $state(false);
  let verTraza = $state(false);
  let spansTraza = $state.raw<SpanTraza[]>([]);
  let pregunta = $state('');
  let campo = $state<HTMLTextAreaElement>();
  let vozOcupada = $state(false);
  let consultando = $state(false);
  let consultaId = '';
  let errorPregunta = $state('');
  let mensajes = $state.raw<MensajeBot[]>([]);
  let nuevoMsgId = $state('');

  const avisoSesion = $derived(
    enDemo
      ? null
      : estadoAvisoSesion({
          comprobando: proveedorIA.comprobando,
          ocupado: consultando,
          hayProveedor: !!proveedorIA.proveedor,
          error: errorPregunta || proveedorIA.error,
          avisoFoco: proveedorIA.avisoFoco,
        }),
  );

  $effect(() => {
    if (!verTraza || !fase.mision) {
      spansTraza = [];
      return;
    }
    const mision = fase.mision;
    const acumulador = new AcumuladorTraza();
    let desde = 0;
    let vigente = true;
    async function cargar() {
      try {
        const res = await actividadCorrida(mision, desde);
        if (!vigente) return;
        if (res.pasos.length) {
          acumulador.agregar(res.pasos);
          desde = res.total;
          spansTraza = acumulador.instantanea();
        }
      } catch { /* la línea técnica conserva la última lectura */ }
    }
    const detener = sondear(cargar, 900, true, true);
    return () => {
      vigente = false;
      detener();
    };
  });

  async function enviarPregunta(evento?: SubmitEvent) {
    evento?.preventDefault();
    const texto = pregunta.trim();
    if (!texto || texto.length > 1000 || consultando || !proveedorEfectivo) return;
    errorPregunta = '';
    pregunta = '';
    const ahoraMs = Date.now();
    const idUsuario = crypto.randomUUID();
    mensajes = [...mensajes, { id: idUsuario, rol: 'usuario', texto, fecha: ahoraMs }];
    nuevoMsgId = idUsuario;

    const idConsulta = crypto.randomUUID();
    consultaId = idConsulta;
    consultando = true;
    try {
      const resp = await preguntarFaseEnCurso({
        id: idConsulta,
        proveedor: proveedorEfectivo,
        objetivoId: tarea.id,
        tareaId: fase.id,
        pregunta: texto,
      });
      if (consultaId !== idConsulta) return;
      const idResp = crypto.randomUUID();
      mensajes = [...mensajes, { id: idResp, rol: 'asistente', texto: resp.texto, fecha: Date.now() }];
      nuevoMsgId = idResp;
    } catch (e) {
      if (consultaId !== idConsulta) return;
      errorPregunta = e instanceof Error ? e.message : String(e);
    } finally {
      if (consultaId === idConsulta) {
        consultando = false;
        consultaId = '';
      }
    }
  }

  function cancelarPregunta() {
    if (!consultaId) return;
    const anterior = consultaId;
    consultaId = '';
    consultando = false;
    errorPregunta = 'Consulta cancelada. Puedes hacer otra pregunta cuando quieras.';
    void invoke('asistente_cancelar', { id: anterior }).catch(() => {});
  }

  function revisarSupuestos() {
    verSupuestos = !verSupuestos;
    if (!supuestosRevisados) alRevisarSupuestos();
  }
</script>

<li
  class="plan-vivo"
  class:compacta={!abierta}
  data-origen-tarea={tarea.id}
  data-clave-hoy={claveFilaHoy(fila)}
>
  <header class="cabecera">
    <div class="anillo-col" role="img" aria-label={`Avance del plan: ${progreso.etiqueta}`}>
      <svg viewBox="0 0 54 54" aria-hidden="true">
        <circle class="pista" cx="27" cy="27" r={RADIO} />
        <circle
          class="valor"
          cx="27"
          cy="27"
          r={RADIO}
          use:anilloProgreso={{ porcentaje: progreso.porcentaje, circunferencia: CIRCUNFERENCIA }}
        />
      </svg>
      <span class="anillo-etiqueta">{progreso.etiqueta}</span>
    </div>

    <div class="titulos">
      <div class="linea-titulo">
        <button
          type="button"
          class="alternar-tarjeta"
          aria-expanded={abierta}
          onclick={alAlternar}
          oncontextmenu={alMenu}
        >
          <strong class="titulo">{tarea.proyecto.nombre} · Fase {indice + 1} · {tituloFase}</strong>
        </button>
        <div class="acciones-cabecera">
          <button type="button" class="control-vista" data-fila use:superficieHover onclick={alAbrirFase}>Ir a la fase</button>
          <button
            type="button"
            class="control-vista fantasma"
            aria-expanded={abierta}
            aria-label={abierta ? 'Compactar tarjeta de fase' : 'Expandir tarjeta de fase'}
            onclick={alAlternar}
          >
            <Icono nombre="abajo" tamano={13} />
          </button>
        </div>
      </div>

      <p class="agentes">
        <span>{constructorNombre} construye · {revisorNombre} revisa al final</span>
        {#if tiempo}<span>· {tiempo}</span>{/if}
        {#if modelo}<span>· {modelo}</span>{/if}
        <span>· Fase {indice + 1} de {total}</span>
      </p>

      <p class="ahora">
        <span class="ahora-etiqueta">Ahora</span>
        <span class="ahora-texto seleccionable">{fraseAhora}</span>
      </p>
    </div>
  </header>

  {#if abierta}
    {#if pasosPlan.length}
      <ol class="pasos" aria-label="Pasos del plan">
        {#each pasosPlan as paso (paso.indice)}
          <li class="paso" class:hecho={paso.estado === 'hecho'} class:en-curso={paso.estado === 'en_curso'}>
            <span class="marca-paso" aria-hidden="true">
              {#if paso.estado === 'hecho'}
                <Icono nombre="check" tamano={13} />
              {:else if paso.estado === 'en_curso'}
                <PuntoAgente estado="en_curso" />
              {:else}
                <span class="pendiente-punto"></span>
              {/if}
            </span>
            <div class="paso-cuerpo">
              <div class="paso-fila">
                <span class="paso-texto">{paso.texto}</span>
                {#if paso.estado === 'hecho' && paso.evidencia?.length}
                  <span class="evidencia">{paso.evidencia.join(' · ')}</span>
                {/if}
              </div>
              {#if paso.estado === 'en_curso' && ultimosEventos.length}
                <ul class="eventos-paso" use:entrarFilas={'cola'} aria-label="Últimos eventos del paso">
                  {#each ultimosEventos as ev, idx (`${ev.texto}:${idx}`)}
                    <li class="evento-paso" class:fallo={ev.fallo} data-clave-hoy={`ev:${clave}:${idx}`}>
                      <span>{ev.texto}</span>
                      {#if ev.cantidad > 1}<small>×{ev.cantidad}</small>{/if}
                    </li>
                  {/each}
                </ul>
              {/if}
            </div>
          </li>
        {/each}
      </ol>
    {:else if ultimosEventos.length}
      <ul class="eventos-paso sueltos" use:entrarFilas={'cola'} aria-label="Últimos eventos">
        {#each ultimosEventos as ev, idx (`${ev.texto}:${idx}`)}
          <li class="evento-paso" class:fallo={ev.fallo} data-clave-hoy={`ev:${clave}:${idx}`}>
            <span>{ev.texto}</span>
            {#if ev.cantidad > 1}<small>×{ev.cantidad}</small>{/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if supuestos.length}
      <div class="supuestos" role="region" aria-label="Supuestos del agente">
        <div class="supuestos-cabecera">
          <span class="supuestos-icono" aria-hidden="true"><Icono nombre="alerta" tamano={14} /></span>
          <span class="supuestos-resumen">
            <strong>{supuestos.length === 1 ? '1 supuesto tomado por el agente' : `${supuestos.length} supuestos tomados por el agente`}</strong>
            {#if !verSupuestos}<small>{supuestos[0]}</small>{/if}
          </span>
          <button type="button" class="control-vista fantasma" aria-expanded={verSupuestos} onclick={revisarSupuestos}>
            {verSupuestos ? 'Ocultar' : supuestosRevisados ? 'Ver supuestos' : 'Revisar'}
          </button>
        </div>
        {#if verSupuestos}
          <ul class="lista-supuestos">
            {#each supuestos as supuesto, i (i)}
              <li class="seleccionable">{supuesto}</li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}

    <div class="enlaces-tecnicos">
      {#if avance?.ahora.resumen_repeticiones}
        <small class="repeticiones">{avance.ahora.resumen_repeticiones}</small>
      {/if}
      {#if fase.mision}
        <button
          type="button"
          class="enlace-traza"
          aria-expanded={verTraza}
          onclick={() => { verTraza = !verTraza; }}
        >
          {verTraza ? 'Ocultar línea de tiempo técnica' : 'Ver línea de tiempo técnica'}
        </button>
      {/if}
    </div>

    {#if verTraza && fase.mision}
      <div class="panel-traza">
        <TrazaAgente
          spans={spansTraza}
          corrida={fase.mision}
          activa={true}
          vacioTexto="Todavía no hay eventos técnicos en esta fase."
        />
      </div>
    {/if}

    <section class="pregunta-fase" aria-label={`Preguntar sobre fase ${indice + 1}`}>
      <CajaPreguntaIA
        bind:mensaje={pregunta}
        bind:campo
        visible={abierta}
        rows={1}
        ocupado={consultando}
        comprobando={proveedorIA.comprobando}
        {vozOcupada}
        placeholder="Preguntá sobre esta fase sin detener al agente…"
        ariaLabel={`Preguntar sobre ${tarea.proyecto.nombre} · Fase ${indice + 1}`}
        etiquetaFormulario="Preguntar sobre esta fase"
        etiquetaEnviar="Enviar pregunta sobre la fase"
        notaPrivacidad={NOTA_PRIVACIDAD_FASE}
        proveedores={proveedoresEfectivos}
        proveedor={proveedorEfectivo}
        version={enDemo ? 'demo' : proveedorIA.version}
        {avisoSesion}
        alEnviar={enviarPregunta}
        alCancelar={cancelarPregunta}
        alElegirProveedor={proveedorIA.elegir}
        alComprobar={() => void proveedorIA.comprobar()}
        alOcuparVoz={activo => { vozOcupada = activo; }}
      />
      {#if errorPregunta}
        <p class="error-pregunta" role="alert">{errorPregunta}</p>
      {/if}
      {#if mensajes.length}
        <div class="respuestas-fase" aria-live="polite">
          {#each mensajes as msg, idx (msg.id)}
            <MensajeHilo
              mensaje={msg}
              esUltimoAsistente={msg.rol === 'asistente' && idx === mensajes.length - 1}
              esNuevo={msg.id === nuevoMsgId}
              partes={[{ tipo: 'texto', texto: msg.texto }]}
              mostrarOrbe={msg.rol === 'asistente'}
              orbe="listo"
            />
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</li>

<style>
  .plan-vivo {
    position: relative;
    display: grid;
    align-content: start;
    gap: 12px;
    padding: 16px 18px;
    border: 1px solid var(--linea2);
    border-radius: var(--r-panel);
    background: color-mix(in srgb, var(--panel) 84%, var(--campo));
    min-width: 0;
  }
  .plan-vivo.compacta { gap: 6px; padding: 12px 14px; }

  .cabecera { display: flex; align-items: flex-start; gap: 14px; min-width: 0; }
  .anillo-col {
    position: relative;
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    flex: none;
  }
  .anillo-col svg, .anillo-etiqueta { grid-area: 1 / 1; }
  .anillo-col svg { width: 54px; height: 54px; transform: rotate(-90deg); display: block; overflow: visible; }
  .anillo-col circle { fill: none; stroke-width: 3.5; stroke-linecap: round; }
  .pista { stroke: color-mix(in srgb, var(--pri) 16%, var(--linea)); }
  .valor { stroke: var(--pri); }
  .anillo-etiqueta {
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 650;
    color: var(--txt);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .titulos { flex: 1; min-width: 0; display: grid; gap: 5px; }
  .linea-titulo { display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
  .alternar-tarjeta {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--txt);
    text-align: start;
    font: inherit;
    cursor: pointer;
  }
  .titulo { font-size: 14px; font-weight: 650; overflow-wrap: anywhere; }
  .acciones-cabecera { display: flex; align-items: center; gap: 4px; flex: none; }
  .agentes {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 6px;
    color: var(--txt3);
    font-size: 12px;
  }
  .ahora {
    margin: 2px 0 0;
    display: flex;
    align-items: baseline;
    gap: 7px;
    padding: 7px 10px;
    border-radius: var(--r-control);
    background: var(--campo);
    color: var(--txt);
    font-size: 13px;
    line-height: 1.45;
  }
  .ahora-etiqueta {
    flex: none;
    font-size: 11px;
    font-weight: 650;
    color: var(--pri-t);
    letter-spacing: 0.02em;
  }
  .ahora-texto { overflow-wrap: anywhere; }

  .pasos {
    margin: 0;
    padding: 8px 0 0;
    list-style: none;
    display: grid;
    gap: 6px;
    border-top: 1px solid var(--linea);
  }
  .paso { display: flex; align-items: flex-start; gap: 8px; font-size: 13px; min-width: 0; }
  .paso.hecho .paso-texto { color: var(--txt2); }
  .paso.en-curso .paso-texto { color: var(--txt); font-weight: 600; }
  .paso:not(.hecho):not(.en-curso) .paso-texto { color: var(--txt3); }
  .marca-paso {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    margin-top: 1px;
    flex: none;
    color: var(--ok);
  }
  .pendiente-punto {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    border: 1px solid var(--linea2);
  }
  .paso-cuerpo { flex: 1; min-width: 0; display: grid; gap: 4px; }
  .paso-fila { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
  .paso-texto { overflow-wrap: anywhere; }
  .evidencia {
    font-size: 11px;
    color: var(--ok);
    background: color-mix(in srgb, var(--ok) 12%, var(--panel));
    padding: 1px 7px;
    border-radius: var(--r-capsula);
    white-space: nowrap;
  }

  .eventos-paso {
    margin: 2px 0 2px;
    padding: 0 0 0 10px;
    list-style: none;
    border-left: 2px solid var(--linea);
    display: grid;
    gap: 3px;
  }
  .eventos-paso.sueltos { margin-top: 4px; }
  .evento-paso {
    display: flex;
    align-items: baseline;
    gap: 6px;
    font-size: 12px;
    color: var(--txt2);
    overflow-wrap: anywhere;
  }
  .evento-paso.fallo { color: var(--rojo); }
  .evento-paso small { color: var(--txt3); font-family: var(--mono); font-size: 11px; }

  .supuestos {
    display: grid;
    gap: 8px;
    padding: 9px 11px;
    border-radius: var(--r-control);
    border: 1px solid color-mix(in srgb, var(--atn) 42%, var(--linea));
    background: color-mix(in srgb, var(--atn) 10%, var(--panel));
  }
  .supuestos-cabecera { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .supuestos-icono { color: var(--atn); flex: none; display: inline-flex; }
  .supuestos-resumen { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .supuestos-resumen strong { font-size: 12px; color: var(--txt); }
  .supuestos-resumen small { font-size: 12px; color: var(--txt2); overflow-wrap: anywhere; }
  .lista-supuestos {
    margin: 0;
    padding: 0 0 0 18px;
    display: grid;
    gap: 4px;
    font-size: 12px;
    color: var(--txt);
  }

  .enlaces-tecnicos {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .repeticiones { font-size: 11px; color: var(--txt3); }
  .enlace-traza {
    margin-inline-start: auto;
    padding: 2px 0;
    border: 0;
    background: transparent;
    color: var(--txt2);
    font: inherit;
    font-size: 12px;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }
  .enlace-traza:hover { color: var(--txt); }
  .panel-traza { min-width: 0; }

  .pregunta-fase {
    display: grid;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--linea);
  }
  .error-pregunta { margin: 0; font-size: 12px; color: var(--rojo); }
  .respuestas-fase {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 4px;
  }
</style>
