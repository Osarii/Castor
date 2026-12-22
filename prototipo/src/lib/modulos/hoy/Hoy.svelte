<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { crearEstadoProveedorConversar } from '$lib/modulos/asistente/compositor/proveedorConversar.svelte';
  import { ultimoIntegrado } from '$lib/modulos/proyecto/cierre/recorridoModelo';
  import { abrirDesdeFila } from '$lib/modulos/proyecto/movimientoProyecto';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import type { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
  import { modeloDeFase } from '$lib/shell/armazonModelo';
  import type { usarBitacora } from '$lib/shell/bitacora.svelte';
  import type { usarDatosArmazon } from '$lib/shell/datosArmazon.svelte';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { seccionDeHoy } from '$lib/shell/navegacionModelo';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { desplazarHacia, scrollSuave } from '$lib/ui/movimiento';
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';
  import type { observarAgentes } from './agentesActivos.svelte';
  import { claveAvanceFase, observarAvancesHoy } from './avancesHoy.svelte';
  import { observarCierresHoy } from './cierresHoy.svelte';
  import { claveFilaHoy, type FilaHoy } from './colaHoyModelo';
  import CuotasHoySimple from './CuotasHoySimple.svelte';
  import { agruparTareas, type IdSeccionHoy } from './hoyModelo';
  import {
    cuotasTarjetasHoy,
    tarjetasProyectosHoy,
    textoConsumoLineaHoy,
    type TarjetaProyectoHoy,
  } from './hoySimpleModelo';
  import { actividadHoy, fasesEnCurso } from './panoramaHoyModelo';
  import { corridasDemoPlanVivo, esAvanceDemo } from './planVivoDemoModelo';
  import ListaProyectosHoy from './ListaProyectosHoy.svelte';
  import { observarPortadaHoy } from './observarPortada.svelte';
  import { candidatosHoy } from './portadaHoyModelo';
  import PortadaHoy from './PortadaHoy.svelte';
  import { observarResumenHoy } from './resumenHoy.svelte';
  import TarjetaPlanVivo from './TarjetaPlanVivo.svelte';

  let { tareas, bitacora, agentes, datos, nuevo }: {
    tareas: TareaVisible[];
    necesitan?: TareaVisible[];
    antiguas?: TareaVisible[];
    bitacora: ReturnType<typeof usarBitacora<ReturnType<typeof verificacionesDesdeBitacora>>>;
    agentes: ReturnType<typeof observarAgentes>;
    activos?: number;
    datos: ReturnType<typeof usarDatosArmazon>;
    nuevo: (evento: MouseEvent) => void;
    importar?: () => void;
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

  const grupos = $derived(agruparTareas(tareas));
  const idsCierres = $derived([...grupos.values()].flatMap(grupo => {
    const integrado = ultimoIntegrado(grupo);
    return integrado ? [integrado.id] : [];
  }).sort().join('\n'));
  const cierres = observarCierresHoy(() => idsCierres);
  const sinActualizar = $derived(!!(proyectos.error || tareasUI.error));
  const cargando = $derived(!sinActualizar && (!proyectos.cargado || enEscritorio && !tareasUI.cargado));

  const firmaObjetivos = $derived(tareas.map(t => `${t.id}:${t.firma}`).sort().join('\n'));
  const firmaCuotas = $derived(
    [...datos.cuentasCuota].map(([k, v]) => `${k}:${v.lectura?.recibidoEn ?? ''}`).sort().join('\n'),
  );
  const resumenRust = observarResumenHoy(() => firmaObjetivos, () => firmaCuotas);

  const corridasReales = $derived(fasesEnCurso(tareas).map(corrida => {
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

  const avances = observarAvancesHoy(() => corridasReales.length > 0);
  const inicioDemo = Date.now() - 45_000;
  const corridasDemo = $derived(
    typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__
      ? corridasDemoPlanVivo(avances.lista, new Set(corridasReales.map(c => c.clave)), inicioDemo)
      : [],
  );
  const corridas = $derived([...corridasReales, ...corridasDemo]);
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

  const tarjetasProyectos = $derived(
    tarjetasProyectosHoy(proyectos.lista, tareas, bitacora.datos, cierres.datos, resumenRust.porObjetivo),
  );
  const portada = observarPortadaHoy(() => candidatosHoy(tarjetasProyectos, ahora), () => firmaObjetivos);
  const idFoco = $derived(portada.datos?.foco?.id);
  const tareaFoco = $derived([...tareas, ...corridasDemo.map(c => c.tarea)].find(t => t.id === idFoco));
  const resumidos = $derived(new Map(portada.datos?.proyectos.map(p => [p.id, p])));
  // El proyecto de la portada no se repite en la lista.
  // Una pausa que eligió la persona no cuenta como algo que la necesita, igual que en la portada.
  const proyectosBento = $derived(tarjetasProyectos.filter(p => !idFoco || p.tarea?.id !== idFoco).map(p => {
    const resumen = p.tarea && resumidos.get(p.tarea.id);
    return resumen ? { ...p, necesitaDeVos: resumen.estado === 'atencion' } : p;
  }));
  const necesitanCount = $derived(proyectosBento.filter(p => p.necesitaDeVos).length);

  /** Objetivo cuyas fases en curso se ven con sus pasos y la caja para preguntar. */
  let viendo = $state<string>();
  const corridasVistas = $derived(corridas.filter(c => c.tarea.id === viendo));
  let hoy = $state<HTMLElement>();
  // Al terminar la fase se vuelve a la portada, y otra que empiece no abre el detalle por su cuenta.
  $effect(() => { if (viendo && !corridasVistas.length) viendo = undefined; });
  function verFase(objetivo: string, evento?: MouseEvent) {
    // Una fase sin seguimiento en vivo se abre en su tablero.
    if (!corridas.some(c => c.tarea.id === objetivo)) {
      const tarea = tareas.find(t => t.id === objetivo);
      if (tarea && evento) abrirFase(tarea, evento);
      return;
    }
    viendo = objetivo;
    void tick().then(() => {
      hoy?.scrollTo({ top: 0 });
      document.getElementById('titulo-fase-viva')?.focus({ preventScroll: true });
    });
  }
  function volver() {
    viendo = undefined;
    void tick().then(() => document.getElementById('titulo-portada')?.focus({ preventScroll: true }));
  }
  function tecla(evento: KeyboardEvent) {
    if (evento.key !== 'Escape' || evento.defaultPrevented || !corridasVistas.length) return;
    if (evento.target instanceof HTMLElement && evento.target.closest('textarea,input,select,dialog')) return;
    evento.preventDefault();
    volver();
  }

  const cuotasVisibles = $derived(cuotasTarjetasHoy(resumenRust.cuotas, datos.cuentasCuota, datos.ahora));
  const consumoLinea = $derived(textoConsumoLineaHoy(datos.usoHoy, datos.ahora));

  let actualizando = $state(false);
  $effect(() => {
    const seccion = seccionDeHoy(nav.nav.seccion);
    void nav.nav.solicitudHoy;
    if (!seccion || cargando) return;
    let vigente = true;
    void tick().then(() => {
      if (!vigente) return;
      const destino = document.getElementById(seccion) ?? document.getElementById('hoy');
      const titulo = destino?.querySelector<HTMLElement>('h2,h3');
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

  function abrirFase(tarea: TareaVisible, e: MouseEvent, fase?: string) {
    abrir(tarea, e, 'hoy', fase, true);
  }

  function ejecutarAccionProyecto(p: TarjetaProyectoHoy<TareaVisible>, e: MouseEvent) {
    if (p.accion === 'Ver recorrido') {
      nav.irRecorrido(p.proyecto.id);
    } else if (p.accion === 'Ir a la fase' && p.tarea) {
      abrirFase(p.tarea, e, p.fase?.id);
    } else {
      nav.irProyecto(p.proyecto.id);
    }
  }

  function menuFila(evento: MouseEvent, tarea: TareaVisible, seccion: IdSeccionHoy, fase?: string, error?: string | null) {
    void menuEntidad(evento, { tipo: 'fase', abrir: () => abrir(tarea, evento, seccion, fase), error: error ?? undefined });
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="hoy vista-escritorio" data-recorrido="bandeja" tabindex="-1" bind:this={hoy} use:navegarFilas use:scrollSuave>
  {#if sinActualizar}
    <p class="aviso-carga" role="status">
      La lista de proyectos está sin actualizar.
      <button class="control-vista" disabled={actualizando} onclick={actualizar}>Reintentar</button>
    </p>
  {:else if portada.error && !portada.datos}
    <p class="aviso-carga" role="status">Quimera no pudo leer el avance de los proyectos. Lo vuelve a intentar en unos segundos.</p>
  {:else if cargando || !portada.datos}
    <CargaEscritorio mensaje="Cargando proyectos…" desde={inicioCarga} />
  {/if}

  {#if !cargando && corridasVistas.length}
    <section class="fase-viva" aria-labelledby="titulo-fase-viva">
      <header>
        <button type="button" class="control-vista" onclick={volver}>Volver a Hoy</button>
        <h2 id="titulo-fase-viva" tabindex="-1">{corridasVistas[0].tarea.proyecto.nombre}</h2>
        <PastillaEstado estado="en_curso" texto="En marcha" />
      </header>
      <ul>
        {#each corridasVistas as { tarea, fase, indice, total, clave, inicio, fila }, pos (claveFilaHoy(fila))}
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
            alAbrirFase={e => {
              const av = avances.porClave.get(clave);
              if (typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__ && esAvanceDemo(av)) {
                const real = proyectos.lista.find(
                  p => p.nombre.trim().toLowerCase() === tarea.proyecto.nombre.trim().toLowerCase(),
                );
                if (real) nav.irProyecto(real.id);
                else alternarTarjeta(clave, pos);
                return;
              }
              abrir(tarea, e, 'en-curso', fase.id);
            }}
            alMenu={e => menuFila(e, tarea, 'en-curso', fase.id, ultimo?.fallo?.causa)}
            alRevisarSupuestos={() => marcarSupuestosRevisados(clave)}
          />
        {/each}
      </ul>
    </section>
  {:else if !cargando && portada.datos}
    <PortadaHoy
      portada={portada.datos}
      nombre={tareaFoco?.proyecto.nombre ?? portada.datos.foco?.titulo ?? ''}
      alVerFase={() => idFoco && verFase(idFoco)}
      alRevisar={e => tareaFoco && abrirFase(tareaFoco, e, portada.datos?.foco?.aviso?.fase)}
      alNuevo={nuevo}
      alConversar={() => nav.irSeccion('bot-quimera')}
      alMenu={e => tareaFoco && menuFila(e, tareaFoco, 'hoy', portada.datos?.foco?.aviso?.fase)}
    />
    <div class="contenido-hoy">
      <ListaProyectosHoy proyectos={proyectosBento} total={tarjetasProyectos.length} {resumidos} {ahora} necesitan={necesitanCount}
        alVerFase={verFase} alAccion={ejecutarAccionProyecto} />
      <CuotasHoySimple cuotas={cuotasVisibles} {consumoLinea} />
    </div>
  {/if}
</div>

<style>
  .hoy {
    height: 100%;
    overflow: auto;
    container-type: inline-size;
    background: var(--hoy-fondo);
    font-variant-numeric: tabular-nums;
  }

  .aviso-carga { margin:0; padding:16px 28px; color:var(--txt3); font-size:12px; }
  .fase-viva { display:grid; gap:18px; padding:22px clamp(18px, 4cqi, 48px) 32px; }
  .fase-viva header { display:flex; align-items:center; gap:14px; flex-wrap:wrap; }
  .fase-viva h2 { margin:0; color:var(--hoy-titulo); font-size:clamp(22px, 3cqi, 32px); font-weight:700; letter-spacing:-.02em; outline:none; }
  .fase-viva ul { display:grid; gap:14px; margin:0; padding:0; list-style:none; }

  .contenido-hoy { display:grid; grid-template-columns:minmax(0, 1fr) 300px; align-items:start; gap:32px 56px; padding:26px clamp(20px, 5cqi, 64px) 32px clamp(20px, 3.6cqi, 48px); }
  @container (max-width: 860px) { .contenido-hoy { gap:32px 36px; grid-template-columns:minmax(0, 1fr) 240px; } }
  @container (max-width: 680px) { .contenido-hoy { grid-template-columns:minmax(0, 1fr); } }
</style>
