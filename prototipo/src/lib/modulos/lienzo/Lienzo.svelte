<script lang="ts">
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import ReauditarFase from '$lib/modulos/persistente/ReauditarFase.svelte';
  import { detalleAuditoria, medidasAuditoria, tituloAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
  import { flushSync, tick } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { abrirPestanaTarea, cargarProyectos, proyectos, tareasUI, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { abrirDesdeFila, abrirDesdeIcono } from '$lib/modulos/proyecto/movimientoProyecto';
  import { etiquetaEstadoTarea } from '$lib/modulos/persistente/modelo';
  import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import HazBorde from '$lib/ui/HazBorde.svelte';
  import { desfaseHaz, estadoHazProyecto, estiloHaz } from '$lib/ui/hazBordeModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { a, alternarMovimiento, cancelar, flip, porCuadro, prepararArrastre, relleno, type Movimiento } from '$lib/ui/movimiento';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import MenuProyecto from '../proyecto/MenuProyecto.svelte';
  import { abrirMenuProyecto } from '../proyecto/menuProyecto';
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import ProgresoProyecto from '$lib/ui/ProgresoProyecto.svelte';
  import { faseActual, progresoProyecto } from '../hoy/hoyModelo';
  import { alternaInspeccionProyecto, centroLienzo, curvaConexion, desplegarTarjetas, guardarPosiciones, leerPosiciones, rejillaProyectos, seguirPuntero, tipoConexion, type Punto } from './lienzoModelo';

  let { grupos, avances, agentes, nuevo, nuevaApp }: {
    grupos: Map<string, TareaVisible[]>; avances: Map<string, ReturnType<typeof progresoProyecto>>;
    agentes: ReadonlyMap<string, ReadonlyMap<string, AgenteTraza>>;
    nuevo: () => void; nuevaApp: () => void;
  } = $props();
  const navegacion = usarNavegacion();
  const almacen = {
    getItem: (k: string) => window.localStorage.getItem(k),
    setItem: (k: string, v: string) => window.localStorage.setItem(k, v),
  };
  let posiciones = $state.raw(leerPosiciones(almacen));
  let ancho = $state(0), alto = $state(0);
  let plano = $state<HTMLElement>(), mundo = $state<HTMLElement>();
  let elegido = $state<string | null>(null);
  let ramasAbiertas = $state(false);
  let entradaRamas = $state(true);
  let arrastrando = $state(false);
  let desplazamiento = $state.raw<Punto>({ x: 0, y: 0 });
  let desplazamientoPrevio: Punto = { x: 0, y: 0 };
  const tamano = $derived({ ancho, alto });
  const rejilla = $derived(rejillaProyectos(proyectos.lista.map(p => p.id), ancho, posiciones));
  const centro = $derived(centroLienzo(tamano));
  const fases = $derived((grupos.get(elegido ?? '') ?? []).flatMap(t => t.objetivo.tareas.map((fase, i) =>
    ({ id: JSON.stringify([t.id, fase.id]), fase, tarea: t, numero: i + 1 }))));
  const delegados = $derived(fases.flatMap(({ id, fase }) => fase.estado === 'en_curso' && fase.mision
    ? [...(agentes.get(fase.mision) ?? [])].map(([clave, agente]) => ({ id: JSON.stringify([id, clave]), agente })) : []));
  const destinos = $derived(desplegarTarjetas(fases.length + delegados.length, tamano));
  const conexiones = $derived([...fases.map(({ id, fase }) => ({ id, tipo: tipoConexion(fase) })),
    ...delegados.map(({ id }) => ({ id, tipo: 'progreso' }))]);
  const nodos = new Map<string, HTMLElement>();
  let movimiento: Movimiento | undefined;
  let turno = 0;
  let omitirClick = false;

  const trasladar = ({ x, y }: Punto) => `translate3d(${x}px, ${y}px, 0)`;
  function registrar(nodo: HTMLElement, id: string) {
    nodos.set(id, nodo);
    return { destroy: () => nodos.delete(id) };
  }
  function puntoVisible() {
    const rect = elegido && nodos.get(elegido)?.getBoundingClientRect();
    return rect ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : undefined;
  }
  function efectoRama(i: number) {
    return { vars: { escala: .5, opacidad: 0 }, dur: .62, durSalida: .24, retraso: i * .055,
      curva: 'resorte' as const, pivote: puntoVisible, habilitado: () => entradaRamas };
  }
  const efectoOtros = { vars: { escala: .96, opacidad: 0 }, dur: .25, durSalida: .25, habilitado: () => entradaRamas };

  function colocar(id: string, punto: Punto) {
    posiciones = new Map(posiciones).set(id, punto);
    guardarPosiciones(posiciones, almacen);
  }

  // La posición de la rejilla se conserva durante la inspección, incluso al arrastrar la copia centrada.
  let raizInspeccion = $state.raw<Punto | null>(null);
  const posicionRaiz = $derived(raizInspeccion ?? centro);

  async function inspeccionar(id: string | null, puntero: boolean, devolverFoco = false) {
    if (!elegido && !id) return;
    if (gesto) finalizar();
    const actual = elegido;
    const secuencia = ++turno;
    const anterior = actual && nodos.get(actual);
    flushSync(() => { entradaRamas = puntero; });
    if (actual) {
      flushSync(() => { ramasAbiertas = false; });
      if (puntero && !movimientoReducido()) await new Promise(resolve => setTimeout(resolve, 240));
      if (secuencia !== turno) return;
      const restablecer = () => flushSync(() => {
        elegido = null; raizInspeccion = null; desplazamiento = desplazamientoPrevio;
      });
      if (puntero && anterior) {
        movimiento = flip(anterior, restablecer, { dur: .5, soloTrasladar: true });
        if (id) await movimiento.terminado;
      } else { if (anterior) cancelar(anterior); restablecer(); }
      if (secuencia !== turno) return;
      if (devolverFoco && !id) nodos.get(actual)?.querySelector('button')?.focus({ preventScroll: true });
    }
    if (!id) return;
    await tick();
    if (secuencia !== turno || !rejilla.has(id)) return;
    const nodo = nodos.get(id);
    desplazamientoPrevio = desplazamiento;
    const seleccionar = () => flushSync(() => { elegido = id; desplazamiento = { x: 0, y: 0 }; });
    if (puntero && nodo) {
      movimiento = flip(nodo, seleccionar, { dur: .5, soloTrasladar: true });
      await movimiento.terminado;
    } else { if (nodo) cancelar(nodo); seleccionar(); }
    if (secuencia === turno) {
      ramasAbiertas = true;
      if (!puntero) nodos.get(id)?.querySelector('button')?.focus({ preventScroll: true });
    }
  }

  function abrirProyecto(id: string, e: MouseEvent | KeyboardEvent) {
    abrirDesdeIcono(navegacion.nav, id, e, `[data-proyecto-lienzo="${CSS.escape(id)}"]`, 'lienzo');
    navegacion.irProyecto(id);
  }

  $effect(() => {
    const id = elegido;
    if (id && !rejilla.has(id)) queueMicrotask(() => { if (elegido === id) void inspeccionar(null, false); });
  });

  type Gesto = {
    puntero: number; inicio: Punto; muestra: Punto; inicial: Punto; id?: string;
    nodo: HTMLElement; tarjeta?: HTMLElement; lineas: SVGPathElement[]; destinos: Punto[]; movio: boolean;
  };
  let gesto: Gesto | undefined;

  const cuadro = porCuadro(() => {
    if (!gesto?.movio) return;
    const { nodo, lineas, destinos, inicial, inicio, muestra } = gesto;
    const { x, y } = seguirPuntero(inicial, inicio, muestra);
    nodo.style.transform = gesto.id
      ? `${trasladar({ x, y })} translate(-50%, -50%)` : trasladar({ x, y });
    lineas.forEach((linea, i) => linea.setAttribute('d', curvaConexion({ x, y }, destinos[i])));
  });

  $effect(() => {
    const ubicaciones = destinos;
    const cantidad = conexiones.length;
    if (!gesto?.movio || !gesto.id || gesto.id !== elegido || !plano || !cantidad) return;
    gesto.lineas = [...plano.querySelectorAll<SVGPathElement>('path[data-conexion]')];
    gesto.destinos = ubicaciones;
    cuadro.pedir();
  });

  let liberarArrastre: (() => void) | undefined;

  function empezar(e: PointerEvent) {
    if (!plano || !mundo || gesto || e.button !== 0 || e.defaultPrevented) return;
    const objetivo = e.target as HTMLElement;
    const tarjeta = objetivo.closest<HTMLElement>('[data-proyecto-lienzo]');
    if (!tarjeta && objetivo.closest('button')) return;
    const id = tarjeta?.dataset.proyectoLienzo;
    const nodo = (id && nodos.get(id)) || mundo;
    const inicial = id ? (id === elegido ? posicionRaiz : rejilla.get(id)!) : desplazamiento;
    gesto = { puntero: e.pointerId, inicio: { x: e.clientX, y: e.clientY }, muestra: { x: e.clientX, y: e.clientY },
      inicial, id, nodo, tarjeta: tarjeta ?? undefined, movio: false,
      lineas: id && id === elegido ? [...plano.querySelectorAll<SVGPathElement>('path[data-conexion]')] : [],
      destinos: nodo === mundo ? [] : destinos };
  }
  function mover(e: PointerEvent) {
    if (!plano || !mundo || !gesto || e.pointerId !== gesto.puntero) return;
    const g = gesto;
    g.muestra = { x: e.clientX, y: e.clientY };
    if (!g.movio && Math.hypot(g.muestra.x - g.inicio.x, g.muestra.y - g.inicio.y) >= 5) {
      g.movio = true;
      arrastrando = true;
      const visible = g.nodo.getBoundingClientRect();
      if (g.id) {
        const origen = mundo.getBoundingClientRect();
        g.inicial = { x: visible.left - origen.left + visible.width / 2, y: visible.top - origen.top + visible.height / 2 };
      }
      cancelar(g.nodo);
      plano.setPointerCapture(e.pointerId);
      liberarArrastre = prepararArrastre(g.nodo);
      if (g.tarjeta && !movimientoReducido()) a(g.tarjeta, { escala: 1.04 }, { dur: .22, curva: 'resorte' });
    }
    if (g.movio) cuadro.pedir();
  }
  function finalizar(e?: PointerEvent) {
    if (!gesto || e && e.pointerId !== gesto.puntero) return;
    const g = gesto;
    cuadro.aplicar();
    gesto = undefined;
    if (!g.movio) {
      if (e?.type === 'pointerup' && !g.id && !(e.target as Element).closest('button')) void inspeccionar(null, true);
      return;
    }
    liberarArrastre?.();
    arrastrando = false;
    liberarArrastre = undefined;
    const destino = seguirPuntero(g.inicial, g.inicio, g.muestra);
    if (g.id) {
      if (g.id === elegido) {
        raizInspeccion = destino;
        const anterior = rejilla.get(g.id) ?? centro;
        colocar(g.id, { x: anterior.x + destino.x - g.inicial.x, y: anterior.y + destino.y - g.inicial.y });
      } else colocar(g.id, destino);
    } else desplazamiento = destino;
    if (g.tarjeta && !movimientoReducido()) a(g.tarjeta, { escala: 1 }, { dur: .36, curva: 'resorte' });
    else if (g.tarjeta) { cancelar(g.tarjeta); g.tarjeta.style.removeProperty('transform'); }
    omitirClick = true;
    setTimeout(() => { omitirClick = false; }, 0);
  }

  function teclas(e: KeyboardEvent) {
    if (e.defaultPrevented || tareasUI.buscarAbierto || document.querySelector('[aria-modal="true"], dialog[open]') || !plano?.closest('main')?.contains(document.activeElement)) return;
    if (e.key === 'Escape' && elegido) {
      e.preventDefault(); e.stopPropagation(); void inspeccionar(null, false, true);
    }
  }
  function ambienteTeclas(e: KeyboardEvent) {
    if (e.target !== plano || e.metaKey || e.ctrlKey || e.altKey) return;
    const paso = { ArrowLeft: { x: 90, y: 0 }, ArrowRight: { x: -90, y: 0 },
      ArrowUp: { x: 0, y: 90 }, ArrowDown: { x: 0, y: -90 } }[e.key];
    if (!paso) return;
    e.preventDefault();
    desplazamiento = { x: desplazamiento.x + paso.x, y: desplazamiento.y + paso.y };
  }
  function alMoverFoco(e: FocusEvent) {
    const objetivo = e.target as HTMLElement;
    if (!plano || !objetivo.closest('[data-nodo-lienzo]') || !objetivo.matches(':focus-visible')) return;
    const caja = objetivo.getBoundingClientRect(), limites = plano.getBoundingClientRect();
    const dx = caja.left < limites.left ? limites.left - caja.left + 8 : caja.right > limites.right ? limites.right - caja.right - 8 : 0;
    const dy = caja.top < limites.top ? limites.top - caja.top + 8 : caja.bottom > limites.bottom ? limites.bottom - caja.bottom - 8 : 0;
    if (dx || dy) desplazamiento = { x: desplazamiento.x + dx, y: desplazamiento.y + dy };
  }
  $effect(() => () => { turno++; cuadro.cancelar(); liberarArrastre?.(); movimiento?.matar(); });
</script>

<svelte:window onkeydowncapture={teclas} />

<section class="lienzo vista-escritorio" aria-label="Lienzo de proyectos">
  <BarraHerramientas titulo="Proyectos" subtitulo={proyectos.cargado ? `${numeroCR.format(proyectos.lista.length)} proyectos` : undefined}>
    {#if elegido}<button class="control-vista" onclick={e => void inspeccionar(null, e.detail > 0, true)}>Plegar <kbd>Esc</kbd></button>{/if}
    <button class="control-vista" onclick={nuevaApp}>Nueva app</button>
    <button class="control-vista primaria-vista" use:relleno onclick={nuevo}><Icono nombre="mas" /><EtiquetaRodante>Nuevo proyecto</EtiquetaRodante></button>
  </BarraHerramientas>
  {#if !proyectos.lista.length}
    <div class="vacio-lienzo" data-momento-contenido>
      {#if proyectos.error}
        <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje}>
          <button class="control-vista" onclick={() => void cargarProyectos()}>Reintentar</button>
        </EstadoVacio>
      {:else if !proyectos.cargado}
        <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
      {:else}
        <EstadoVacio titulo="Todavía no hay proyectos" icono="nodo">
        </EstadoVacio>
      {/if}
    </div>
  {:else}
    {#if proyectos.error || tareasUI.error}<p class="aviso" role="status">Datos sin actualizar. Se muestra la última lectura.</p>{/if}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (El mapa recibe foco para desplazar el fondo con las flechas y sus tarjetas conservan controles nativos.) -->
    <div class="plano" data-momento-contenido role="application" aria-label="Mapa de proyectos. Arrastra el fondo o usa las flechas para desplazarte" tabindex="0"
      bind:this={plano} bind:clientWidth={ancho} bind:clientHeight={alto}
      onpointerdown={empezar} onpointermove={mover} onpointerup={finalizar} onpointercancel={finalizar}
      onlostpointercapture={finalizar} onpointerleave={e => { if (!gesto?.movio) finalizar(e); }}
      onkeydown={ambienteTeclas} onfocusin={alMoverFoco} use:navegarFilas>
      <div class="mundo" bind:this={mundo} style:transform={trasladar(desplazamiento)}>
        {#if ramasAbiertas}
          <div class="capa-lineas" transition:alternarMovimiento={{ vars: { opacidad: 0 }, dur: .25, durSalida: .18, habilitado: () => entradaRamas }}>
            <svg aria-hidden="true">
              {#each conexiones as conexion, i (conexion.id)}
                <path data-conexion class={conexion.tipo} d={curvaConexion(posicionRaiz, destinos[i])} />
              {/each}
            </svg>
          </div>
          {#each fases as { id, fase, tarea, numero }, i (id)}
            <div class="posicion rama" data-nodo-lienzo data-origen-tarea={tarea.id} style:transform={`${trasladar(destinos[i])} translate(-50%, -50%)`}>
              <button class="tarjeta-nodo fase" data-fila class:atencion={tipoConexion(fase) === 'atencion'}
                transition:alternarMovimiento|global={efectoRama(i)}
                title={fase.estado === 'auditoria_incompleta' ? detalleAuditoria(fase.motivo) : fase.criterio} aria-label={`Fase ${numeroCR.format(numero)} de ${tarea.titulo}, ${etiquetaEstadoTarea(fase.estado)}`}
                oncontextmenu={e => void menuEntidad(e, { tipo: 'fase', error: fase.motivo, abrir: () => abrirTareaTablero(tarea.proyecto.id, tarea.id, fase.id) })}
                onclick={e => {
                  abrirDesdeFila(navegacion.nav, tarea.id, e, true, 'lienzo');
                  abrirPestanaTarea(tarea.id);
                  abrirTareaTablero(tarea.proyecto.id, tarea.id, fase.id);
                }}>
                <strong><Icono nombre={fase.estado === 'verificada' ? 'check' : 'nodo'} /><span>{fase.criterio || fase.id}</span></strong>
                <small>Fase {numeroCR.format(numero)} · {fase.estado === 'auditoria_incompleta' ? tituloAuditoriaIncompleta(fase.motivo) : etiquetaEstadoTarea(fase.estado)}</small>
                {#if fase.estado === 'auditoria_incompleta' && medidasAuditoria(fase.motivo)}
                  <small>{medidasAuditoria(fase.motivo)}</small>
                {/if}
              </button>
              {#if fase.estado === 'auditoria_incompleta'}
                <div class="accion-auditoria"><ReauditarFase objetivo={tarea.id} {fase} compacto /></div>
              {/if}
            </div>
          {/each}
          {#each delegados as { id, agente }, i (id)}
            {@const j = fases.length + i}
            <div class="posicion rama" style:transform={`${trasladar(destinos[j])} translate(-50%, -50%)`}>
              <div class="tarjeta-nodo agente" transition:alternarMovimiento|global={efectoRama(j)}>
                <strong><Icono nombre="usuario" />{agente.nombre}</strong>
                <small>{agente.rol ?? 'Rol sin registrar'}</small>
              </div>
            </div>
          {/each}
        {/if}

        {#each proyectos.lista as proyecto (proyecto.id)}
          {@const seleccionada = elegido === proyecto.id}
          {@const punto = seleccionada ? posicionRaiz : rejilla.get(proyecto.id) ?? centro}
          {@const avance = avances.get(proyecto.id) ?? { hechas: 0, total: 0 }}
          {@const tareas = grupos.get(proyecto.id) ?? []}
          {@const fase = faseActual(tareas)}
          {@const estado = estadoHazProyecto(tareas)}
          {@const estilo = estiloHaz(estado)}
          <div class="posicion proyecto" class:seleccionada inert={elegido !== null && !seleccionada} use:registrar={proyecto.id} data-nodo-lienzo
            style:transform={`${trasladar(punto)} translate(-50%, -50%)`}>
            {#if !elegido || seleccionada}
              <div data-menu-proyecto transition:alternarMovimiento={efectoOtros}>
                <button class="tarjeta-nodo tarjeta-proyecto" data-fila data-proyecto-lienzo={proyecto.id} aria-expanded={seleccionada}
                  onclick={e => {
                    if (alternaInspeccionProyecto(e.detail, omitirClick)) void inspeccionar(seleccionada ? null : proyecto.id, e.detail === 1);
                  }}
                  ondblclick={e => { if (!omitirClick) abrirProyecto(proyecto.id, e); }}
                  oncontextmenu={e => enEscritorio ? void menuEntidad(e, { tipo: 'proyecto', ruta: proyecto.repo, abrir: () => abrirProyecto(proyecto.id, e) }) : abrirMenuProyecto(e)}
                  onkeydown={e => {
                    if (e.key === 'ContextMenu' || e.shiftKey && e.key === 'F10') abrirMenuProyecto(e);
                    else if (e.key === 'Enter') { e.preventDefault(); abrirProyecto(proyecto.id, e); }
                    else if (e.key === ' ') { e.preventDefault(); void inspeccionar(seleccionada ? null : proyecto.id, false); }
                  }}>
                  <strong title={proyecto.nombre}><ProgresoProyecto {...avance} /><span>{proyecto.nombre}</span></strong>
                  <small style:color={estilo?.color}>{fase >= 0 ? `Fase ${numeroCR.format(fase + 1)} de ${numeroCR.format(avance.total)}` : avance.total ? `${numeroCR.format(avance.hechas)} de ${numeroCR.format(avance.total)} verificadas` : 'Sin fases'}{estilo && estado !== 'terminado' ? ` · ${estilo.etiqueta}` : ''}</small>
                  {#if estilo}<HazBorde {estado} desfase={desfaseHaz(proyecto.id)} pausado={arrastrando} />{/if}
                </button>
                <div class="menu-proyecto"><MenuProyecto id={proyecto.id} nombre={proyecto.nombre} /></div>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  {/if}
</section>

<style>
  .lienzo { display:flex; flex-direction:column; height:100%; position:relative; }
  :global(html:not([data-daltonismo='rojo-verde'], [data-daltonismo='azul-amarillo'], [data-daltonismo='sin-color'])) .lienzo {
    --salvia-estado:color-mix(in srgb, var(--ok) 72%, #99ad75);
  }
  .plano { flex:1; min-height:0; overflow:clip; position:relative; isolation:isolate; touch-action:none; cursor:grab; background-color:var(--bg);
    background-image:radial-gradient(circle, var(--punto-lienzo) .5px, transparent .75px); background-size:18px 18px; }
  .plano:active { cursor:grabbing; }
  .mundo, .posicion, .capa-lineas { position:absolute; inset:0 auto auto 0; }
  .capa-lineas, svg { width:1px; height:1px; overflow:visible; pointer-events:none; }
  path { fill:none; stroke:var(--txt3); stroke-width:1; }
  path.pendiente { stroke-dasharray:3 5; }
  path.progreso { stroke:var(--progreso-tinta); }
  path.atencion { stroke:var(--atn); }
  path.error { stroke:var(--rojo); }
  .proyecto { width:192px; height:72px; z-index:2; }
  .proyecto.seleccionada { z-index:3; }
  .accion-auditoria { background:var(--tarjeta-vidrio); padding:4px; border-radius:var(--r-tarjeta); }
  .rama { width:152px; height:56px; z-index:1; }
  .tarjeta-nodo { width:100%; display:grid; align-content:center; gap:4px; text-align:start; border:1px solid var(--linea);
    border-radius:var(--r-tarjeta); background:var(--panel); box-shadow:var(--sombra-tarjeta); padding:8px 12px; color:var(--txt); }
  button.tarjeta-nodo:hover { background:var(--hover); }
  .tarjeta-proyecto { position:relative; height:72px; padding-inline-end:36px; }
  .menu-proyecto { position:absolute; inset:3px 3px auto auto; }
  .tarjeta-proyecto[aria-expanded='true'] { border-color:var(--focus-line); }
  .fase { height:56px; }
  .agente { width:max-content; max-width:100%; min-height:46px; margin:5px auto; }
  strong { display:flex; align-items:center; gap:7px; overflow:hidden; white-space:nowrap; font-size:var(--f-base); font-weight:650; }
  strong span { min-width:0; overflow:hidden; text-overflow:ellipsis; }
  strong :global(.ic) { flex:none; width:13px; height:13px; color:var(--txt2); }
  small { color:var(--txt2); font-size:var(--f-sec); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .fase.atencion small { color:var(--atn); }
  .vacio-lienzo { display:grid; flex:1; place-items:center; }
  .aviso { position:absolute; z-index:4; bottom:12px; left:12px; margin:0; padding:6px; background:var(--panel); color:var(--rojo); }
</style>
