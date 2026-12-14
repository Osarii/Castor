<script lang="ts">
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';

  import { onMount, tick } from 'svelte';
  import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
  import { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
  import { abrirDesdeFila } from '$lib/modulos/proyecto/movimientoProyecto';
  import { ultimoIntegrado } from '$lib/modulos/proyecto/cierre/recorridoModelo';
  import { fechaRelativa } from '$lib/modulos/asistente/conversarPaginaModelo';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import { modeloDeFase } from '$lib/shell/armazonModelo';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { enEscritorio, esMac } from '$lib/shell/escritorio.svelte';
  import { seccionDeHoy } from '$lib/shell/navegacionModelo';
  import type { usarBitacora } from '$lib/shell/bitacora.svelte';
  import type { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
  import type { usarDatosArmazon } from '$lib/shell/datosArmazon.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { anilloProgreso, desplazarHacia, scrollSuave, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import type { observarAgentes } from './agentesActivos.svelte';
  import { observarCierresHoy } from './cierresHoy.svelte';
  import { claveFilaHoy, colaDeVerificaciones, type FilaHoy } from './colaHoyModelo';
  import { agruparTareas, fechaHoy, faseParaAprobar, type IdSeccionHoy } from './hoyModelo';
  import { actividadHoy, estadoHoy, fasesEnCurso, lineaHoy, proyectosHoy, saludoHoy, ultimaActividad } from './panoramaHoyModelo';
  import { horaHoy } from './recursosHoyModelo';
  import { estadosDeFases } from './verificacionesHoyModelo';
  import { observarFilasHoy } from './movimientoHoy.svelte';
  import AccionObjetivoHoy from './AccionObjetivoHoy.svelte';
  import ProyectosHoy from './ProyectosHoy.svelte';
  import RecursosHoy from './RecursosHoy.svelte';

  const RADIO_PROGRESO = 25;
  const CIRCUNFERENCIA_PROGRESO = 2 * Math.PI * RADIO_PROGRESO;

  let { tareas, necesitan, antiguas, bitacora, agentes, activos, datos, nuevo, importar }: {
    tareas: TareaVisible[]; necesitan: TareaVisible[]; antiguas: TareaVisible[];
    bitacora: ReturnType<typeof usarBitacora<ReturnType<typeof verificacionesDesdeBitacora>>>;
    agentes: ReturnType<typeof observarAgentes>;
    activos?: number;
    datos: ReturnType<typeof usarDatosArmazon>;
    nuevo: (evento: MouseEvent) => void; importar?: () => void;
  } = $props();

  const nav = usarNavegacion();
  const inicioCarga = performance.now();
  let ahora = $state(Date.now());
  onMount(() => {
    const reloj = setInterval(() => { ahora = Date.now(); }, 1000);
    return () => clearInterval(reloj);
  });
  const marcaDiaria = $derived(new Date(ahora).setHours(0, 0, 0, 0));
  const dia = $derived(new Date(marcaDiaria));
  const fechaCompleta = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });
  const grupos = $derived(agruparTareas(tareas));
  const idsCierres = $derived([...grupos.values()].flatMap(grupo => {
    const integrado = ultimoIntegrado(grupo);
    return integrado ? [integrado.id] : [];
  }).sort().join('\n'));
  const cierres = observarCierresHoy(() => idsCierres);
  const fichas = $derived(proyectosHoy(proyectos.lista, tareas, bitacora.datos, cierres.datos));
  const linea = $derived(lineaHoy(tareas, bitacora.datos, cierres.datos, dia));
  const sinActualizar = $derived(!!(proyectos.error || tareasUI.error));
  const cargando = $derived(!sinActualizar && (!proyectos.cargado || enEscritorio && !tareasUI.cargado));
  const estado = $derived(estadoHoy(tareas, necesitan.length, !cargando && !sinActualizar && datos.motor !== false, activos));
  const decisiones = $derived(necesitan.map(tarea => {
    const auditoria = faseConAuditoriaIncompleta(tarea.objetivo.tareas);
    const decision = decisionTarea(tarea.objetivo);
    const fase = auditoria ?? tarea.objetivo.tareas.find(f => f.id === decision?.id || f.estado === 'bloqueada');
    const fila: FilaHoy = { tarea: tarea.id, fase: fase?.id, grupo: 'decision' };
    return { tarea, fase, fila, decision, auditoria };
  }));
  const corridas = $derived(fasesEnCurso(tareas).map(corrida => ({
    ...corrida, fila: { tarea: corrida.tarea.id, fase: corrida.fase.id, grupo: 'curso' } satisfies FilaHoy,
  })));
  const { recientes, ultima } = $derived(colaDeVerificaciones(tareas, bitacora.datos, dia));
  const verificadas = $derived(recientes.map(cierre => ({
    ...cierre, fila: { tarea: cierre.tarea.id, fase: cierre.fase.id, grupo: 'verificada' } satisfies FilaHoy,
  })));
  const estados = $derived(estadosDeFases(tareas));
  let cuerpo: HTMLElement;
  observarFilasHoy(() => ({
    filas: [...decisiones, ...corridas, ...verificadas].map(({ fila }) => fila), estados,
  }), () => cuerpo);

  let actualizando = $state(false);
  $effect(() => {
    const seccion = seccionDeHoy(nav.nav.seccion);
    void nav.nav.solicitudHoy;
    if (!seccion || cargando) return;
    let vigente = true;
    void tick().then(() => {
      if (!vigente) return;
      const titulo = document.getElementById(seccion)?.querySelector<HTMLElement>('h3');
      desplazarHacia(titulo, { bloque: 'start', margen: 8 });
      titulo?.focus({ preventScroll: true });
    });
    return () => { vigente = false; };
  });

  async function actualizar() {
    if (actualizando) return;
    actualizando = true;
    try { await cargarProyectos(); await cargarTareas(true); bitacora.actualizar(); }
    finally { actualizando = false; }
  }

  function abrir(tarea: TareaVisible, evento: MouseEvent, seccion: IdSeccionHoy, fase?: string, siempreFases = false) {
    abrirPestanaTarea(tarea.id);
    abrirDesdeFila(nav.nav, tarea.id, evento, true, seccion);
    if (siempreFases || fase || tarea.estado === 'necesita' || seccion === 'terminadas-hoy') {
      abrirTareaTablero(tarea.proyecto.id, tarea.id, tarea.objetivo.tareas.some(f => f.id === fase) ? fase : undefined);
    } else nav.irTarea(tarea.proyecto.id, tarea.id, tareasUI.pestanas[tarea.id] ?? 'chat');
  }

  function abrirFase(tarea: TareaVisible, e: MouseEvent, fase?: string) { abrir(tarea, e, 'hoy', fase, true); }

  function menuFila(evento: MouseEvent, tarea: TareaVisible, seccion: IdSeccionHoy, fase?: string, error?: string | null) {
    void menuEntidad(evento, { tipo: 'fase', abrir: () => abrir(tarea, evento, seccion, fase), error: error ?? undefined });
  }
</script>

<div class="hoy vista-escritorio" data-recorrido="bandeja" bind:this={cuerpo} tabindex="-1" use:navegarFilas use:scrollSuave>
  <header class="encabezado">
    <Orbe estado={estado.orbe} tamano={38} decorativo />
    <div class="bienvenida">
      <div><h2>{saludoHoy(new Date(ahora).getHours())}</h2><time datetime={dia.toISOString()}>{fechaHoy(dia)}</time></div>
      <p>{estado.texto}</p>
    </div>
  </header>
  <div class="atajos" role="group" aria-label="Acciones rápidas">
    <button class="control-vista" class:primaria-vista={necesitan.length === 0}
      aria-keyshortcuts={esMac ? 'Meta+Shift+N' : 'Control+Shift+N'} onclick={nuevo}>
      <Icono nombre="mas" tamano={14} /> Nuevo proyecto <kbd>{esMac ? '⇧⌘N' : 'Ctrl+Mayús+N'}</kbd>
    </button>
    {#if importar}<button class="control-vista" onclick={importar}><Icono nombre="descargar" tamano={14} /> Importar de GitHub</button>{/if}
    <button class="control-vista" onclick={() => nav.irSeccion('bot-quimera')}><Icono nombre="chat" tamano={14} /> Conversar</button>
    <button class="control-vista" onclick={() => nav.irSeccion('navegador')}><Icono nombre="globo" tamano={14} /> Abrir navegador</button>
  </div>

  {#if sinActualizar}
    <p class="vacio" role="status">La cola está sin actualizar. <button class="control-vista" disabled={actualizando} onclick={actualizar}>Reintentar</button></p>
  {:else if cargando}<CargaEscritorio mensaje="Cargando tareas…" desde={inicioCarga} />{/if}

  {#if !cargando}
    <div class="grupos" use:entrarFilas={'cola'}>
      <div class="bandeja">
        {#if decisiones.length}
          <section aria-labelledby="titulo-decisiones">
            <h3 id="titulo-decisiones">Esperan tu decisión</h3>
            <ul>
              {#each decisiones as { tarea, fase, fila, decision, auditoria } (tarea.id)}
                <li class="fila" data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                  <span class="destello" data-destello-hoy aria-hidden="true"></span>
                  <button class="fila-escritorio objeto" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'hoy', fase?.id)}
                    oncontextmenu={e => menuFila(e, tarea, 'hoy', fase?.id, fase?.motivo)}>
                    <span class="alerta"><Icono nombre="alerta" tamano={16} /></span>
                    <span><strong>{tarea.titulo}</strong>
                      <small>{tarea.proyecto.nombre} · {textoHumano(fase?.motivo).mensaje || decision?.motivo || resumenTarea(tarea.objetivo, tarea.estado)}</small>
                    </span>
                  </button>
                  <button class="control-vista" onclick={e => abrir(tarea, e, 'hoy', fase?.id)}>
                    {auditoria ? 'Revisar auditoría' : faseParaAprobar(tarea) ? 'Revisar y aprobar' : 'Revisar fase'}
                  </button>
                </li>
              {/each}
            </ul>
          </section>
        {/if}

        <section id="en-curso" aria-labelledby="titulo-en-curso">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
          <h3 id="titulo-en-curso" tabindex="-1">Trabajo en curso</h3>
          <ul class="corridas">
            {#each corridas as { tarea, fase, indice, total, fila } (claveFilaHoy(fila))}
              {@const mision = fase.mision}
              {@const activos = mision ? agentes.porMision.get(mision) : undefined}
              {@const ultimo = mision ? agentes.ultimos.get(mision) : undefined}
              {@const hito = mision ? agentes.hitos.get(mision) : undefined}
              {@const inicio = bitacora.datos[tarea.id]?.hitos.filter(h => h.tipo === 'iniciada' && h.fase === fase.id && h.mision === mision).at(-1)?.fecha}
              {@const viva = actividadHoy(mision ? agentes.corridas.get(mision) : undefined, inicio ?? hito?.inicio, ahora)}
              {@const agente = activos?.values().next().value}
              {@const modelo = modeloDeFase(fase, agente)}
              {@const pasoTexto = (ultimo?.titulo ?? hito?.ultimo ?? viva.etapa ?? '').toLowerCase()}
              {@const pctFase = pasoTexto.includes('auditor') || pasoTexto.includes('revis') ? 85 : pasoTexto.includes('prueba') || pasoTexto.includes('captura') ? 70 : pasoTexto.includes('repar') ? 65 : pasoTexto.includes('plan') ? 20 : 45}
              <li class="corrida" data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                <div class="corrida-cuerpo">
                  <div class="progreso-col">
                    <div class="progreso-anillo" role="img" aria-label={`Fase ${indice + 1} en curso (${pctFase} %)`}>
                      <svg viewBox="0 0 58 58" aria-hidden="true">
                        <circle class="anillo-pista" cx="29" cy="29" r={RADIO_PROGRESO} />
                        <circle
                          class="anillo-valor"
                          cx="29"
                          cy="29"
                          r={RADIO_PROGRESO}
                          use:anilloProgreso={{ porcentaje: pctFase, circunferencia: CIRCUNFERENCIA_PROGRESO }}
                        />
                      </svg>
                      <Orbe estado="pensando" tamano={34} decorativo />
                    </div>
                    <span class="progreso-pct" aria-label={`Avance estimado ${pctFase} %`}>
                      <span class="progreso-punto" aria-hidden="true"></span>
                      <span>{pctFase}<small>%</small></span>
                    </span>
                  </div>
                  <div class="corrida-info">
                    <div class="fila">
                      <span><small>{tarea.proyecto.nombre}</small>
                        <strong>Fase {indice + 1} de {total}{fase.plan_fase?.titulo ? ` · ${fase.plan_fase.titulo}` : ''}</strong>
                      </span>
                      <button class="control-vista" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'en-curso', fase.id)}
                        oncontextmenu={e => menuFila(e, tarea, 'en-curso', fase.id, ultimo?.fallo?.causa)}>Ir a la fase</button>
                    </div>
                    <div class="metadatos">
                      <PastillaEstado estado="en_curso" texto="En curso" />
                      <span>{viva.agente ?? agente?.nombre ?? 'Agente sin datos'} · {viva.etapa ?? 'Etapa sin datos'}</span>
                      {#if viva.tiempo}<span>{viva.tiempo} {inicio !== undefined ? 'transcurridos' : viva.desdePaso ? 'en el paso actual' : 'desde el primer registro'}</span>{/if}
                      {#if modelo}<span>{modelo}</span>{/if}
                      {#if fase.rama_fase}<span class="seleccionable">{fase.rama_fase}</span>{/if}
                    </div>
                    <div class="ultimo"><small>Último paso</small>
                      <span class="seleccionable">{ultimo?.titulo ?? hito?.ultimo ?? 'Sin pasos registrados'}</span>
                      {#if ultimo?.fallo}<small class="seleccionable">Por qué · {ultimo.fallo.causa}</small>{/if}
                    </div>
                  </div>
                </div>
              </li>
            {:else}<li class="vacio">{sinActualizar ? 'Actividad sin datos.' : 'No hay fases en marcha.'}</li>{/each}
          </ul>
        </section>

        <div class="proyectos">
          <ProyectosHoy proyectos={fichas} {ahora} errorCierres={cierres.error} {abrirFase} />
        </div>

        <section id="terminadas-hoy" aria-labelledby="titulo-verificadas">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
          <h3 id="titulo-verificadas" tabindex="-1">Verificadas hace poco</h3>
          <ul>
            {#each verificadas as { tarea, fase, indice, fecha, fila } (claveFilaHoy(fila))}
              <li class="fila verificada" data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                <span class="destello" data-destello-hoy aria-hidden="true"></span>
                <button class="fila-escritorio objeto" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'terminadas-hoy', fase.id)}
                  oncontextmenu={e => menuFila(e, tarea, 'terminadas-hoy', fase.id)}>
                  <PastillaEstado estado={fase.integrada_en ? 'integrada' : 'verificada'} texto={fase.integrada_en ? 'Integrada' : 'Verificada'} />
                  <span><strong>{fase.plan_fase?.titulo || `Fase ${indice + 1} · ${tarea.titulo}`}</strong>
                    <small>{tarea.proyecto.nombre}{fase.integrada_en ? ' · Integrada' : ''} · <time datetime={new Date(fecha).toISOString()} title={fechaCompleta.format(fecha)}>{fechaRelativa(fecha, ahora)}</time></small>
                  </span>
                </button>
              </li>
            {:else}
              <li class="vacio">{#if bitacora.cargando}Consultando la bitácora…
                {:else if bitacora.fallos.length || sinActualizar}Verificaciones sin actualizar.
                {:else if ultima}Última verificación · {ultima.tarea.proyecto.nombre} · {fechaRelativa(ultima.fecha, ahora)}
                {:else}Sin verificaciones fechadas en los últimos siete días.{/if}</li>
            {/each}
          </ul>
        </section>

        {#if antiguas.length}
          <section aria-labelledby="hoy-antiguas">
            <h3 id="hoy-antiguas">Antiguos sin terminar</h3>
            <ul>
              {#each antiguas as tarea (tarea.id)}
                {@const fecha = ultimaActividad(tarea, bitacora.datos)}
                <li class="fila">
                  <button class="objeto fila-escritorio" data-fila onclick={e => abrirFase(tarea, e)}
                    oncontextmenu={e => menuFila(e, tarea, 'hoy')}>
                    <span><strong>{tarea.titulo}</strong><small>{tarea.proyecto.nombre}{fecha ? ` · ${fechaRelativa(fecha, ahora)}` : ''}</small></span>
                  </button>
                  <AccionObjetivoHoy {tarea} accion={tarea.objetivo.pausado && !tarea.objetivo.vencido ? 'Reanudar' : 'Descartar'} />
                </li>
              {/each}
            </ul>
          </section>
        {/if}
      </div>

      <div class="registro">
        <section aria-labelledby="hoy-linea">
          <h3 id="hoy-linea">Línea de tiempo de hoy</h3>
          {#if bitacora.fallos.length}
            <p class="vacio" role="status">Parte de la actividad está sin actualizar. <button class="control-vista" onclick={bitacora.actualizar}>Reintentar</button></p>
          {/if}
          <ol class="linea">
            {#each linea as evento (evento.id)}
              <li>
                <button class="objeto fila-escritorio" data-fila onclick={e => evento.tipo === 'cierre' ? nav.irRecorrido(evento.tarea.proyecto.id) : abrirFase(evento.tarea, e, evento.fase)}
                  oncontextmenu={e => evento.tipo === 'cierre' ? void menuEntidad(e, { tipo: 'proyecto', abrir: () => nav.irRecorrido(evento.tarea.proyecto.id) })
                    : menuFila(e, evento.tarea, 'hoy', evento.fase, evento.detalle)}>
                  <time datetime={new Date(evento.fecha).toISOString()}>{horaHoy.format(evento.fecha)}</time>
                  <span><strong>{evento.titulo}</strong><small>{evento.tarea.proyecto.nombre}{evento.faseTitulo ? ` · ${evento.faseTitulo}` : ''}</small></span>
                </button>
                {#if evento.detalle}
                  <small class="detalle-evento seleccionable">{evento.tipo === 'fallida' ? 'Por qué · ' : ''}{evento.detalle}</small>
                {/if}
              </li>
            {:else}<li class="vacio">{bitacora.cargando ? 'Consultando la bitácora…' : 'Sin eventos fechados hoy.'}</li>{/each}
          </ol>
        </section>
        <RecursosHoy {tareas} cuentas={datos.cuentasCuota} uso={datos.usoHoy} ahora={datos.ahora} {abrirFase} />
      </div>
    </div>
  {/if}
</div>

<style>
  .hoy { height:100%; overflow:auto; container-type:inline-size; padding:14px clamp(12px,2.5vw,24px) 24px; font-variant-numeric:tabular-nums; }
  .encabezado { display:flex; align-items:center; gap:11px; min-height:50px; padding:5px 0 9px; }
  .bienvenida { min-width:0; }
  .bienvenida > div,.atajos,.metadatos { display:flex; align-items:center; gap:5px 12px; flex-wrap:wrap; }
  h2 { font-size:16px; margin:0; }
  .bienvenida time,.metadatos,small,.vacio { color:var(--txt3); font-size:12px; }
  .bienvenida p { margin:3px 0 0; color:var(--txt2); font-size:13px; }
  .atajos { padding:1px 0 11px; gap:5px; }
  .atajos button { display:inline-flex; align-items:center; gap:5px; }
  kbd { font:inherit; font-size:11px; color:var(--txt3); margin-inline-start:4px; }
  .grupos { display:grid; gap:10px 18px; }
  .bandeja,.registro { min-width:0; }
  @container (min-width:820px) { .grupos { grid-template-columns:minmax(0,1.6fr) minmax(0,1fr); } }
  section { border-top:1px solid var(--linea); padding-block:12px; }
  h3 { margin:0 0 7px; font-size:14px; font-weight:650; scroll-margin-top:8px; }
  ul,ol { margin:0; padding:0; list-style:none; }
  .fila,.objeto { display:flex; min-width:0; gap:8px; align-items:center; }
  .fila { position:relative; min-height:38px; flex-wrap:wrap; isolation:isolate; }
  .fila+.fila,.linea li+li { border-top:1px solid var(--linea); }
  .fila:has(button:focus-visible),.linea li:has(button:focus-visible) { background:var(--sel); }
  .fila > span:not(.destello),.objeto > span:last-child { display:grid; flex:1; min-width:0; gap:2px; }
  .objeto { flex:1; width:100%; height:auto; min-height:34px; padding:4px; text-align:start; }
  .objeto:focus-visible { outline-offset:-2px; }
  strong { font-size:13px; overflow-wrap:anywhere; }
  small,.ultimo { overflow-wrap:anywhere; }
  .alerta { color:var(--atn); }

  .destello { position:absolute; inset:0; z-index:-1; opacity:0; background:var(--atnf); pointer-events:none; }
  .verificada .destello { background:color-mix(in srgb,var(--ok) 18%,var(--panel)); }
  .corridas { display:grid; gap:6px; }
  .corrida { display:grid; gap:8px; padding:10px 12px; border:1px solid var(--linea); border-radius:var(--r-panel); background:var(--panel); }
  .corrida-cuerpo { display:flex; align-items:stretch; gap:14px; min-width:0; }
  .progreso-col { display:flex; flex-direction:column; align-items:center; justify-content:center; gap:7px; flex:none; min-width:62px; }
  .progreso-anillo { display:grid; place-items:center; width:58px; height:58px; }
  .progreso-anillo svg, .progreso-anillo > :global(.orbe) { grid-area:1/1; }
  .progreso-anillo svg { width:58px; height:58px; transform:rotate(-90deg); display:block; overflow:visible; }
  .progreso-anillo circle { fill:none; stroke-width:3.5; stroke-linecap:round; }
  .anillo-pista { stroke:color-mix(in srgb, var(--ok) 18%, var(--linea)); }
  .anillo-valor { stroke:var(--ok); }
  .progreso-pct {
    display:inline-flex; align-items:center; justify-content:center; gap:4px;
    width:100%; padding:3px 6px; border-radius:6px;
    background:rgba(168,182,79,0.14); border:1px solid rgba(168,182,79,0.34);
    font-family:var(--mono); font-size:11px; font-weight:700; letter-spacing:0.02em;
    color:#ffffff; font-variant-numeric:tabular-nums; line-height:1;
  }
  .progreso-pct small { font-size:9.5px; font-weight:600; color:var(--ok); margin-left:1px; }
  .progreso-punto { width:5px; height:5px; border-radius:999px; background:var(--ok); box-shadow:0 0 6px rgba(168,182,79,0.75); }
  .corrida-info { flex:1; min-width:0; display:grid; gap:8px; align-content:center; }
  .corrida strong { font-size:14px; }
  .ultimo { display:grid; gap:2px; font-size:12px; padding-top:6px; border-top:1px solid var(--linea); }
  .linea time { min-width:40px; align-self:start; margin-top:2px; font-size:11px; color:var(--txt3); }
  .detalle-evento { display:block; padding:0 5px 5px 52px; }
  .vacio { margin:0; padding:3px 0; }
</style>
