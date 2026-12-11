<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { copiar, menuEntidad } from '$lib/shell/menuEntidad';
  import Icono from '$lib/ui/Icono.svelte';
  import { aparecer, cambio as cambioEstado } from '$lib/ui/movimiento';
  import { estabilizarHitos, limitarHitos, marcasVisibles } from './actividadVisibleModelo';
  import { funciones, puedeAnimar } from '$lib/ui/movimiento/curvas';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { llevar } from '$lib/ui/movimiento/motor';
  import { limitar, formatoDuracion } from '$lib/ui/trazaTiempo';
  import { tiempoVivo } from './corridaVivaModelo';
  import { agruparTrazaHumana, duracionHumana, formatoReproduccion, tiempoReproducido, type HitoTraza } from './trazaHumanaModelo';
  import { marcasDeRegla, porcentajeTraza, tiempoInterpolado, tramoVisible, type ResultadoTraza } from './trazaLineaTiempoModelo';
  import { falloTrazaLegible } from './textoHumanoModelo';
  import { clasificarFallo } from './clasificadorFalloModelo';
  import type { SpanTraza } from './trazaModelo';
  import ReglaTraza from './ReglaTraza.svelte';

  let { spans, activa, origenReloj, resultado, motivo, tokens, tokensParciales, visible, alVerRegistro, ocultarResumen = false }: {
    spans: readonly SpanTraza[]; activa: boolean; origenReloj?: number; resultado?: ResultadoTraza;
    motivo?: string | null; tokens?: number; tokensParciales: boolean; visible: () => boolean;
    alVerRegistro?: (registros: string[]) => void;
    ocultarResumen?: boolean;
  } = $props();

  const uid = $props.id();
  const formatoTokens = new Intl.NumberFormat('es-CR');
  const estados = { queued: 'Sin cierre registrado', running: 'En curso', ok: 'Terminada', error: 'Con error', cached: 'Desde caché' };
  let raiz: HTMLElement;
  let arbol = $state<HTMLElement>();
  let resaltado = $state<HTMLElement>();
  let ancho = $state(0);
  let foco = $state('');
  let seleccion = $state('');
  let apertura = $state.raw<Record<string, boolean>>({});
  let manual = $state<number>();
  let reproduciendo = $state(false);
  let finReproduccion = 0;
  let ultimoCuadro: number | undefined;
  let reloj = $state(0);
  let inicioVisual = $state(0);
  let finVisual = $state(0);
  let suavizado = $state(1);
  let cambio = 0;
  let lazo: ReturnType<typeof lienzoVisible> | undefined;
  let anterior = new Map<string, { start: number; end: number }>();
  let muestra = new Map<string, SpanTraza>();
  let desdeInicio = 0;
  let desdeFin = 0;
  let origenAnterior: number | undefined;
  const vistas = new Set<string>();
  let previos: HitoTraza[] = [];
  const hitos = $derived.by(() => {
    previos = estabilizarHitos(previos, limitarHitos(agruparTrazaHumana(spans, activa)));
    return previos;
  });
  const etapas = $derived(hitos.filter(hito => !hito.parentId));
  const etapaActiva = $derived(etapas.filter(etapa => etapa.status === 'running').at(-1));
  const etapaFallida = $derived(etapas.filter(etapa => etapa.status === 'error').at(-1));
  const estado = $derived(activa ? 'En curso' : resultado ?? (etapaFallida ? 'Con error'
    : etapas.some(etapa => etapa.status === 'queued') ? 'Sin cierre registrado' : 'Terminada'));
  const inicio = $derived(hitos.reduce((min, hito) => Math.min(min, hito.start), 0));
  const fin = $derived(hitos.reduce((max, hito) => Math.max(max, hito.end), inicio));
  const total = $derived(Math.max(0, finVisual - inicioVisual));
  const tiempo = $derived(manual === undefined ? total : limitar(manual - inicioVisual, total));
  const marcas = $derived(marcasDeRegla(total, ancho));
  const cabezal = $derived('clamp(0px, ' + porcentajeTraza(tiempo, total) + '%, 100% - 1px)');
  const detalle = $derived(hitos.find(hito => hito.id === seleccion));
  const disponibles = $derived(hitos.filter(hito => !hito.parentId || estaAbierta(hito.parentId)));
  const enfocada = $derived(disponibles.find(hito => hito.id === foco) ?? etapaActiva ?? etapas[0]);
  const falloGenerico = falloTrazaLegible();
  const diagnostico = $derived(motivo?.trim() ? clasificarFallo({ motivo, esFase: true }).causa : falloGenerico);
  const titulo = $derived(activa
    ? etapaActiva?.label ?? 'La corrida sigue en curso'
    : estado === 'Con error' ? 'La fase se detuvo. Por qué: ' + (motivo?.trim() ? diagnostico : etapaFallida?.fallo ?? falloGenerico)
    : estado === 'Terminada' ? 'La fase terminó bien en ' + duracionHumana(fin - inicio) : 'El motor no registró el cierre de la corrida');

  function enPrimerPlano() {
    return !document.hidden && document.hasFocus() && !document.documentElement.hasAttribute('data-ventana-inactiva');
  }

  function dibujar(instante: number, quieto: boolean) {
    reloj = activa && origenReloj !== undefined ? Math.max(fin, Date.now() - origenReloj) : fin;
    suavizado = quieto ? 1 : funciones.seleccion(limitar((instante - cambio) / 200, 1));
    inicioVisual = tiempoInterpolado(desdeInicio, inicio, suavizado);
    finVisual = tiempoInterpolado(desdeFin, reloj, suavizado);
    if (reproduciendo && manual !== undefined) {
      if (quieto) {
        manual = finReproduccion;
      } else if (ultimoCuadro !== undefined) {
        const delta = instante - ultimoCuadro;
        if (delta <= 150) manual = inicio + tiempoReproducido(manual - inicio, delta, finReproduccion - inicio);
      }
      ultimoCuadro = instante;
      if (manual >= finReproduccion) pausar();
    }
  }

  $effect(() => {
    lazo = lienzoVisible(raiz, () => {
      if (!visible() || !enPrimerPlano()) { ultimoCuadro = undefined; return false; }
      const quieto = !puedeAnimar(raiz);
      dibujar(performance.now(), quieto);
      return !quieto && (reproduciendo || !activa && suavizado < 1);
    });
    function volver() { ultimoCuadro = undefined; if (enPrimerPlano()) lazo?.pedir(); }
    const focoVentana = new MutationObserver(volver);
    focoVentana.observe(document.documentElement, { attributes: true, attributeFilter: ['data-ventana-inactiva'] });
    window.addEventListener('focus', volver);
    window.addEventListener('blur', volver);
    document.addEventListener('visibilitychange', volver);
    // En vivo basta un reloj por segundo; no recalcular todas las marcas a 60 Hz.
    const relojVivo = setInterval(() => { if (activa && visible() && enPrimerPlano()) lazo?.pedir(); }, 1000);
    return () => {
      clearInterval(relojVivo);
      lazo?.destruir();
      focoVentana.disconnect();
      window.removeEventListener('focus', volver);
      window.removeEventListener('blur', volver);
      document.removeEventListener('visibilitychange', volver);
    };
  });

  $effect(() => {
    const nuevos = hitos.flatMap(marcasVisibles);
    const hayMovimiento = !activa && visible() && !movimientoReducido();
    const origen = origenReloj;
    untrack(() => {
      const previa = muestra.size > 0;
      const ajuste = origenAnterior !== undefined && origen !== undefined ? origenAnterior - origen : 0;
      origenAnterior = origen;
      if (ajuste && manual !== undefined) {
        manual += ajuste;
        finReproduccion += ajuste;
      }
      anterior = new Map([...muestra].map(([id, tramo]) => [id, {
        start: tiempoInterpolado(anterior.get(id)?.start, tramo.start, suavizado) + ajuste,
        end: tiempoInterpolado(anterior.get(id)?.end, tramo.status === 'running' ? reloj : tramo.end, suavizado) + ajuste,
      }]));
      muestra = new Map(nuevos.map(tramo => [tramo.id, tramo]));
      desdeInicio = previa ? inicioVisual + ajuste : inicio;
      desdeFin = previa ? finVisual + ajuste : Math.max(fin, activa && origen !== undefined ? Date.now() - origen : fin);
      cambio = performance.now();
      dibujar(cambio, activa || !previa || !hayMovimiento || !puedeAnimar(raiz) || !enPrimerPlano());
      if (hayMovimiento) lazo?.pedir();
    });
  });

  function pausar() {
    reproduciendo = false;
    ultimoCuadro = undefined;
  }

  function mover(valor: number) {
    pausar();
    manual = inicioVisual + valor;
  }

  function reproducir() {
    if (reproduciendo) { pausar(); return; }
    finReproduccion = finVisual;
    manual = movimientoReducido() ? finReproduccion : manual === undefined || manual >= finReproduccion ? inicioVisual : manual;
    if (manual === finReproduccion) return;
    reproduciendo = true;
    lazo?.pedir();
  }

  function estaAbierta(id: string) {
    return apertura[id] ?? (id === etapaActiva?.id || id === detalle?.parentId);
  }

  function hijos(hito: HitoTraza) {
    return hitos.filter(fila => fila.parentId === hito.id);
  }

  function plegar(hito: HitoTraza) {
    const abierta = estaAbierta(hito.id);
    if (abierta && detalle?.parentId === hito.id) elegir(hito);
    apertura = { ...apertura, [hito.id]: !abierta };
  }

  function elegir(hito: HitoTraza) {
    foco = seleccion = hito.id;
  }

  async function irA(hito: HitoTraza | undefined) {
    if (!hito) return;
    elegir(hito);
    await tick();
    document.getElementById(uid + '-' + hito.id)?.scrollIntoView({ block: 'nearest' });
  }

  function teclas(evento: KeyboardEvent) {
    if (evento.metaKey || evento.ctrlKey || evento.altKey || !enfocada || evento.target !== arbol) return;
    const fila = enfocada;
    const indice = disponibles.indexOf(fila);
    switch (evento.key) {
      case 'ArrowDown': void irA(disponibles[indice + 1]); break;
      case 'ArrowUp': void irA(disponibles[indice - 1]); break;
      case 'Home': void irA(disponibles[0]); break;
      case 'End': void irA(disponibles.at(-1)); break;
      case 'ArrowLeft':
        if (hijos(fila).length && estaAbierta(fila.id)) plegar(fila);
        else void irA(etapas.find(etapa => etapa.id === fila.parentId));
        break;
      case 'ArrowRight':
        if (hijos(fila).length && !estaAbierta(fila.id)) plegar(fila);
        else void irA(hijos(fila)[0]);
        break;
      case 'Enter':
      case ' ': elegir(fila); break;
      case 'Escape': if (!seleccion) return; seleccion = ''; break;
      default: return;
    }
    evento.preventDefault();
    evento.stopPropagation();
  }

  function contexto(evento: MouseEvent) {
    const id = (evento.target as Element).closest<HTMLElement>('[data-hito]')?.dataset.hito;
    const fila = disponibles.find(hito => hito.id === id) ?? enfocada;
    if (!fila) return;
    const texto = [fila.resumen, fila.fallo].filter(Boolean).join('\n') || fila.label;
    void menuEntidad(evento, { tipo: 'herramienta', acciones: [
      { id: 'detalle', text: 'Ver detalle', action: () => elegir(fila) },
      { id: 'copiar', text: 'Copiar resumen', action: () => void copiar(texto) },
      ...(alVerRegistro && fila.registros.length
        ? [{ id: 'registro', text: 'Ver registro técnico', action: () => alVerRegistro?.(fila.registros) }] : []),
    ] });
  }

  function entradaFila(nodo: HTMLElement, id: string) {
    if (activa) return;
    if (vistas.has(id)) return;
    vistas.add(id);
    return aparecer(nodo, { vars: { y: -3, opacidad: .4 }, dur: .12 });
  }

  function clic(evento: MouseEvent) {
    const blanco = evento.target as Element;
    if (blanco.closest('button')) return;
    const id = blanco.closest<HTMLElement>('[data-hito]')?.dataset.hito;
    const fila = disponibles.find(hito => hito.id === id);
    if (!fila) return;
    arbol?.focus({ preventScroll: true });
    elegir(fila);
  }

  let resaltadoY: number | undefined;
  $effect(() => {
    const id = seleccion;
    void disponibles;
    function colocar(suave: boolean) {
      const fila = id && document.getElementById(uid + '-' + id);
      if (!arbol || !resaltado) return;
      if (!fila) { resaltado.hidden = true; resaltadoY = undefined; return; }
      const y = fila.getBoundingClientRect().top - arbol.getBoundingClientRect().top;
      if (resaltadoY === y) return;
      const dur = !activa && suave && !resaltado.hidden && puedeAnimar(resaltado) ? .14 : 0;
      resaltado.hidden = false;
      resaltadoY = y;
      if (activa) {
        resaltado.style.transform = 'none';
        resaltado.style.top = y + 'px';
      } else {
        resaltado.style.top = '0px';
        llevar(resaltado, { transform: 'translateY(' + y + 'px)' }, dur, 'seleccion');
      }
    }
    if (!arbol) return;
    const observador = new ResizeObserver(() => colocar(false));
    for (const nodo of arbol.querySelectorAll('.hijos')) observador.observe(nodo);
    colocar(true);
    return () => observador.disconnect();
  });

  function geometria(span: SpanTraza) {
    const previo = anterior.get(span.id);
    const desde = tiempoInterpolado(previo?.start, span.start, suavizado);
    const hasta = tiempoInterpolado(previo?.end, span.status === 'running' ? reloj : span.end, suavizado);
    return {
      inicio: porcentajeTraza(desde - inicioVisual, total),
      ancho: porcentajeTraza(hasta - inicioVisual, total) - porcentajeTraza(desde - inicioVisual, total),
      ...tramoVisible(desde, hasta, inicioVisual + tiempo),
    };
  }

  function duracion(hito: HitoTraza) {
    return hito.marcas.length
      ? hito.marcas.reduce((ms, tramo) => ms + Math.max(0, (tramo.status === 'running' ? reloj : tramo.end) - tramo.start), 0)
      : Math.max(0, (hito.status === 'running' ? reloj : hito.end) - hito.start);
  }
</script>

{#snippet fila(hito: HitoTraza, cantidadHijos = 0)}
  {@const etiquetaMenor = hito.severidadFallo === 'sin_resultados' ? 'sin resultados'
    : hito.severidadFallo === 'reintentado' ? 'reintentado' : ''}
  {@const nombre = hito.label + ((hito.attempt ?? 0) > 1 ? ' ×' + hito.attempt : '')
    + (hito.parentId && hito.status === 'error' && hito.fallo ? ' — falló' : etiquetaMenor ? ' — ' + etiquetaMenor : '')}
  {@const ms = duracion(hito)}
  {@const medida = ms ? formatoDuracion(ms).replace('.', ',') : ''}
  <div class="fila" class:subfila={hito.parentId} role="treeitem" aria-level={hito.parentId ? 2 : 1}
    id={uid + '-' + hito.id} data-hito={hito.id} data-estado={hito.status}
    aria-owns={cantidadHijos && estaAbierta(hito.id) ? uid + '-hijos-' + hito.id : undefined}
    aria-expanded={cantidadHijos ? estaAbierta(hito.id) : undefined} aria-selected={hito.id === seleccion}
    class:enfocada={enfocada?.id === hito.id}
    aria-label={[nombre, estados[hito.status], medida].filter(Boolean).join(', ')}
    use:entradaFila={hito.id}>
    <span class="nombre">
      {#if cantidadHijos}
        <button type="button" class="pliegue"
          aria-label={(estaAbierta(hito.id) ? 'Plegar ' : 'Desplegar ') + hito.label}
          tabindex="-1" onclick={() => { arbol?.focus({ preventScroll: true }); foco = hito.id; plegar(hito); }}>
          <span data-chevron><Icono nombre="sig" tamano={11} /></span>
        </button>
      {/if}
      <span class="icono" data-agente={hito.agente?.nombre} aria-hidden="true">
        <Icono nombre={hito.agente?.rol === 'auditor' ? 'escudo' : hito.kind === 'agent' ? 'agente'
          : hito.parentId ? hito.kind === 'model' ? 'modelo' : 'herramienta' : 'hecho'} tamano={13} />
      </span>
      <span class="etiqueta" title={nombre}>{nombre}</span>
    </span>
    <span class="pista" aria-hidden="true">
      {#each marcasVisibles(hito) as tramo (tramo.id)}
        {@const forma = geometria(tramo)}
        <span class="tramo" class:punto={forma.punto} data-estado={tramo.status}
          style:left={'clamp(0px, ' + forma.inicio + '%, 100% - 4px)'} style:width={forma.punto ? '5px' : forma.ancho + '%'}>
          <span class="avance" style:width={(forma.punto ? Number(forma.visible) : forma.avance) * 100 + '%'}></span>
        </span>
      {/each}
    </span>
    <span class="medida" class:error={hito.status === 'error'}>
      {#if hito.status === 'error'}<Icono nombre="alerta" tamano={12} />{/if}
      {medida || (hito.status === 'error' ? 'Falló' : etiquetaMenor ? etiquetaMenor.charAt(0).toUpperCase() + etiquetaMenor.slice(1) : '')}
      {#if hito.tokens != null}<span>{formatoTokens.format(hito.tokens)} tokens</span>{/if}
    </span>
  </div>
{/snippet}

<section bind:this={raiz} class="traza" aria-label="Traza de la corrida">
  {#if etapas.length}
    {#if !ocultarResumen}
    <header class="resumen" data-estado={activa ? 'running' : estado === 'Con error' ? 'error' : estado === 'Terminada' ? 'ok' : 'queued'}>
      <span class="estado-punto" aria-hidden="true"></span>
      <div>
        <strong><span aria-live="polite">{titulo}</span>{#if etapaActiva} · {tiempoVivo(duracion(etapaActiva))}{/if}</strong>
        <div class="meta">
          {#if etapaActiva}Etapa {etapas.indexOf(etapaActiva) + 1} de {etapas.length}
          {:else}{etapas.length} {etapas.length === 1 ? 'etapa' : 'etapas'}{/if}
          · {duracionHumana(total)} en total
          {#if tokens != null} · {formatoTokens.format(tokens)} tokens{tokensParciales ? ' (registro parcial)' : ''}{/if}
        </div>
      </div>
      <span class="estado" use:cambioEstado={{ valor: estado }}>{estado}</span>
    </header>
    {/if}

    <div class="desplazamiento">
      <div class="cabecera">
        <span>Etapa</span>
        <ReglaTraza {total} {tiempo} {marcas} bind:ancho {mover} />
        <span>Duración y uso</span>
      </div>
      <div class="cuerpo" bind:this={arbol} role="tree" aria-label="Etapas de la corrida" tabindex="0"
        aria-activedescendant={enfocada ? uid + '-' + enfocada.id : undefined} onkeydown={teclas} onclick={clic} oncontextmenu={contexto}>
        <div class="resaltado" aria-hidden="true" bind:this={resaltado} hidden></div>
        {#each etapas as etapa (etapa.id)}
          {@const pasos = hijos(etapa)}
          <div role="presentation">
            {@render fila(etapa, pasos.length)}
            {#if pasos.length && estaAbierta(etapa.id)}
              <div id={uid + '-hijos-' + etapa.id} class="hijos" role="group">
                {#each pasos as paso (paso.id)}{@render fila(paso)}{/each}
              </div>
            {/if}
          </div>
        {/each}
        <div class="cuadricula" aria-hidden="true">
          {#each marcas as marca (marca.tiempo)}<span style:left={marca.posicion + '%'}></span>{/each}
          <span class="cabezal" style:left={cabezal}></span>
        </div>
      </div>
    </div>

    <div class="reproduccion">
      <button type="button" class="reproducir control-vista"
        aria-label={reproduciendo ? 'Pausar' : 'Reproducir'} title={reproduciendo ? 'Pausar' : 'Reproducir'}
        disabled={!total} onclick={reproducir}>
        <Icono nombre={reproduciendo ? 'pausa' : 'play'} tamano={13} />
      </button>
      <input type="range" min="0" max={total} step="any" value={tiempo} disabled={!total}
        aria-label="Tiempo de reproducción" aria-valuetext={formatoReproduccion(tiempo)}
        onpointerdown={pausar} oninput={evento => mover(evento.currentTarget.valueAsNumber)} />
      <span>{formatoReproduccion(tiempo)} / {formatoReproduccion(total)}</span>
      {#if activa && manual !== undefined}
        <button type="button" class="control-vista" onclick={() => {
          pausar();
          manual = undefined;
          raiz.querySelector('input')?.focus();
        }}>Seguir en vivo</button>
      {:else if activa}<span class="vivo">En vivo</span>{/if}
    </div>
    {#if detalle}
      <section class="detalle" aria-label="Detalle de la selección">
        <strong>{detalle.label}</strong>
        <p class="meta">{duracion(detalle) ? duracionHumana(duracion(detalle)) : detalle.marcas.length ? 'Acciones puntuales' : 'Sin duración registrada'}</p>
        {#if detalle.resumen}<p class="seleccionable">{detalle.resumen}</p>{/if}
        {#if detalle.archivos.length}<p class="seleccionable"><strong>Archivos</strong> · {detalle.archivos.join(', ')}</p>{/if}
        {#if detalle.fallo}
          <p class={detalle.severidadFallo && detalle.severidadFallo !== 'fallo' ? 'meta seleccionable' : 'error seleccionable'}>
            <strong>Por qué:</strong> {detalle.fallo}
          </p>
          {#if activa && (!detalle.severidadFallo || detalle.severidadFallo === 'fallo')}<p>La corrida sigue en curso. Consulta el estado de la etapa para saber si pudo continuar.</p>{/if}
        {/if}
        {#if !detalle.resumen && !detalle.archivos.length && !detalle.fallo}<p>No hay más información registrada sobre este paso.</p>{/if}
        {#if alVerRegistro && detalle.registros.length}
          <button type="button" class="control-vista" onclick={() => alVerRegistro?.(detalle.registros)}>Ver registro técnico</button>
        {/if}
      </section>
    {/if}
  {:else}
    <p class="sin-etapas">Todavía no hay etapas registradas.</p>
  {/if}
</section>

<style>
  .traza { --nombre:32%; --metadatos:clamp(94px, 20%, 156px); --alto-fila:28px; border-block:1px solid var(--linea);
    background:var(--centro); color:var(--txt); user-select:none; -webkit-user-select:none; font:13px var(--sans); font-variant-numeric:tabular-nums; }
  .resumen { display:grid; grid-template-columns:auto minmax(0,1fr) auto; align-items:start; gap:8px; padding:10px; }
  .resumen strong { display:block; overflow-wrap:anywhere; }
  .estado-punto { width:7px; height:7px; margin-top:5px; border-radius:50%; background:var(--traza-color); }
  .meta { color:var(--txt2); font-size:12px; line-height:1.4; }
  .estado { align-self:center; padding:3px 8px; border:1px solid var(--linea2); border-radius:var(--r-capsula); color:var(--traza-color); font-size:11px; white-space:nowrap; }
  .desplazamiento { max-height:310px; overflow:auto; overscroll-behavior:contain; scroll-padding-top:26px; border-top:1px solid var(--linea); }
  .cabecera, .fila { display:grid; grid-template-columns:var(--nombre) minmax(0,1fr) var(--metadatos); }
  .cabecera { position:sticky; top:0; z-index:3; align-items:center; background:var(--campo); color:var(--txt2); font-size:11px; }
  .cabecera > span { padding-inline:8px; }
  .cabecera > span:last-child { text-align:right; }
  .cuerpo { position:relative; }
  .fila { position:relative; height:var(--alto-fila); border-bottom:1px solid var(--linea); box-sizing:border-box; cursor:default; }
  @media (hover: hover) {
    .fila:hover:not([aria-selected='true']) { background:var(--hover); }
  }
  .cuerpo:focus-visible .fila.enfocada { outline:1px solid var(--focus-line); outline-offset:-2px; }
  .resaltado { position:absolute; inset:0 0 auto; height:var(--alto-fila); background:var(--sel); pointer-events:none; }
  .nombre, .medida { display:flex; align-items:center; min-width:0; gap:5px; padding-inline:8px; }
  .icono { display:flex; color:var(--txt2); }
  .icono[data-agente="Codex"] { color:var(--traza-en-curso); }
  .icono[data-agente="Claude"] { color:var(--ok); }
  .icono[data-agente="Gemini"] { color:var(--traza-cache); }
  .etiqueta { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .subfila .nombre { position:relative; padding-inline-start:26px; }
  .subfila .nombre::before { content:''; position:absolute; inset:0 auto 0 16px; border-inline-start:1px solid var(--linea2); }
  .pliegue { display:grid; place-items:center; width:15px; height:22px; flex:none; padding:0; border:0; background:none; color:var(--txt2); cursor:default; }
  .pliegue:hover { background:var(--hover); }
  .pliegue span { display:flex; }
  .medida { justify-content:flex-end; color:var(--txt2); font-size:11px; white-space:nowrap; }
  .medida span { color:var(--txt2); }
  .pista { position:relative; overflow:hidden; }
  .tramo { position:absolute; top:calc(50% - 4px); height:8px; border-radius:var(--r-capsula); background:color-mix(in srgb,var(--traza-color) 17%,transparent); }
  .tramo.punto { height:5px; }
  .avance { display:block; height:100%; border-radius:inherit; background:var(--traza-color); }
  [data-estado="running"] { --traza-color:var(--traza-en-curso); }
  [data-estado="ok"] { --traza-color:var(--txt2); }
  [data-estado="error"] { --traza-color:var(--rojo); }
  [data-estado="queued"] { --traza-color:var(--linea2); }
  [data-estado="cached"] { --traza-color:var(--traza-cache); }
  .cuadricula { position:absolute; inset:0 var(--metadatos) 0 var(--nombre); pointer-events:none; z-index:1; }
  .cuadricula span { position:absolute; inset-block:0; border-inline-start:1px solid var(--linea); }
  .cuadricula .cabezal { border-color:var(--focus-line); }
  .reproduccion { display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; padding:7px 8px; border-top:1px solid var(--linea); font-size:12px; color:var(--txt2); }
  .reproduccion input { flex:1 1 50px; min-width:40px; accent-color:var(--pri); cursor:default; }
  .reproduccion .reproducir { width:28px; padding:0; border-radius:50%; justify-content:center; }
  .vivo { color:var(--traza-en-curso); }
  .error { color:var(--rojo); }
  .detalle { padding:10px; border-top:1px solid var(--linea); background:var(--panel); }
  .detalle p { margin:4px 0; max-inline-size:70ch; overflow-wrap:anywhere; line-height:1.45; }
  .detalle button { margin-top:4px; }
  .sin-etapas { padding:8px 10px; color:var(--txt2); }
  @container ventana (max-width:740px) {
    .traza { --nombre:46%; --metadatos:110px; }
    .medida { gap:3px; padding-inline:4px; }
  }
  @container ventana (max-width:420px) {
    .traza { --nombre:49%; --metadatos:86px; }
    .medida { flex-wrap:wrap; gap:0 3px; line-height:1; align-content:center; }
    .resumen { gap:5px; padding-inline:6px; }
  }
</style>
