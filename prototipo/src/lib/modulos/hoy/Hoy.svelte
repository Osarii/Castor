<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, chats, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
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
  import { brilloLinea, desplazarHacia, scrollSuave, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';
  import AccionObjetivoHoy from './AccionObjetivoHoy.svelte';
  import type { observarAgentes } from './agentesActivos.svelte';
  import { claveAvanceFase, observarAvancesHoy } from './avancesHoy.svelte';
  import { observarCierresHoy } from './cierresHoy.svelte';
  import { claveFilaHoy, type FilaHoy } from './colaHoyModelo';
  import CuotasHoySimple from './CuotasHoySimple.svelte';
  import { agruparTareas, fechaHoy, type IdSeccionHoy } from './hoyModelo';
  import {
    cuotasTarjetasHoy,
    encabezadoSimpleHoy,
    tarjetasProyectosHoy,
    textoConsumoLineaHoy,
    type TarjetaProyectoHoy,
  } from './hoySimpleModelo';
  import { actividadHoy, fasesEnCurso, saludoHoy } from './panoramaHoyModelo';
  import { corridasDemoPlanVivo, esAvanceDemo } from './planVivoDemoModelo';
  import { siguienteFaseHoy } from './planVivoHoyModelo';
  import { observarResumenHoy } from './resumenHoy.svelte';
  import TarjetaPlanVivo from './TarjetaPlanVivo.svelte';

  let { tareas, bitacora, agentes, activos, datos, nuevo }: {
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

  const marcaDiaria = $derived(new Date(ahora).setHours(0, 0, 0, 0));
  const dia = $derived(new Date(marcaDiaria));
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
  const proyectosConCorrida = $derived(new Set(corridas.map(c => c.tarea.proyecto.id)));
  const nombresProyectosDemo = $derived(
    new Set(corridasDemo.map(c => c.tarea.proyecto.nombre.trim().toLowerCase())),
  );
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
  const proyectosBento = $derived(
    tarjetasProyectos.filter(p =>
      !proyectosConCorrida.has(p.proyecto.id)
      && !nombresProyectosDemo.has(p.proyecto.nombre.trim().toLowerCase()),
    ),
  );
  const totalProyectosVisibles = $derived(
    tarjetasProyectos.length
      + corridasDemo.filter(c =>
        !tarjetasProyectos.some(p => p.proyecto.nombre.trim().toLowerCase() === c.tarea.proyecto.nombre.trim().toLowerCase()),
      ).length,
  );
  const necesitanCount = $derived(tarjetasProyectos.filter(p => p.necesitaDeVos).length);
  const siguienteFase = $derived(corridas.length ? null : siguienteFaseHoy(tareas));

  const tareasEncabezado = $derived(
    corridasDemo.length ? [...tareas, ...corridasDemo.map(c => c.tarea)] : tareas,
  );
  const encabezado = $derived(
    encabezadoSimpleHoy(
      tareasEncabezado,
      avances.porClave,
      necesitanCount,
      !cargando && !sinActualizar && datos.motor !== false,
      activos,
    ),
  );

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
      const titulo = destino?.querySelector<HTMLElement>('h3');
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

<div class="hoy vista-escritorio" data-recorrido="bandeja" tabindex="-1" use:navegarFilas use:scrollSuave>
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
  </header>

  {#if sinActualizar}
    <p class="vacio" role="status">
      La lista de proyectos está sin actualizar.
      <button class="control-vista" disabled={actualizando} onclick={actualizar}>Reintentar</button>
    </p>
  {:else if cargando}
    <CargaEscritorio mensaje="Cargando proyectos…" desde={inicioCarga} />
  {/if}

  {#if !cargando}
    <div class="contenido-hoy" use:entrarFilas={'cola'}>
      <section id="hoy" class="seccion-proyectos" aria-labelledby="titulo-proyectos">
        <div class="cabecera-seccion">
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Destino programático.) -->
          <h3 id="titulo-proyectos" tabindex="-1">
            Proyectos <span class="total-proyectos">{totalProyectosVisibles}</span>
          </h3>
          {#if necesitanCount > 0}
            <span class="aviso-necesitan">
              {necesitanCount === 1 ? '1 necesita de vos' : `${necesitanCount} necesitan de vos`}
            </span>
          {/if}
        </div>

        <ul class="bento-proyectos">
          {#if corridas.length}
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
          {:else}
            <li id="en-curso" class="tarjeta-que-sigue">
              <div class="que-sigue-cuerpo">
                <small class="que-sigue-etiqueta">Qué sigue</small>
                {#if siguienteFase}
                  <strong>{siguienteFase.tarea.proyecto.nombre} · Fase {siguienteFase.indice + 1} de {siguienteFase.total}</strong>
                  <p>{siguienteFase.fase.plan_fase?.titulo || siguienteFase.fase.criterio}</p>
                {:else}
                  <strong>Empezá un proyecto nuevo</strong>
                  <p>Definí el objetivo y el plan de fases para seguir cada paso en vivo desde acá.</p>
                {/if}
              </div>
              <div class="que-sigue-acciones">
                {#if siguienteFase}
                  {#if siguienteFase.pausada}
                    <AccionObjetivoHoy tarea={siguienteFase.tarea} accion="Reanudar" />
                  {/if}
                  <button type="button" class="control-vista" onclick={e => abrirFase(siguienteFase.tarea, e, siguienteFase.fase.id)}>
                    Ir a la fase
                  </button>
                {/if}
                <button
                  type="button"
                  class="control-vista"
                  class:primaria-vista={!siguienteFase}
                  aria-keyshortcuts={esMac ? 'Meta+Shift+N' : 'Control+Shift+N'}
                  onclick={nuevo}
                >
                  <Icono nombre="mas" tamano={14} /> Nuevo proyecto <kbd>{esMac ? '⇧⌘N' : 'Ctrl+Mayús+N'}</kbd>
                </button>
              </div>
            </li>
          {/if}

          {#each proyectosBento as p (p.proyecto.id)}
            {@const importacion = chats.contextos[p.proyecto.id]?.importacion}
            <li
              class="tarjeta-proyecto"
              class:necesita={p.necesitaDeVos}
              data-categoria={p.categoria}
              use:superficieHover
            >
              <div class="proyecto-cabecera">
                <button
                  type="button"
                  class="proyecto-nombre"
                  data-fila
                  onclick={() => nav.irProyecto(p.proyecto.id)}
                  oncontextmenu={e => void menuEntidad(e, {
                    tipo: 'proyecto',
                    abrir: () => nav.irProyecto(p.proyecto.id),
                    ruta: p.proyecto.repo,
                    urlGithub: importacion?.url,
                  })}
                >
                  <strong>{p.proyecto.nombre}</strong>
                </button>
                <PastillaEstado estado={p.estadoPastilla} texto={p.etiquetaEstado} />
              </div>

              <p class="proyecto-razon">
                <span>{p.razon}</span>
                {#if p.fecha}
                  <small class="tiempo-relativo"> · {fechaRelativa(p.fecha, ahora)}</small>
                {/if}
              </p>

              <div class="proyecto-pie">
                {#if p.accion === 'Volver a auditar' && p.tarea && p.fase}
                  <ReauditarFase objetivo={p.tarea.id} fase={p.fase} compacto secundario />
                {:else if p.accion === 'Reanudar' && p.tarea}
                  <AccionObjetivoHoy tarea={p.tarea} accion="Reanudar" />
                {:else}
                  <button type="button" class="control-vista" onclick={e => ejecutarAccionProyecto(p, e)}>
                    {p.accion}
                  </button>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
      </section>

      <CuotasHoySimple cuotas={cuotasVisibles} {consumoLinea} />
    </div>
  {/if}
</div>

<style>
  .hoy {
    height: 100%;
    overflow: auto;
    container-type: inline-size;
    padding: 18px clamp(14px, 3vw, 28px) 28px;
    font-variant-numeric: tabular-nums;
  }

  .encabezado {
    padding: 2px 0 16px;
  }
  .identidad {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .bienvenida {
    min-width: 0;
    flex: 1;
  }
  .fila-saludo {
    display: flex;
    align-items: baseline;
    gap: 6px 12px;
    flex-wrap: wrap;
  }
  h2 {
    font-size: 18px;
    font-weight: 650;
    margin: 0;
    color: var(--txt);
  }
  .bienvenida time,
  .vacio {
    color: var(--txt3);
    font-size: 12px;
  }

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
  .linea-estado.viva {
    color: var(--txt);
  }
  .haz-linea {
    position: absolute;
    inset: 0;
    width: 45%;
    pointer-events: none;
    background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--pri) 26%, transparent), transparent);
    opacity: 0;
  }

  .contenido-hoy {
    display: grid;
    gap: 22px;
  }

  .seccion-proyectos {
    display: grid;
    gap: 12px;
    padding-top: 16px;
    border-top: 1px solid var(--linea);
  }
  .cabecera-seccion {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }
  h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 650;
    color: var(--txt);
    scroll-margin-top: 8px;
    display: inline-flex;
    align-items: baseline;
    gap: 7px;
  }
  .total-proyectos {
    font-size: 12px;
    font-weight: 500;
    color: var(--txt3);
  }
  .aviso-necesitan {
    font-size: 12px;
    font-weight: 550;
    color: var(--atn);
  }

  .bento-proyectos {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
  }
  @container (min-width: 580px) {
    .bento-proyectos {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .tarjeta-que-sigue,
    .bento-proyectos > :global(.plan-vivo) {
      grid-column: span 2;
    }
  }
  @container (min-width: 860px) {
    .bento-proyectos {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .tarjeta-que-sigue {
      grid-column: span 2;
    }
    .bento-proyectos > :global(.plan-vivo:not(.compacta)) {
      grid-column: span 2;
      grid-row: span 2;
    }
    .bento-proyectos > :global(.plan-vivo.compacta) {
      grid-column: span 2;
    }
  }

  .tarjeta-que-sigue {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 14px;
    padding: 16px 18px;
    border: 1px solid var(--linea2);
    border-radius: var(--r-panel);
    background: color-mix(in srgb, var(--panel) 84%, var(--campo));
    min-width: 0;
  }
  .que-sigue-cuerpo {
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  .que-sigue-etiqueta {
    font-size: 11px;
    font-weight: 600;
    color: var(--txt3);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .que-sigue-cuerpo strong {
    font-size: 14px;
    font-weight: 650;
    color: var(--txt);
    overflow-wrap: anywhere;
  }
  .que-sigue-cuerpo p {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
    line-height: 1.45;
  }
  .que-sigue-acciones {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .que-sigue-acciones button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  kbd {
    font: inherit;
    font-size: 11px;
    color: var(--txt3);
    margin-inline-start: 4px;
  }

  .tarjeta-proyecto {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    display: grid;
    grid-template-rows: auto 1fr auto;
    gap: 10px;
    padding: 14px 16px;
    border: 1px solid var(--linea);
    border-radius: var(--r-panel);
    background: var(--panel);
    min-width: 0;
  }
  .tarjeta-proyecto:hover {
    border-color: var(--linea2);
  }
  .tarjeta-proyecto.necesita {
    border-color: color-mix(in srgb, var(--linea2) 78%, var(--linea));
  }

  .proyecto-cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
    min-width: 0;
  }
  .proyecto-nombre {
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
  .proyecto-nombre strong {
    font-size: 13px;
    font-weight: 650;
    overflow-wrap: anywhere;
  }
  .proyecto-nombre:hover strong {
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .proyecto-razon {
    margin: 0;
    font-size: 12px;
    line-height: 1.45;
    color: var(--txt2);
    overflow-wrap: anywhere;
  }
  .tiempo-relativo {
    font-size: 12px;
    color: var(--txt3);
    white-space: nowrap;
  }

  .proyecto-pie {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
  }

  .vacio {
    margin: 0;
    padding: 4px 0;
  }
</style>
