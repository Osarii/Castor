<script lang="ts">
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';

  import { lenguajeLlano } from '$lib/modulos/persistente/hechosActividadModelo';
  import { tick, untrack } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { resumenTraza, type SpanTraza } from '$lib/modulos/persistente/trazaModelo';
  import Icono from './Icono.svelte';
  import DetalleTecnicoTraza from './DetalleTecnicoTraza.svelte';
  import EtiquetaAgenteTraza from './EtiquetaAgenteTraza.svelte';
  import { ALTO_FILA, formatoDuracion, limitar, marcasTiempo, ordenarFilas, pintarFila, reproducirHitos, ventanaTraza } from './trazaTiempo';

  let { spans, corrida, activa, detenida = false, vacioTexto }: {
    spans: SpanTraza[]; corrida: string; activa: boolean; detenida?: boolean; vacioTexto: string;
  } = $props();
  const idDetalle = $props.id();
  const formatoTokens = new Intl.NumberFormat('es-CR');
  const iconos: Record<SpanTraza['kind'], NombreIcono> = { agent: 'agente', model: 'modelo', tool: 'herramienta', io: 'codigo' };
  const filas = $derived(ordenarFilas(spans));
  const total = $derived(spans.reduce((max, s) => Math.max(max, s.end), 0));
  const hitos = $derived([...new Set(spans.flatMap(span => [span.start, span.end]))].sort((a, b) => a - b));
  const llamadas = $derived(spans.filter(s => s.parentId).length);
  const agentes = $derived([...new Set(spans.flatMap(s => s.agente ? [s.agente.nombre] : []))]);
  const resumen = $derived(resumenTraza(spans));
  let anchoEje = $state(600);
  // Una marca cada ~80 px: en columnas angostas se muestran menos para que no se pisen.
  const marcas = $derived(marcasTiempo(total, Math.max(1, Math.min(6, Math.floor(anchoEje / 80)))));
  let manual = $state(false);
  let posicion = $state(0);
  let reproduciendo = $state(false);
  let seleccionado = $state<string>();
  let lista = $state<HTMLDivElement>();
  let riel = $state<HTMLDivElement>();
  let scroll = $state(0);
  let alto = $state(0);
  let seguirFinal = true;
  let omitirClic = false;
  const tiempo = $derived(manual ? limitar(posicion, total) : total);
  const ventana = $derived(ventanaTraza(filas.length, scroll, alto));
  const visibles = $derived(filas.slice(ventana.desde, ventana.hasta));
  const detalle = $derived(seleccionado ? spans.find(s => s.id === seleccionado) : undefined);

  function porcentaje(ms: number) { return `${limitar(ms / (total || 1), 1) * 100}%`; }
  function desplazar() {
    if (!lista) return;
    scroll = lista.scrollTop;
    seguirFinal = lista.scrollHeight - scroll - lista.clientHeight <= 2;
  }
  $effect(() => {
    const cantidad = filas.length;
    const vista = lista;
    if (!vista || !cantidad || !activa || manual || !seguirFinal) return;
    vista.scrollTop = cantidad * ALTO_FILA;
    scroll = vista.scrollTop;
  });

  function mover(ms: number) {
    reproduciendo = false;
    manual = true;
    posicion = limitar(ms, total);
  }

  function alternar() {
    if (reproduciendo) { reproduciendo = false; return; }
    if (movimientoReducido()) { mover(total); return; }
    mover(tiempo >= total ? 0 : tiempo);
    reproduciendo = true;
  }

  $effect(() => {
    if (!reproduciendo || movimientoReducido()) return;
    const cancelar = reproducirHitos(hitos, untrack(() => posicion), hito => posicion = hito, () => reproduciendo = false);
    function pausar() { if (document.hidden) reproduciendo = false; }
    document.addEventListener('visibilitychange', pausar);
    return () => {
      document.removeEventListener('visibilitychange', pausar);
      cancelar?.();
    };
  });

  function presente() {
    reproduciendo = false;
    manual = false;
    seguirFinal = true;
    riel?.focus();
  }

  function seleccionar(span: SpanTraza, evento: MouseEvent) {
    if (omitirClic && evento.detail) return;
    mover(span.start);
    seleccionado = seleccionado === span.id ? undefined : span.id;
  }

  function teclas(evento: KeyboardEvent) {
    const destinos: Record<string, number> = {
      ArrowRight: tiempo + total / 50, ArrowUp: tiempo + total / 50,
      ArrowLeft: tiempo - total / 50, ArrowDown: tiempo - total / 50,
      PageUp: tiempo + total / 5, PageDown: tiempo - total / 5, Home: 0, End: total,
    };
    if (!Object.hasOwn(destinos, evento.key)) return;
    evento.preventDefault();
    mover(destinos[evento.key]);
  }

  async function navegarFilas(evento: KeyboardEvent, indice: number) {
    if (!lista || !['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(evento.key)) return;
    evento.preventDefault();
    const siguiente = evento.key === 'Home' ? 0 : evento.key === 'End' ? filas.length - 1
      : limitar(indice + (evento.key === 'ArrowDown' ? 1 : -1), filas.length - 1);
    const y = siguiente * ALTO_FILA;
    if (y < lista.scrollTop) lista.scrollTop = y;
    else if (y + ALTO_FILA > lista.scrollTop + alto) lista.scrollTop = y + ALTO_FILA - alto;
    desplazar();
    await tick();
    lista?.querySelector<HTMLButtonElement>(`[data-indice="${siguiente}"]`)?.focus({ preventScroll: true });
  }

  function arrastrable(nodo: HTMLElement, fila = false) {
    let puntero: number | undefined, inicial = 0, arrastro = false;
    function buscar(evento: PointerEvent) {
      const rect = nodo.getBoundingClientRect();
      if (rect.width > 0) mover(((evento.clientX - rect.left) / rect.width) * total);
    }
    function inicio(evento: PointerEvent) {
      if (evento.button !== 0 || !evento.isPrimary) return;
      omitirClic = false;
      puntero = evento.pointerId;
      inicial = evento.clientX;
      arrastro = false;
      nodo.setPointerCapture(puntero);
      if (!fila) {
        nodo.focus();
        buscar(evento);
      }
    }
    function movimiento(evento: PointerEvent) {
      if (evento.pointerId !== puntero) return;
      arrastro ||= Math.abs(evento.clientX - inicial) >= 4;
      if (!fila || arrastro) buscar(evento);
    }
    function fin(evento: PointerEvent) {
      if (evento.pointerId !== puntero) return;
      puntero = undefined;
      if (fila && arrastro) {
        omitirClic = true;
        setTimeout(() => omitirClic = false, 0);
      }
    }
    const eventos = { pointerdown: inicio, pointermove: movimiento, pointerup: fin, pointercancel: fin, lostpointercapture: fin } as const;
    for (const tipo of Object.keys(eventos) as (keyof typeof eventos)[]) nodo.addEventListener(tipo, eventos[tipo]);
    return { destroy() {
      for (const tipo of Object.keys(eventos) as (keyof typeof eventos)[]) nodo.removeEventListener(tipo, eventos[tipo]);
    } };
  }

  $effect(() => {
    if (movimientoReducido()) untrack(() => { reproduciendo = false; });
  });
</script>

<div class="tarjeta traza" style:--fila={`${ALTO_FILA}px`} style:--cursor={porcentaje(tiempo)}>
  {#if spans.length === 0}
    <p class="vacio" role="status">{vacioTexto}</p>
  {:else}
    <header class="cabecera">
      <span class="punto" class:activo={activa} aria-hidden="true"></span>
      <strong>Actividad de la fase</strong>
      <span class="resumen" title={agentes.join(', ') || undefined}>
        {#if agentes.length}{agentes.length} {agentes.length === 1 ? 'agente' : 'agentes'} · {/if}
        {llamadas} {llamadas === 1 ? 'llamada' : 'llamadas'}
      </span>
      {#if resumen !== `${llamadas} ${llamadas === 1 ? 'llamada' : 'llamadas'}`}<span class="resumen acciones">{resumen}</span>{/if}
      <span class="chip" role="status">{#if activa && !detenida}<PuntoAgente estado="Trabajando" />{/if}{detenida ? 'Sondeo detenido' : activa ? 'En vivo' : 'Terminada'}</span>
    </header>
    <div class="regla columnas">
      <div class="eje regla-eje" bind:clientWidth={anchoEje} use:arrastrable aria-hidden="true">
        {#each marcas as marca (marca)}
          <span class="marca" style:left={porcentaje(marca)}>{formatoDuracion(marca)}</span>
        {/each}
        <i class="cursor rombo"></i>
      </div>
    </div>
    <div class="ventana" bind:this={lista} bind:clientHeight={alto} onscroll={desplazar} aria-label="Llamadas del agente">
      <div class="guias columnas" aria-hidden="true">
        <div class="eje">
          {#each marcas as marca (marca)}<i class="guia" style:left={porcentaje(marca)}></i>{/each}
          <i class="cursor"></i>
        </div>
      </div>
      <ol aria-label="Traza de la corrida">
        <li style:height={`${ventana.arriba}px`} aria-hidden="true"></li>
        {#each visibles as { span, nivel }, i (span.id)}
          {@const fila = pintarFila(span, tiempo, !manual)}
          <li aria-setsize={filas.length} aria-posinset={ventana.desde + i + 1}>
            <button type="button" class="fila columnas" class:seleccionada={seleccionado === span.id}
              class:acento={span.kind === 'agent' || span.kind === 'model'} data-estado={fila.estado}
              data-indice={ventana.desde + i} aria-expanded={seleccionado === span.id}
              aria-controls={seleccionado === span.id ? idDetalle : undefined}
              onclick={(evento) => seleccionar(span, evento)} onkeydown={(evento) => navegarFilas(evento, ventana.desde + i)}>
              <span class="nombre">
                <span class="accion" title={lenguajeLlano(span.label, 'Comprobación del proyecto')} style:--nivel={Math.min(nivel, 4)}>
                  {#if nivel}<span aria-hidden="true" class="sangria"></span>{/if}
                  <Icono nombre={iconos[span.kind]} />
                  <span class="ellipses">{lenguajeLlano(span.label, 'Comprobación del proyecto')}</span>
                  {#if span.attempt && span.attempt > 1}<small class="chip intento" aria-label={`Intento ${span.attempt}`}>×{span.attempt}</small>{/if}
                </span>
                {#if span.agente}<EtiquetaAgenteTraza agente={span.agente} />{/if}
              </span>
              <span class="eje tramo" use:arrastrable={true} aria-hidden="true">
                <span class="barra" style:left={porcentaje(span.start)} style:width={porcentaje(span.end - span.start)}>
                  <span class="relleno" style:transform={`scaleX(${fila.progreso})`}></span>
                </span>
              </span>
              <span class="resultado">
                {#if fila.estado === 'error'}<Icono nombre="alerta" />{:else if fila.estado === 'cached'}<Icono nombre="fijar" />{/if}
                <span class="solo-lector">{fila.estadoTexto}</span>
                {#if span.tokens != null}<span class="ellipses" title={fila.resultado}>{fila.resultado}</span>{/if}
                <span class="duracion">{fila.duracion}</span>
              </span>
            </button>
          </li>
        {/each}
        <li style:height={`${ventana.abajo}px`} aria-hidden="true"></li>
      </ol>
    </div>
    <div class="reproductor">
      <button class="play" type="button" onclick={alternar} disabled={!total} aria-label={reproduciendo ? 'Pausar traza' : 'Reproducir traza'}>
        <Icono nombre={reproduciendo ? 'pausa' : 'play'} />
      </button>
      <div bind:this={riel} class="riel" role="slider" aria-label="Tiempo de la traza" tabindex="0"
        aria-valuemin={0} aria-valuemax={total} aria-valuenow={Math.round(tiempo)} aria-valuetext={formatoDuracion(tiempo, true)}
        onkeydown={teclas} use:arrastrable>
        <span class="progreso"></span><span class="perilla"></span>
      </div>
      <span class="reloj">{formatoDuracion(tiempo, true)} / {formatoDuracion(total, true)}</span>
      {#if manual && activa}<button class="presente" type="button" onclick={presente}>Volver al presente</button>{/if}
    </div>
    {#if detalle}
      {#key detalle.id}
        {@const fila = pintarFila(detalle, detalle.end, true)}
        <section id={idDetalle} class="detalle" aria-label="Detalle de la acción">
          <h4>
            {lenguajeLlano(detalle.resumen ?? detalle.label, 'Comprobación del proyecto')}
            {#if detalle.agente}<EtiquetaAgenteTraza agente={detalle.agente} />{/if}
          </h4>
          <p>{fila.estadoTexto} · {formatoDuracion(detalle.end - detalle.start)} · {detalle.tokens == null ? 'Tokens sin registro' : `${formatoTokens.format(detalle.tokens)} tokens`}</p>
          <DetalleTecnicoTraza comando={detalle.comando} salida={detalle.salida} crudo={detalle.crudo ?? detalle.detail} />
        </section>
      {/key}
    {/if}
  {/if}
</div>

<style>
  .traza{--nombre:clamp(9rem,35%,13rem);--resultado:clamp(5rem,26%,11rem);container-type:inline-size;min-width:0;overflow:hidden;padding:0;background:var(--panel);border:1px solid var(--linea);color:var(--txt)}
  .cabecera,.reproductor{display:flex;align-items:center;flex-wrap:wrap;gap:8px;padding:8px 10px}
  .cabecera{border-bottom:1px solid var(--linea);font:var(--f-sec) var(--mono)}
  .punto{width:7px;height:7px;border-radius:50%;background:var(--txt2)}
  .punto.activo{background:var(--traza-en-curso)}
  .resumen,.chip,.reloj{color:var(--txt2)}
  .chip{border:1px solid var(--linea2);border-radius:var(--r-capsula);padding:2px 7px;margin-left:auto}
  .intento{margin-left:0;padding:0 4px;font:inherit}
  .columnas{display:grid;grid-template-columns:var(--nombre) minmax(0,1fr) var(--resultado);padding-inline:10px}
  .regla{height:28px;border-bottom:1px solid var(--linea);font:var(--f-micro,.625rem) var(--mono);color:var(--txt2)}
  .eje{position:relative;grid-column:2;min-width:0}
  .regla-eje,.tramo,.riel{cursor:ew-resize;touch-action:pan-y}
  .marca{position:absolute;bottom:0;transform:translateX(-50%);padding-bottom:5px;white-space:nowrap}
  .marca::after{content:'';position:absolute;bottom:0;left:50%;width:1px;height:3px;background:var(--linea2)}
  .ventana{position:relative;max-height:380px;overflow:auto;scrollbar-gutter:stable;overflow-anchor:none}
  .regla{overflow-y:hidden;scrollbar-gutter:stable}
  ol{position:relative;z-index:1;list-style:none;margin:0;padding:0}
  .guias{position:sticky;z-index:2;top:0;height:0;pointer-events:none}
  .guia,.cursor{position:absolute;top:0;height:380px;width:1px;background:var(--linea2);opacity:.45}
  .cursor{left:var(--cursor);height:380px;background:var(--pri);opacity:1;pointer-events:none}
  .regla .cursor{height:100%}
  .rombo::before{content:'';position:absolute;top:2px;left:-2px;width:5px;height:5px;background:var(--pri);transform:rotate(45deg)}
  .fila{width:100%;height:var(--fila);align-items:center;text-align:left;font:var(--f-sec) var(--mono);color:var(--txt)}
  .fila:hover,.fila.seleccionada{background:var(--hover)}
  .fila[data-estado='queued']{color:var(--txt2)}
  .accion,.resultado{position:relative;display:flex;align-items:center;gap:5px;min-width:0}
  .nombre{display:grid;grid-template-columns:minmax(0,1fr);align-content:center;justify-items:start;gap:2px;min-width:0;padding-inline:2px 6px}
  .accion{width:100%;padding-left:calc(var(--nivel) * 11px)}
  .sangria{position:absolute;inset:0 auto 0 0;width:calc(var(--nivel) * 11px);background:repeating-linear-gradient(to right,transparent 0 5px,var(--linea2) 5px 6px,transparent 6px 11px)}
  .resultado{justify-content:flex-end;padding-left:7px;color:var(--txt2);font-size:var(--f-micro,.625rem)}
  .nombre :global(.ic),.resultado :global(.ic){flex:none;width:14px;height:14px;color:var(--txt2)}
  .acento:not([data-estado='queued']) .nombre :global(.ic){color:var(--txt2)}
  .fila[data-estado='error'] .resultado :global(.ic),.fila[data-estado='error'] .duracion{color:var(--rojo)}
  .ellipses{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0}
  .duracion,.reloj{white-space:nowrap;font-variant-numeric:tabular-nums}
  .tramo{height:100%}
  .barra{position:absolute;top:calc(50% - 4px);height:8px;min-width:3px;overflow:hidden;border-radius:var(--r-capsula);background:var(--linea2)}
  .relleno{position:absolute;inset:0;transform-origin:left;background:var(--txt2)}
  .acento .relleno{background:var(--txt2)}
  [data-estado='cached'] .relleno{background:var(--txt3)}
  [data-estado='error'] .relleno{background:var(--rojo)}
  [data-estado='running'] .relleno{animation:pulso 1.5s ease-in-out infinite alternate}
  @keyframes pulso{to{opacity:.48}}
  .reproductor{border-top:1px solid var(--linea);font:var(--f-sec) var(--mono)}
  .play{display:grid;place-items:center;width:44px;height:44px;border-radius:50%;background:var(--boton-pri);color:var(--sobre-boton-pri)}
  .riel{position:relative;display:flex;align-items:center;flex:1 1 64px;min-height:36px}
  .riel::before,.progreso{content:'';position:absolute;inset-inline:0;height:4px;border-radius:var(--r-capsula);background:var(--linea2)}
  .progreso{right:auto;width:var(--cursor);background:var(--pri)}
  .perilla{position:absolute;left:var(--cursor);width:12px;height:12px;border:2px solid var(--panel);border-radius:50%;background:var(--pri);transform:translateX(-50%)}
  .presente{padding:4px 8px;border:1px solid var(--linea2);border-radius:var(--r-control);font:inherit}
  :is(button,.riel):focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px}
  .detalle,.vacio{padding:10px;margin:0;font-size:var(--f-sec)}
  .detalle{border-top:1px solid var(--linea);overflow-wrap:anywhere}
  .detalle h4{margin:0;font-size:inherit}
  .detalle p{margin:4px 0}
  .solo-lector{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
  @container (max-width:460px){.acciones,.resultado .ellipses,.marca:nth-of-type(even){display:none}}
  @media(prefers-reduced-motion:reduce){[data-estado='running'] .relleno{animation:none}}
  :global([data-estimulacion='reducida']) [data-estado='running'] .relleno{animation:none}
</style>
