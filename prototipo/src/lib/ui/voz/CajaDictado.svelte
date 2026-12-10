<script lang="ts">
  import { onDestroy, tick, untrack, type Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { alternarMovimiento, aparecer, relleno } from '$lib/ui/movimiento';
  import DictadoMonticulo from './DictadoMonticulo.svelte';
  import { descargarVoz, modeloVozGuardado, transcribirAudio, vozEstado } from './servicioVoz';
  import { capturar, type Captura } from './captura';
  import { errorMicrofono, makeTimeline, stopEarly, type Timeline } from './dictadoModelo';
  import {
    duracionAnimacionCaja,
    enModoCaja,
    etiquetaBotonDictado,
    textoEstadoCaja,
    timelineCaja,
    type FaseDictado,
    type RectPalabra,
  } from './cajaDictadoModelo';

  let {
    texto = '',
    visible = true,
    deshabilitado = false,
    alTexto,
    alEscuchar,
    alOcupar,
    alTerminar,
    entrada,
    herramientas,
    accion,
  }: {
    texto?: string;
    visible?: boolean;
    deshabilitado?: boolean;
    alTexto: (texto: string) => void;
    alEscuchar?: (activo: boolean) => void;
    alOcupar?: (activo: boolean) => void;
    alTerminar?: () => void;
    entrada: Snippet<[boolean]>;
    herramientas?: Snippet;
    accion?: Snippet;
  } = $props();

  let fase = $state<FaseDictado>('reposo');
  let error = $state('');
  let aviso = $state('');
  let segundos = $state(0);
  let progreso = $state(0);
  let oferta = $state<Awaited<ReturnType<typeof vozEstado>>>();
  let timeline = $state.raw<Timeline>();
  let palabras = $state.raw<string[]>([]);
  let textoPrevio = $state('');
  let ultimoEstado = $state('0:00');
  let captura: Captura | undefined;
  let cajaEl = $state<HTMLDivElement>();
  let botonMic = $state<HTMLButtonElement>();
  let botonDescarga = $state<HTMLButtonElement>();
  const nodosPalabra: (HTMLSpanElement | null)[] = [];
  let sesion: AbortController | undefined;
  let reloj: number | undefined;
  let limpiar: number | undefined;
  let vigente = true;

  const lecturaNivel = () => captura?.nivel() ?? 0;
  const enDictado = $derived(enModoCaja(fase));
  const etiqueta = $derived(etiquetaBotonDictado(fase));
  const iconoClave = $derived(fase === 'escuchando' ? 'detener' : enDictado ? 'espera' : 'mic');
  const estadoActual = $derived(textoEstadoCaja(fase, segundos));
  const hayAviso = $derived(!enDictado && (fase === 'oferta' || fase === 'descargando' || !!error || !!aviso));
  const entradaRapida = { vars: { opacidad: 0, y: 4 }, dur: 0.14 };
  const entradaSuave = { vars: { opacidad: 0 }, dur: 0.14 };

  $effect(() => {
    if (estadoActual) ultimoEstado = estadoActual;
  });

  $effect(() => {
    const ocupado = fase === 'abriendo' || fase === 'escuchando' || fase === 'transcribiendo' || fase === 'listo';
    untrack(() => alOcupar?.(ocupado));
  });

  function cerrarCaptura() {
    sesion?.abort();
    sesion = undefined;
    captura = undefined;
    window.clearInterval(reloj);
    window.clearTimeout(limpiar);
  }

  onDestroy(() => {
    vigente = false;
    if (fase === 'escuchando') alEscuchar?.(false);
    alOcupar?.(false);
    cerrarCaptura();
  });

  function medirPalabras(): (RectPalabra | null)[] {
    if (!cajaEl) return [];
    const cr = cajaEl.getBoundingClientRect();
    return nodosPalabra.map(el => {
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return { x: r.left - cr.left, y: r.top - cr.top, ancho: r.width, alto: r.height };
    });
  }

  function actualizarPalabra(indice: number, opacidad: number, desplazamientoY: number) {
    const el = nodosPalabra[indice];
    if (!el) return;
    el.style.opacity = opacidad.toFixed(3);
    el.style.transform = desplazamientoY > 0.05 ? `translateY(${desplazamientoY.toFixed(2)}px)` : '';
  }

  async function iniciar() {
    if (fase === 'escuchando') { captura?.detener(); return; }
    if (deshabilitado || ['abriendo', 'descargando', 'transcribiendo', 'listo'].includes(fase)) return;
    if (fase === 'oferta') { fase = 'reposo'; return; }
    cerrarCaptura();
    palabras = [];
    nodosPalabra.length = 0;
    error = '';
    aviso = '';
    timeline = undefined;
    segundos = 0;
    ultimoEstado = '0:00';
    textoPrevio = texto.trimEnd();
    fase = 'abriendo';
    const modelo = modeloVozGuardado();
    try {
      const estado = await vozEstado(modelo);
      if (!vigente) return;
      if (!estado.instalado) {
        oferta = estado;
        fase = 'oferta';
        await tick();
        if (vigente && (fase as FaseDictado) === 'oferta') botonDescarga?.focus();
        return;
      }
      const control = new AbortController();
      sesion = control;
      const grabacion = await capturar(control.signal, pcm => {
        if (!control.signal.aborted) void reconocer(pcm, modelo);
      });
      if (!vigente || control.signal.aborted) return;
      captura = grabacion;
      const inicio = performance.now();
      timeline = makeTimeline(inicio);
      fase = 'escuchando';
      alEscuchar?.(true);
      reloj = window.setInterval(() => {
        segundos = Math.min(60, Math.floor((performance.now() - inicio) / 1000));
      }, 250);
    } catch (e) {
      if (!vigente) return;
      fase = 'reposo';
      textoPrevio = '';
      error = errorMicrofono(e);
      cerrarCaptura();
    }
  }

  async function instalar() {
    if (!oferta || fase !== 'oferta') return;
    fase = 'descargando';
    progreso = 0;
    const { activo, bytes } = oferta;
    try {
      await descargarVoz(activo, recibidos => { if (vigente) progreso = recibidos / bytes; });
      if (vigente) aviso = 'Modelo listo. Pulsa el micrófono para dictar.';
    } catch (e) {
      if (vigente) error = String(e);
    } finally {
      if (vigente) {
        fase = 'reposo';
        oferta = undefined;
        await tick();
        if (vigente && document.activeElement === document.body) botonMic?.focus();
      }
    }
  }

  async function reconocer(pcm: Float32Array | null, modelo: ReturnType<typeof modeloVozGuardado>) {
    alEscuchar?.(false);
    cerrarCaptura();
    if (pcm === null) {
      fase = 'reposo';
      timeline = undefined;
      textoPrevio = '';
      error = 'Se interrumpió el acceso al micrófono. Vuelve a intentarlo.';
      return;
    }
    const ahora = performance.now();
    const grabacion = stopEarly(timeline ?? makeTimeline(ahora), ahora);
    timeline = grabacion;
    fase = 'transcribiendo';
    try {
      const { texto: transcrito } = await transcribirAudio(pcm, modelo);
      if (!vigente) return;
      const limpio = transcrito.trim();
      if (!limpio) {
        fase = 'reposo';
        timeline = undefined;
        textoPrevio = '';
        aviso = 'No se detectó voz clara. Puedes dictar otra vez.';
        await tick();
        alTerminar?.();
        return;
      }
      alTexto(limpio);
      const lista = limpio.split(/\s+/u).filter(Boolean);
      palabras = lista;
      nodosPalabra.length = lista.length;
      nodosPalabra.fill(null);
      const tAhora = performance.now();
      const t = timelineCaja(grabacion, tAhora, lista.length);
      timeline = t;
      fase = 'listo';
      const reducido = movimientoReducido();
      const espera = duracionAnimacionCaja(t, lista.length, reducido, tAhora);
      limpiar = window.setTimeout(async () => {
        if (!vigente || fase !== 'listo') return;
        fase = 'reposo';
        timeline = undefined;
        palabras = [];
        nodosPalabra.length = 0;
        textoPrevio = '';
        await tick();
        if (vigente) alTerminar?.();
      }, espera);
    } catch (e) {
      if (vigente) {
        fase = 'reposo';
        timeline = undefined;
        textoPrevio = '';
        error = String(e);
      }
    }
  }
</script>

<div class="caja-dictado" class:dictando={enDictado} bind:this={cajaEl}>
  {#if hayAviso}
    <div class="aviso-caja" in:alternarMovimiento={entradaRapida}>
      {#if fase === 'oferta' && oferta}
        <p class="texto-aviso">Descarga el modelo de español ({Math.round(oferta.bytes / 1_000_000)} MB) para dictar en este equipo.</p>
        <div class="acciones-aviso">
          <button type="button" class="control-vista" onclick={() => { fase = 'reposo'; botonMic?.focus(); }}>Ahora no</button>
          <button type="button" class="control-vista primaria-vista" bind:this={botonDescarga} use:relleno onclick={instalar}>Descargar modelo</button>
        </div>
      {:else if fase === 'descargando'}
        <p class="texto-aviso">Descargando y verificando el modelo…</p>
        <progress max="1" value={progreso} aria-label="Descarga del modelo de voz"></progress>
      {:else if error}
        <p class="texto-aviso error" role="alert">{error}</p>
        <button type="button" class="control-vista icono-vista cerrar-aviso" aria-label="Cerrar aviso de dictado"
          onclick={() => { error = ''; }}><Icono nombre="cerrar" tamano={14} /></button>
      {:else if aviso}
        <p class="texto-aviso" role="status">{aviso}</p>
        <button type="button" class="control-vista icono-vista cerrar-aviso" aria-label="Cerrar aviso de dictado"
          onclick={() => { aviso = ''; }}><Icono nombre="cerrar" tamano={14} /></button>
      {/if}
    </div>
  {/if}

  {#if enDictado && timeline}
    <div class="fondo-monticulo" aria-hidden="true" in:alternarMovimiento={entradaRapida}>
      <DictadoMonticulo
        modo="caja"
        {timeline}
        {palabras}
        nivel={lecturaNivel}
        obtenerDestinos={medirPalabras}
        alActualizarPalabra={actualizarPalabra}
      />
    </div>
  {/if}

  {#if enDictado}
    <div class="estado-caja" aria-hidden="true" in:alternarMovimiento={entradaSuave}>
      <span class="punto"></span>
      <span>{ultimoEstado}</span>
    </div>
  {/if}

  <div class="cuerpo-caja" class:con-herramientas={!!herramientas}>
    <div class="zona-texto" class:con-margen={enDictado}>
      {@render entrada(enDictado)}
      {#if enDictado}
        <div class="capa-dictado" aria-live="polite" in:alternarMovimiento={entradaSuave}>
          {#if textoPrevio}<span class="previo">{textoPrevio}</span>{/if}
          {#if palabras.length}
            {#if textoPrevio}{' '}{/if}{#each palabras as palabra, i (i)}<span
              class="palabra"
              bind:this={nodosPalabra[i]}
            >{palabra}</span>{#if i < palabras.length - 1}{' '}{/if}{/each}
          {:else if fase === 'escuchando' || fase === 'abriendo'}
            <span class="escuchando">{textoPrevio ? ' ' : ''}Escuchando…</span>
          {:else if fase === 'transcribiendo' && !textoPrevio}
            <span class="escuchando">Transcribiendo…</span>
          {/if}
        </div>
      {/if}
    </div>

    <div class="pie-caja" class:solo-controles={!herramientas}>
      {#if herramientas && !enDictado}
        <div class="herramientas-caja">
          {@render herramientas()}
        </div>
      {/if}
      <div class="controles-caja">
        {#if visible}
          <button
            type="button"
            class="control-vista icono-vista mic"
            class:grande={enDictado}
            class:grabando={fase === 'escuchando'}
            bind:this={botonMic}
            aria-label={etiqueta}
            title={etiqueta}
            aria-pressed={fase === 'escuchando'}
            disabled={fase !== 'escuchando' && (deshabilitado || ['abriendo', 'descargando', 'transcribiendo', 'listo'].includes(fase))}
            onclick={iniciar}
          >
            {#key iconoClave}
              <span class="icono-mic" use:aparecer={{ vars: { opacidad: 0, escala: 0.8 }, dur: 0.14 }}>
                {#if fase === 'escuchando'}
                  <span class="cuadro"></span>
                {:else if enDictado}
                  <span class="puntos" aria-hidden="true"><span></span><span></span><span></span></span>
                {:else}
                  <Icono nombre="mic" tamano={17} />
                {/if}
              </span>
            {/key}
          </button>
        {/if}
        {#if !enDictado}
          {@render accion?.()}
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .caja-dictado { position:relative; width:100%; overflow:hidden; border-radius:inherit; }
  .caja-dictado.dictando { min-height:136px; display:flex; flex-direction:column; }

  .aviso-caja { display:flex; flex-wrap:wrap; align-items:center; gap:8px; padding:6px 10px;
    border-bottom:1px solid var(--linea); background:var(--panel); }
  .texto-aviso { margin:0; flex:1; min-width:140px; font-size:var(--f-sec); line-height:1.4; color:var(--txt2); }
  .texto-aviso.error { color:var(--rojo); }
  .acciones-aviso { display:flex; align-items:center; gap:6px; flex:none; }
  .cerrar-aviso { flex:none; }
  progress { inline-size:100%; accent-color:var(--pri); }

  .fondo-monticulo { position:absolute; inset:0; z-index:0; pointer-events:none; }

  .estado-caja { position:absolute; top:12px; inset-inline-end:14px; z-index:2;
    display:flex; align-items:center; gap:5px; pointer-events:none;
    color:var(--txt2); font-size:var(--f-etiqueta); line-height:1.4; font-variant-numeric:tabular-nums; }
  .punto { display:block; width:5px; height:5px; border-radius:50%; background:var(--txt); }

  .cuerpo-caja { position:relative; z-index:1; display:flex; align-items:flex-end; gap:6px; padding:5px 6px; width:100%; }
  .cuerpo-caja.con-herramientas { flex-direction:column; align-items:stretch; gap:4px; padding:6px 8px; }
  .caja-dictado.dictando .cuerpo-caja { flex:1; align-items:flex-start; padding:10px 12px; }
  .caja-dictado.dictando .cuerpo-caja.con-herramientas { flex-direction:row; }

  .zona-texto { display:grid; flex:1; min-width:0; }
  .zona-texto > :global(*) { grid-area:1 / 1; }
  .zona-texto.con-margen { padding-inline-end:84px; }

  .capa-dictado { padding:6px; font:inherit; line-height:1.5; color:var(--txt);
    max-height:92px; overflow:hidden; pointer-events:none; overflow-wrap:anywhere; white-space:pre-wrap; }
  .escuchando { color:var(--txt2); }
  .palabra { display:inline-block; opacity:0; }

  .pie-caja { display:flex; align-items:center; justify-content:space-between; gap:8px; width:100%; min-width:0; }
  .pie-caja.solo-controles { display:contents; }
  .caja-dictado.dictando .pie-caja { width:auto; }
  .herramientas-caja { display:flex; align-items:center; gap:4px; min-width:0; }
  .controles-caja { display:flex; align-items:center; gap:6px; flex:none; margin-inline-start:auto; }
  .pie-caja.solo-controles .controles-caja { align-items:flex-end; margin-inline-start:0; }
  .mic { border-radius:50%; }
  .icono-mic { display:grid; place-items:center; }
  .mic.grande { position:absolute; inset-inline-end:12px; inset-block-end:14px; z-index:2;
    width:42px; height:42px; min-height:42px; padding:0; border-radius:50%;
    background:var(--hover); color:var(--txt); border:1px solid var(--linea2); }
  .mic.grande:hover:not(:disabled) { background:var(--panel-2); }
  .cuadro { display:block; width:11px; height:11px; border-radius:2.5px; background:var(--txt); }
  .puntos { display:flex; align-items:center; gap:3px; }
  .puntos span { display:block; width:3.5px; height:3.5px; border-radius:50%; background:var(--txt); }
</style>
