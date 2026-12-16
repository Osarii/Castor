<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { crearEstadoProveedorConversar } from '$lib/modulos/asistente/compositor/proveedorConversar.svelte';
  import { fechaRelativa } from '$lib/modulos/asistente/conversarPaginaModelo';
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import { ultimoIntegrado } from '$lib/modulos/proyecto/cierre/recorridoModelo';
  import { abrirDesdeFila } from '$lib/modulos/proyecto/movimientoProyecto';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import type { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
  import { modeloDeFase } from '$lib/shell/armazonModelo';
  import type { usarBitacora } from '$lib/shell/bitacora.svelte';
  import type { usarDatosArmazon } from '$lib/shell/datosArmazon.svelte';
  import { enEscritorio, esMac } from '$lib/shell/escritorio.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { seccionDeHoy } from '$lib/shell/navegacionModelo';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { brilloLinea, contar, desplazarHacia, relleno, scrollSuave, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';
  import AccionObjetivoHoy from './AccionObjetivoHoy.svelte';
  import type { observarAgentes } from './agentesActivos.svelte';
  import { claveAvanceFase, observarAvancesHoy } from './avancesHoy.svelte';
  import { observarCierresHoy } from './cierresHoy.svelte';
  import { claveFilaHoy, colaDeVerificaciones, type FilaHoy } from './colaHoyModelo';
  import { agruparTareas, fechaHoy, type IdSeccionHoy } from './hoyModelo';
  import { observarFilasHoy } from './movimientoHoy.svelte';
  import { actividadHoy, fasesEnCurso, proyectosHoy, saludoHoy, ultimaActividad } from './panoramaHoyModelo';
  import {
    cifrasEncabezadoHoy,
    estadoEncabezadoHoy,
    lineaHoyAgrupada,
    necesitaDeVosHoy,
    siguienteFaseHoy,
  } from './planVivoHoyModelo';
  import ProyectosHoy from './ProyectosHoy.svelte';
  import RecursosHoy from './RecursosHoy.svelte';
  import { horaHoy } from './recursosHoyModelo';
  import TarjetaPlanVivo from './TarjetaPlanVivo.svelte';
  import { estadosDeFases } from './verificacionesHoyModelo';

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
  const proveedorIA = crearEstadoProveedorConversar();
  let ahora = $state(Date.now());
  onMount(() => {
    void proveedorIA.comprobar();
    const reloj = setInterval(() => { ahora = Date.now(); }, 1000);
    return () => clearInterval(reloj);
  });
  onDestroy(() => { proveedorIA.cancelarComprobacion(); });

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
  const sinActualizar = $derived(!!(proyectos.error || tareasUI.error));
  const cargando = $derived(!sinActualizar && (!proyectos.cargado || enEscritorio && !tareasUI.cargado));

  const corridas = $derived(fasesEnCurso(tareas).map(corrida => {
    const mision = corrida.fase.mision;
    const hito = mision ? agentes.hitos.get(mision) : undefined;
    const inicio = bitacora.datos[corrida.tarea.id]?.hitos
      .filter(h => h.tipo === 'iniciada' && h.fase === corrida.fase.id && h.mision === mision)
      .at(-1)?.fecha;
    return {
      ...corrida,
      clave: claveAvanceFase(corrida.tarea.id, corrida.fase.id),
      inicio: inicio ?? hito?.inicio ?? 0,
      fila: { tarea: corrida.tarea.id, fase: corrida.fase.id, grupo: 'curso' } satisfies FilaHoy,
    };
  }).sort((a, b) => b.inicio - a.inicio));

  const avances = observarAvancesHoy(() => corridas.length > 0);
  let supuestosRevisados = $state.raw(new Set<string>());
  let abiertasPorClave = $state.raw<Record<string, boolean>>({});

  function tarjetaAbierta(clave: string, pos: number) {
    return Object.hasOwn(abiertasPorClave, clave) ? abiertasPorClave[clave] : pos === 0;
  }
  function alternarTarjeta(clave: string, pos: number) {
    abiertasPorClave = { ...abiertasPorClave, [clave]: !tarjetaAbierta(clave, pos) };
  }
  function marcarSupuestosRevisados(clave: string) {
    const siguiente = new Set(supuestosRevisados);
    siguiente.add(clave);
    supuestosRevisados = siguiente;
  }

  const necesidades = $derived(necesitaDeVosHoy(tareas, cierres.datos, avances.porClave, supuestosRevisados));
  const siguienteFase = $derived(corridas.length ? null : siguienteFaseHoy(tareas));
  const lineaDia = $derived(lineaHoyAgrupada(tareas, bitacora.datos, cierres.datos, dia));

  const { recientes, ultima } = $derived(colaDeVerificaciones(tareas, bitacora.datos, dia));
  const verificadasHoyCount = $derived(recientes.filter(r => r.fecha >= marcaDiaria).length);
  const verificadas = $derived(recientes.map(cierre => ({
    ...cierre, fila: { tarea: cierre.tarea.id, fase: cierre.fase.id, grupo: 'verificada' } satisfies FilaHoy,
  })));

  const encabezado = $derived(
    estadoEncabezadoHoy(
      tareas,
      avances.porClave,
      necesidades.length || necesitan.length,
      !cargando && !sinActualizar && datos.motor !== false,
      activos,
    ),
  );
  const cifras = $derived(cifrasEncabezadoHoy(verificadasHoyCount, datos.usoHoy, datos.cuentasCuota, datos.ahora));

  const estados = $derived(estadosDeFases(tareas));
  let cuerpo: HTMLElement;
  observarFilasHoy(() => ({
    filas: [
      ...necesidades.map(n => ({ tarea: n.tarea.id, fase: n.fase?.id, grupo: 'decision' as const })),
      ...corridas.map(({ fila }) => fila),
      ...verificadas.map(({ fila }) => fila),
    ],
    estados,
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

  function irASupuestos(clave: string) {
    abiertasPorClave = { ...abiertasPorClave, [clave]: true };
    marcarSupuestosRevisados(clave);
    const destino = document.getElementById('en-curso');
    if (destino) desplazarHacia(destino, { bloque: 'start', margen: 8 });
  }
</script>

<div class="hoy vista-escritorio" data-recorrido="bandeja" bind:this={cuerpo} tabindex="-1" use:navegarFilas use:scrollSuave>
  <header class="encabezado">
    <div class="identidad">
      <Orbe estado={encabezado.orbe} tamano={40} decorativo />
      <div class="bienvenida">
        <div class="fila-saludo">
          <h2>{saludoHoy(new Date(ahora).getHours())}</h2>
          <time datetime={dia.toISOString()}>{fechaHoy(dia)}</time>
        </div>
        <p class="linea-estado" class:viva={encabezado.vivo}>
          <span>{encabezado.linea}</span>
          <span class="haz-linea" aria-hidden="true" use:brilloLinea={{ activo: encabezado.vivo }}></span>
        </p>
      </div>
    </div>

    <div class="cifras-encabezado" role="group" aria-label="Resumen del día">
      <button type="button" class="cifra-tarjeta" onclick={() => nav.irSeccion('terminadas-hoy')}>
        <small>Verificadas hoy</small>
        <strong use:contar={{ valor: cifras.verificadasHoy, entrada: true, cambios: true }}>{cifras.verificadasHoy}</strong>
      </button>

      <button type="button" class="cifra-tarjeta" onclick={() => nav.irSeccion('consumo')}>
        <small>Consumo del día</small>
        <strong class="cifra-linea">
          <span use:contar={{ valor: cifras.consumoLlamadas, entrada: true, cambios: true }}>{cifras.consumoLlamadas}</span>
          <span class="cifra-sub">{cifras.consumoDetalle}</span>
        </strong>
      </button>

      <button type="button" class="cifra-tarjeta cifra-cuota" onclick={() => nav.irSeccion('cuotas')} title={cifras.cuotaBaja?.detalle}>
        <small>{cifras.cuotaBaja ? `Cuota más baja · ${cifras.cuotaBaja.proveedor}` : 'Cuota más baja'}</small>
        {#if cifras.cuotaBaja}
          <div class="cuota-valor">
            <strong class:agotada={cifras.cuotaBaja.agotada}>
              <span use:contar={{ valor: cifras.cuotaBaja.restante, entrada: true, cambios: true }}>{cifras.cuotaBaja.restante}</span>%
            </strong>
            <span class="medidor-cuota" role="meter" aria-label={cifras.cuotaBaja.detalle} aria-valuemin={0} aria-valuemax={100} aria-valuenow={cifras.cuotaBaja.restante}>
              <span class="relleno-cuota" class:agotada={cifras.cuotaBaja.agotada} style:width={`${Math.max(0, Math.min(100, cifras.cuotaBaja.restante))}%`}></span>
            </span>
          </div>
          <small class="cuota-hora">{cifras.cuotaBaja.reinicio}</small>
        {:else}
          <strong>Sin dato</strong>
        {/if}
      </button>
    </div>
  </header>

  <div class="atajos" role="group" aria-label="Acciones rápidas">
    <button
      class="control-vista"
      class:primaria-vista={necesidades.length === 0 && corridas.length === 0}
      aria-keyshortcuts={esMac ? 'Meta+Shift+N' : 'Control+Shift+N'}
      onclick={nuevo}
    >
      <Icono nombre="mas" tamano={14} /> Nuevo proyecto <kbd>{esMac ? '⇧⌘N' : 'Ctrl+Mayús+N'}</kbd>
    </button>
    {#if importar}<button class="control-vista" onclick={importar}><Icono nombre="descargar" tamano={14} /> Importar de GitHub</button>{/if}
    <button class="control-vista" onclick={() => nav.irSeccion('bot-quimera')}><Icono nombre="chat" tamano={14} /> Conversar</button>
    <button class="control-vista" onclick={() => nav.irSeccion('navegador')}><Icono nombre="globo" tamano={14} /> Abrir navegador</button>
  </div>

  {#if sinActualizar}
    <p class="vacio" role="status">La cola está sin actualizar. <button class="control-vista" disabled={actualizando} onclick={actualizar}>Reintentar</button></p>
  {:else if cargando}
    <CargaEscritorio mensaje="Cargando tareas…" desde={inicioCarga} />
  {/if}

  {#if !cargando}
    <div class="grupos" use:entrarFilas={'cola'}>
      <div class="bandeja">
        {#if corridas.length}
          <section id="en-curso" aria-labelledby="titulo-en-curso">
            <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
            <h3 id="titulo-en-curso" tabindex="-1">Ahora en construcción</h3>
            <ul class="corridas">
              {#each corridas as { tarea, fase, indice, total, clave, inicio, fila }, pos (claveFilaHoy(fila))}
                {@const mision = fase.mision}
                {@const activosMision = mision ? agentes.porMision.get(mision) : undefined}
                {@const ultimo = mision ? agentes.ultimos.get(mision) : undefined}
                {@const viva = actividadHoy(mision ? agentes.corridas.get(mision) : undefined, inicio || undefined, ahora)}
                {@const agente = activosMision?.values().next().value}
                {@const modelo = modeloDeFase(fase, agente)}
                <TarjetaPlanVivo
                  {tarea}
                  {fase}
                  {indice}
                  {total}
                  {fila}
                  avance={avances.porClave.get(clave)}
                  tiempo={viva.tiempo}
                  {modelo}
                  abierta={tarjetaAbierta(clave, pos)}
                  supuestosRevisados={supuestosRevisados.has(clave)}
                  {proveedorIA}
                  alAlternar={() => alternarTarjeta(clave, pos)}
                  alAbrirFase={e => abrir(tarea, e, 'en-curso', fase.id)}
                  alMenu={e => menuFila(e, tarea, 'en-curso', fase.id, ultimo?.fallo?.causa)}
                  alRevisarSupuestos={() => marcarSupuestosRevisados(clave)}
                />
              {/each}
            </ul>
          </section>
        {:else}
          <section id="en-curso" class="que-sigue" aria-labelledby="titulo-que-sigue">
            <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
            <h3 id="titulo-que-sigue" tabindex="-1">Qué sigue</h3>
            {#if siguienteFase}
              <div class="tarjeta-siguiente">
                <div class="siguiente-info">
                  <small>{siguienteFase.tarea.proyecto.nombre} · Fase {siguienteFase.indice + 1} de {siguienteFase.total}</small>
                  <strong>{siguienteFase.fase.plan_fase?.titulo || siguienteFase.fase.criterio}</strong>
                  {#if siguienteFase.fase.plan_fase?.objetivo}
                    <p>{siguienteFase.fase.plan_fase.objetivo}</p>
                  {/if}
                </div>
                <div class="siguiente-acciones">
                  {#if siguienteFase.pausada}
                    <AccionObjetivoHoy tarea={siguienteFase.tarea} accion="Reanudar" />
                  {/if}
                  <button class="control-vista" onclick={e => abrirFase(siguienteFase.tarea, e, siguienteFase.fase.id)}>Ir a la fase</button>
                </div>
              </div>
            {:else}
              <div class="tarjeta-siguiente">
                <div class="siguiente-info">
                  <strong>Empezá un nuevo proyecto o retomá uno existente</strong>
                  <p>Definí el objetivo y el plan de fases para seguir cada paso en vivo desde acá.</p>
                </div>
                <div class="siguiente-acciones">
                  <button class="control-vista primaria-vista" use:relleno onclick={nuevo}>
                    <Icono nombre="mas" tamano={14} /> Nuevo proyecto
                  </button>
                </div>
              </div>
            {/if}
          </section>
        {/if}

        {#if necesidades.length}
          <section id="hoy" aria-labelledby="titulo-necesita">
            <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
            <h3 id="titulo-necesita" tabindex="-1">Necesita de vos</h3>
            <ul>
              {#each necesidades as item (item.id)}
                {@const filaDecision = { tarea: item.tarea.id, fase: item.fase?.id, grupo: 'decision' as const }}
                <li class="fila" data-origen-tarea={item.tarea.id} data-clave-hoy={claveFilaHoy(filaDecision)}>
                  <span class="destello" data-destello-hoy aria-hidden="true"></span>
                  <button
                    class="fila-escritorio objeto"
                    data-fila
                    use:superficieHover
                    onclick={e => item.tipo === 'supuestos' && item.fase
                      ? irASupuestos(claveAvanceFase(item.tarea.id, item.fase.id))
                      : abrir(item.tarea, e, 'hoy', item.fase?.id)}
                    oncontextmenu={e => menuFila(e, item.tarea, 'hoy', item.fase?.id, item.detalle)}
                  >
                    <span class="alerta" class:error={item.tipo === 'cierre_fallido'}><Icono nombre="alerta" tamano={16} /></span>
                    <span>
                      <strong>{item.titulo}</strong>
                      <small>{item.proyecto} · {item.detalle}</small>
                    </span>
                  </button>
                  <div class="accion-necesita">
                    {#if item.tipo === 'auditoria' && item.fase}
                      <ReauditarFase objetivo={item.tarea.id} fase={item.fase} compacto secundario />
                    {:else if item.tipo === 'pausada'}
                      <AccionObjetivoHoy tarea={item.tarea} accion="Reanudar" />
                    {:else if item.tipo === 'supuestos' && item.fase}
                      <button class="control-vista" onclick={() => irASupuestos(claveAvanceFase(item.tarea.id, item.fase!.id))}>Revisar</button>
                    {:else}
                      <button class="control-vista" onclick={e => abrir(item.tarea, e, 'hoy', item.fase?.id)}>{item.accion}</button>
                    {/if}
                  </div>
                </li>
              {/each}
            </ul>
          </section>
        {/if}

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
          <h3 id="hoy-linea">Tu día</h3>
          {#if bitacora.fallos.length}
            <p class="vacio" role="status">Parte de la actividad está sin actualizar. <button class="control-vista" onclick={bitacora.actualizar}>Reintentar</button></p>
          {/if}
          <ol class="linea">
            {#each lineaDia as fila (fila.id)}
              <li>
                <button
                  class="objeto fila-escritorio"
                  data-fila
                  onclick={e => fila.tipo === 'cierre' ? nav.irRecorrido(fila.tarea.proyecto.id) : abrirFase(fila.tarea, e, fila.fase)}
                  oncontextmenu={e => fila.tipo === 'cierre'
                    ? void menuEntidad(e, { tipo: 'proyecto', abrir: () => nav.irRecorrido(fila.tarea.proyecto.id) })
                    : menuFila(e, fila.tarea, 'hoy', fila.fase, fila.detalle)}
                >
                  <time datetime={new Date(fila.fecha).toISOString()}>{horaHoy.format(fila.fecha)}</time>
                  <span>
                    <strong>{fila.titulo}{fila.resumen ? ` · ${fila.resumen}` : ''}</strong>
                    <small>{fila.proyecto}</small>
                  </span>
                </button>
                {#if fila.tipo === 'fallida' && fila.detalle}
                  <small class="detalle-evento seleccionable">Por qué · {fila.detalle}</small>
                {/if}
              </li>
            {:else}
              <li class="vacio">{bitacora.cargando ? 'Consultando la bitácora…' : 'Sin eventos fechados hoy.'}</li>
            {/each}
          </ol>
        </section>
        <RecursosHoy {tareas} cuentas={datos.cuentasCuota} uso={datos.usoHoy} ahora={datos.ahora} {abrirFase} />
      </div>
    </div>
  {/if}
</div>

<style>
  .hoy { height: 100%; overflow: auto; container-type: inline-size; padding: 14px clamp(12px, 2.5vw, 24px) 24px; font-variant-numeric: tabular-nums; }
  .encabezado { display: grid; gap: 12px; padding: 5px 0 12px; }
  .identidad { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .bienvenida { min-width: 0; flex: 1; }
  .fila-saludo, .atajos { display: flex; align-items: center; gap: 5px 12px; flex-wrap: wrap; }
  h2 { font-size: 17px; margin: 0; }
  .bienvenida time, small, .vacio { color: var(--txt3); font-size: 12px; }

  .linea-estado {
    position: relative;
    display: inline-block;
    max-width: 100%;
    margin: 4px 0 0;
    color: var(--txt2);
    font-size: 13px;
    overflow: hidden;
    border-radius: var(--r-sm);
  }
  .linea-estado.viva { color: var(--txt); }
  .haz-linea {
    position: absolute;
    inset: 0;
    width: 45%;
    pointer-events: none;
    background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--pri) 26%, transparent), transparent);
    opacity: 0;
  }

  .cifras-encabezado {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 175px), 1fr));
    gap: 8px;
  }
  .cifra-tarjeta {
    display: grid;
    align-content: start;
    gap: 4px;
    padding: 9px 12px;
    border: 1px solid var(--linea);
    border-radius: var(--r-panel);
    background: var(--panel);
    color: var(--txt);
    text-align: start;
    font: inherit;
    cursor: pointer;
  }
  .cifra-tarjeta:hover { border-color: var(--linea2); }
  .cifra-tarjeta strong { font-size: 15px; font-weight: 650; }
  .cifra-linea { display: flex; align-items: baseline; gap: 6px; flex-wrap: wrap; }
  .cifra-sub { font-size: 12px; font-weight: 500; color: var(--txt2); }
  .cuota-valor { display: flex; align-items: center; gap: 8px; }
  .cuota-valor strong.agotada { color: var(--rojo); }
  .medidor-cuota {
    flex: 1;
    height: 5px;
    border-radius: var(--r-capsula);
    background: var(--campo);
    overflow: hidden;
  }
  .relleno-cuota {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--pri);
  }
  .relleno-cuota.agotada { background: var(--rojo); }
  .cuota-hora { font-size: 11px; color: var(--txt3); }

  .atajos { padding: 0 0 11px; gap: 5px; }
  .atajos button { display: inline-flex; align-items: center; gap: 5px; }
  kbd { font: inherit; font-size: 11px; color: var(--txt3); margin-inline-start: 4px; }

  .grupos { display: grid; gap: 10px 18px; }
  .bandeja, .registro { min-width: 0; }
  @container (min-width: 820px) { .grupos { grid-template-columns: minmax(0, 1.65fr) minmax(0, 1fr); } }
  section { border-top: 1px solid var(--linea); padding-block: 12px; }
  h3 { margin: 0 0 8px; font-size: 14px; font-weight: 650; scroll-margin-top: 8px; }
  ul, ol { margin: 0; padding: 0; list-style: none; }

  .corridas { display: grid; gap: 10px; }
  .tarjeta-siguiente {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding: 12px 14px;
    border: 1px solid var(--linea);
    border-radius: var(--r-panel);
    background: var(--panel);
  }
  .siguiente-info { flex: 1; min-width: 200px; display: grid; gap: 3px; }
  .siguiente-info p { margin: 2px 0 0; font-size: 12px; color: var(--txt2); }
  .siguiente-acciones { display: flex; align-items: center; gap: 6px; flex: none; }

  .fila, .objeto { display: flex; min-width: 0; gap: 8px; align-items: center; }
  .fila { position: relative; min-height: 38px; flex-wrap: wrap; isolation: isolate; }
  .fila + .fila, .linea li + li { border-top: 1px solid var(--linea); }
  .fila:has(button:focus-visible), .linea li:has(button:focus-visible) { background: var(--sel); }
  .fila > span:not(.destello), .objeto > span:last-child { display: grid; flex: 1; min-width: 0; gap: 2px; }
  .objeto { flex: 1; width: 100%; height: auto; min-height: 34px; padding: 4px; text-align: start; }
  .objeto:focus-visible { outline-offset: -2px; }
  strong { font-size: 13px; overflow-wrap: anywhere; }
  small { overflow-wrap: anywhere; }
  .alerta { color: var(--atn); flex: none; display: inline-flex; }
  .alerta.error { color: var(--rojo); }
  .accion-necesita { flex: none; }

  .destello { position: absolute; inset: 0; z-index: -1; opacity: 0; background: var(--atnf); pointer-events: none; }
  .verificada .destello { background: color-mix(in srgb, var(--ok) 18%, var(--panel)); }
  .linea time { min-width: 40px; align-self: start; margin-top: 2px; font-size: 11px; color: var(--txt3); }
  .detalle-evento { display: block; padding: 0 5px 5px 52px; }
  .vacio { margin: 0; padding: 3px 0; }
</style>
