<script lang="ts">
  import { tick } from 'svelte';
  import { faseConAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { duracionLegible } from '$lib/modulos/persistente/faseModelo';
  import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
  import { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
  import { modeloDeFase } from '$lib/shell/armazonModelo';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { abrirDesdeFila } from '$lib/modulos/proyecto/movimientoProyecto';
  import { seccionDeHoy } from '$lib/shell/navegacionModelo';
  import { textoAgentes } from '$lib/shell/contadorEstadoModelo';
  import type { resumirCuotas } from '$lib/shell/cuotaEstadoModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { contar, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { fechaRelativa } from '$lib/modulos/asistente/conversarPaginaModelo';
  import type { usarBitacora } from '$lib/shell/bitacora.svelte';
  import type { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
  import type { observarAgentes } from './agentesActivos.svelte';
  import { claveFilaHoy, colaDeVerificaciones, resumenDeHoy, type FilaHoy } from './colaHoyModelo';
  import { fechaHoy, faseParaAprobar, tareasEnHoy, type IdSeccionHoy } from './hoyModelo';
  import { estadosDeFases } from './verificacionesHoyModelo';
  import { observarFilasHoy } from './movimientoHoy.svelte';

  let { tareas, bitacora, agentes, actividad, atencion, consumo, cuota, ahora }: {
    tareas: TareaVisible[];
    bitacora: ReturnType<typeof usarBitacora<ReturnType<typeof verificacionesDesdeBitacora>>>;
    agentes: ReturnType<typeof observarAgentes>;
    actividad?: number;
    atencion?: number;
    consumo?: string;
    cuota?: ReturnType<typeof resumirCuotas>['menor'];
    ahora: number;
  } = $props();
  const navegacion = usarNavegacion();
  let cuerpo: HTMLElement;
  const { necesitan, enCurso } = $derived(tareasEnHoy(tareas));
  const inicioCarga = performance.now();
  const dia = $derived(new Date(ahora));
  const fechaCierre = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });
  const { recientes, ultima } = $derived(colaDeVerificaciones(tareas, bitacora.datos, dia));
  const sinActualizar = $derived(!!(proyectos.error || tareasUI.error));
  const cargando = $derived(!sinActualizar && (!proyectos.cargado || enEscritorio && !tareasUI.cargado));
  const resumen = $derived(resumenDeHoy(necesitan.length, enCurso.length));
  const decisiones = $derived(necesitan.map(tarea => {
    const auditoria = faseConAuditoriaIncompleta(tarea.objetivo.tareas);
    const decision = decisionTarea(tarea.objetivo);
    const fase = auditoria ?? tarea.objetivo.tareas.find(f => f.id === decision?.id || f.estado === 'bloqueada');
    const fila: FilaHoy = { tarea: tarea.id, fase: fase?.id, grupo: 'decision' };
    return { tarea, fase, fila, decision, auditoria };
  }));
  const corridas = $derived(enCurso.map(tarea => {
    const indice = tarea.objetivo.tareas.findIndex(f => f.estado === 'en_curso');
    const fase = tarea.objetivo.tareas[indice];
    const fila: FilaHoy = { tarea: tarea.id, fase: fase?.id, grupo: 'curso' };
    return { tarea, indice, fase, fila };
  }));
  const cierres = $derived(recientes.map(cierre => ({
    ...cierre, fila: { tarea: cierre.tarea.id, fase: cierre.fase.id, grupo: 'verificada' } satisfies FilaHoy,
  })));
  const estados = $derived(estadosDeFases(tareas));
  observarFilasHoy(() => ({
    filas: [...decisiones, ...corridas, ...cierres].map(({ fila }) => fila), estados,
  }), () => cuerpo);

  let actualizando = $state(false);
  $effect(() => {
    const seccion = seccionDeHoy(navegacion.nav.seccion);
    void navegacion.nav.solicitudHoy;
    if (!seccion || cargando) return;
    let vigente = true;
    void tick().then(() => {
      if (!vigente) return;
      const titulo = document.getElementById(seccion)?.querySelector<HTMLElement>('h3');
      titulo?.scrollIntoView({ block: 'start' });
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

  function abrir(tarea: TareaVisible, evento: MouseEvent, seccion: IdSeccionHoy, fase?: string) {
    abrirPestanaTarea(tarea.id);
    abrirDesdeFila(navegacion.nav, tarea.id, evento, true, seccion);
    if (fase || tarea.estado === 'necesita' || seccion === 'terminadas-hoy') abrirTareaTablero(tarea.proyecto.id, tarea.id, fase);
    else navegacion.irTarea(tarea.proyecto.id, tarea.id, tareasUI.pestanas[tarea.id] ?? 'chat');
  }

  function menuFila(evento: MouseEvent, tarea: TareaVisible, seccion: IdSeccionHoy, fase?: string, error?: string | null) {
    void menuEntidad(evento, { tipo: 'fase', abrir: () => abrir(tarea, evento, seccion, fase), error: error ?? undefined });
  }
</script>

<div class="hoy vista-escritorio">
  <div class="cuerpo-hoy" data-recorrido="bandeja" bind:this={cuerpo} tabindex="-1" use:navegarFilas>
    <header class="encabezado">
      <time class="fecha" datetime={dia.toISOString()}>{fechaHoy(dia)}</time>
      {#if !cargando && !sinActualizar}
        <p class="resumen">
          <span class="solo-lectores">{resumen.map(({ valor, etiqueta }) => valor + ' ' + etiqueta).join(', ')}</span>
          {#each resumen as { valor, etiqueta }, i (i)}
            {#if i}<span class="separador" aria-hidden="true">·</span>{/if}
            <span class:atencion={i === 0 && valor > 0} aria-hidden="true"><strong use:contar={{ valor, entrada: false, cambios: true }}></strong> {etiqueta}</span>
          {/each}
        </p>
      {/if}
      <dl class="indicadores" aria-label="Actividad, consumo y cuota">
        <div>
          <dt><Icono nombre="agente" tamano={13} />Agentes</dt>
          <dd>
            <PuntoAgente estado={actividad ? 'Trabajando' : undefined} animar={false} />
            {actividad === undefined ? 'Actividad sin dato' : textoAgentes(actividad)}
            {#if atencion}<span class="atencion"> · {atencion} {atencion === 1 ? 'requiere' : 'requieren'} atención</span>{/if}
          </dd>
        </div>
        <div>
          <dt><Icono nombre="modelo" tamano={13} />Consumo de hoy</dt>
          <dd title={consumo}>{consumo ?? 'Sin dato'}</dd>
        </div>
        <div>
          <dt><Icono nombre="reloj" tamano={13} />Cuota más baja</dt>
          {#if cuota}
            <dd title={cuota.cuenta + ' · ' + cuota.ventana + ' · ' + cuota.reinicio}>
              <span class="cuota" class:atencion={cuota.restante === 0}>
                <span class="medidor" aria-hidden="true"><span style:width={cuota.restante + '%'}></span></span>
                {cuota.proveedor} {cuota.restante.toLocaleString('es-CR')} %
              </span>
            </dd>
          {:else}<dd>Cuota sin dato</dd>{/if}
        </div>
      </dl>
    </header>

    {#if sinActualizar}
      <p class="aviso" role="status">La cola está sin actualizar. <button class="control-vista" disabled={actualizando} onclick={actualizar}>Reintentar</button></p>
    {:else if cargando}<CargaEscritorio mensaje="Cargando tareas…" desde={inicioCarga} />{/if}

    {#if !cargando}
      <div class="grupos" use:entrarFilas={'cola'}>
        <section aria-labelledby="titulo-decisiones">
          <h3 id="titulo-decisiones">Esperan tu decisión</h3>
          <ul class="bandeja decisiones">
            {#each decisiones as { tarea, fase, fila, decision, auditoria } (tarea.id)}
              <li data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                <span class="destello" data-destello-hoy aria-hidden="true"></span>
                <button class="fila-escritorio" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'hoy', fase?.id)}
                  oncontextmenu={e => menuFila(e, tarea, 'hoy', fase?.id, fase?.motivo)}>
                  <span class="sello atencion"><Icono nombre="alerta" tamano={15} /></span>
                  <span class="identidad">
                    <strong>{tarea.titulo}</strong>
                    <small>{tarea.proyecto.nombre} · {textoHumano(fase?.motivo).mensaje || decision?.motivo || resumenTarea(tarea.objetivo, tarea.estado)}</small>
                  </span>
                </button>
                <button class="control-vista accion" onclick={e => abrir(tarea, e, 'hoy', fase?.id)}>
                  {auditoria ? 'Revisar auditoría' : faseParaAprobar(tarea) ? 'Revisar y aprobar' : 'Revisar fase'}
                </button>
              </li>
            {:else}
              <li class="grupo-vacio"><Icono nombre="check" tamano={15} />{sinActualizar ? 'Decisiones sin dato.' : 'Ninguna fase espera tu decisión.'}</li>
            {/each}
          </ul>
        </section>

        <section id="en-curso" aria-labelledby="titulo-en-curso">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático del comando de navegación.) -->
          <h3 id="titulo-en-curso" tabindex="-1">En marcha</h3>
          <ul class="bandeja">
            {#each corridas as { tarea, indice, fase, fila } (tarea.id)}
              {@const lectura = !sinActualizar && fase?.mision ? agentes.porMision.get(fase.mision) : undefined}
              {@const activos = [...(lectura?.values() ?? [])]}
              {@const hito = fase?.mision ? agentes.hitos.get(fase.mision) : undefined}
              <li data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                <button class="fila-escritorio" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'en-curso', fase?.id)}
                  oncontextmenu={e => menuFila(e, tarea, 'en-curso', fase?.id)}>
                  <span class="sello"><PuntoAgente estado={activos.length ? 'Trabajando' : undefined} /></span>
                  <span class="identidad">
                    <strong>{tarea.titulo}</strong>
                    <small>{tarea.proyecto.nombre} · {fase ? `Fase ${indice + 1}` : 'Fase sin dato'}{fase?.rama_fase ? ` · ${fase.rama_fase}` : ''}</small>
                    <small>{activos.map(a => a.nombre).join(', ') || (lectura ? 'Sin agentes activos' : 'Actividad de agentes sin confirmar')} · {fase && modeloDeFase(fase, activos[0]) || 'Modelo sin dato'}</small>
                    <small>{hito?.inicio != null && hito.ultimoEn != null && hito.ultimoEn > hito.inicio ? `${duracionLegible(hito.ultimoEn - hito.inicio)} hasta el último hito` : hito?.inicio ? `Inicio ${fechaCierre.format(hito.inicio)}` : 'Tiempo sin registrar'} · {hito?.ultimo ?? 'Sin hitos registrados'}</small>
                  </span>
                </button>
              </li>
            {:else}
              <li class="grupo-vacio"><Icono nombre="onda" tamano={15} />{sinActualizar ? 'Actividad sin dato.' : 'No hay fases en marcha.'}</li>
            {/each}
          </ul>
        </section>

        <section id="terminadas-hoy" aria-labelledby="titulo-verificadas">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático del comando de navegación.) -->
          <h3 id="titulo-verificadas" tabindex="-1">Verificadas hace poco</h3>
          {#if bitacora.fallos.length}<p class="aviso" role="status">Algunos cierres están sin actualizar. <button class="control-vista" onclick={bitacora.actualizar}>Reintentar</button></p>{/if}
          <ul class="bandeja">
            {#each cierres as { tarea, fase, indice, fecha, fila } (claveFilaHoy(fila))}
              <li class="verificada" data-origen-tarea={tarea.id} data-clave-hoy={claveFilaHoy(fila)}>
                <span class="destello" data-destello-hoy aria-hidden="true"></span>
                <button class="fila-escritorio" data-fila use:superficieHover onclick={e => abrir(tarea, e, 'terminadas-hoy', fase.id)}
                  oncontextmenu={e => menuFila(e, tarea, 'terminadas-hoy', fase.id)}>
                  <span class="sello"><Icono nombre="check" tamano={15} /></span>
                  <span class="identidad">
                    <strong>{fase.plan_fase?.titulo || `Fase ${indice + 1} · ${tarea.titulo}`}</strong>
                    <small>{tarea.proyecto.nombre} · <time datetime={new Date(fecha).toISOString()} title={fechaCierre.format(fecha)}>{fechaRelativa(fecha, ahora)}</time></small>
                  </span>
                </button>
              </li>
            {:else}
              <li class="grupo-vacio">
                <Icono nombre="reloj" tamano={15} />
                {#if bitacora.cargando}Consultando la bitácora…
                {:else if ultima}<span>Última verificación: {ultima.tarea.proyecto.nombre}, <time datetime={new Date(ultima.fecha).toISOString()} title={fechaCierre.format(ultima.fecha)}>{fechaRelativa(ultima.fecha, ahora)}</time></span>
                {:else if bitacora.fallos.length || sinActualizar}Verificaciones sin actualizar.
                {:else}No hay verificaciones fechadas en los últimos siete días.{/if}
              </li>
            {/each}
          </ul>
        </section>
      </div>
    {/if}
  </div>
</div>

<style>
  .hoy { height:100%; display:flex; flex-direction:column; }
  .cuerpo-hoy { flex:1; min-height:0; overflow:auto; padding:20px clamp(14px, 2.5vw, 28px) 24px; }
  .encabezado, .grupos, .cuerpo-hoy > .aviso { max-width:960px; margin-inline:auto; }
  .encabezado { padding-bottom:16px; border-bottom:1px solid var(--linea); }
  .fecha { color:var(--txt2); font-size:13px; font-weight:600; }
  .resumen { display:flex; align-items:baseline; flex-wrap:wrap; gap:0 9px; margin:5px 0 13px; color:var(--txt2); font-size:13px; }
  .resumen strong { color:var(--txt); font-size:25px; font-weight:650; letter-spacing:-.04em; font-variant-numeric:tabular-nums; }
  .resumen .atencion strong { color:var(--atn); }
  .separador { color:var(--txt3); }
  .indicadores {
    display:flex; flex-wrap:wrap; gap:9px 16px; margin:6px 0 0; padding:8px 10px;
    border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo);
    box-shadow:inset 0 1px var(--panel);
    font-size:11px; font-variant-numeric:tabular-nums;
  }
  .indicadores > div { flex:1 1 auto; min-width:0; max-width:100%; }
  .indicadores dt, .indicadores dd, .cuota { display:flex; align-items:center; gap:5px; }
  .indicadores dt { color:var(--txt3); font-weight:600; }
  .indicadores dd { display:block; margin:3px 0 0; color:var(--txt2); overflow-wrap:anywhere; }
  .medidor { display:inline-flex; width:34px; height:4px; border-radius:4px; overflow:hidden; background:var(--linea2); }
  .medidor > span { background:var(--ok); }
  .atencion { color:var(--atn); }
  .grupos { display:grid; gap:16px; margin-top:16px; }
  h3 { margin:0 0 7px; font-size:15px; font-weight:650; scroll-margin-top:8px; }
  .bandeja { margin:0; padding:0; list-style:none; border:1px solid var(--linea); border-radius:var(--r-panel); background:var(--campo); }
  .decisiones { background:var(--panel); }
  li { display:flex; align-items:center; position:relative; isolation:isolate; min-height:38px; }
  li:first-child { border-start-start-radius:var(--r-panel); border-start-end-radius:var(--r-panel); }
  li:last-child { border-end-start-radius:var(--r-panel); border-end-end-radius:var(--r-panel); }
  li + li { border-top:1px solid var(--linea); }
  li:has(button:focus-visible, button:active) { background:var(--sel); }
  .fila-escritorio {
    display:flex; align-items:center; gap:9px; flex:1; min-width:0; height:auto; text-align:start;
    position:relative; isolation:isolate; border-radius:inherit; padding:8px 10px;
  }
  .fila-escritorio:focus-visible { outline-offset:-2px; }
  .identidad { display:grid; gap:2px; flex:1; min-width:0; }
  .identidad strong, .identidad small { overflow-wrap:anywhere; white-space:normal; }
  .identidad strong { font-size:13px; font-weight:620; }
  .identidad small, .grupo-vacio, .aviso { font-size:12px; color:var(--txt2); }
  .identidad small { font-variant-numeric:tabular-nums; }
  .sello { flex:none; display:grid; place-items:center; width:27px; height:27px; border-radius:var(--r-control); background:var(--panel); color:var(--txt3); }
  .sello.atencion { background:var(--atnf); color:var(--atn); }
  .verificada .sello { color:var(--ok); }
  .decisiones .accion { margin-inline:0 8px; flex:none; }
  .grupo-vacio { gap:8px; padding:5px 9px; color:var(--txt3); }
  .grupo-vacio :global(svg) { flex:none; }
  .destello { position:absolute; inset:0; border-radius:inherit; z-index:-1; opacity:0; background:var(--atnf); pointer-events:none; }
  .verificada .destello { background:color-mix(in srgb, var(--ok) 18%, var(--panel)); }
  .aviso { margin-block:6px; }
  @media (max-width:750px) {
    .decisiones .accion { max-width:42%; white-space:normal; height:auto; min-height:28px; }
  }
</style>
