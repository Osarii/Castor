<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { alternarMovimiento, aparecer, relleno } from '$lib/ui/movimiento';
  import DictadoMonticulo from './DictadoMonticulo.svelte';
  import { descargarVoz, modeloVozGuardado, transcribirAudio, vozEstado } from './servicioVoz';
  import { capturar, type Captura } from './captura';
  import { clearSpan, errorMicrofono, makeTimeline, palabraEn, resolver, stopEarly, vuelo, type Timeline } from './dictadoModelo';

  let { alTexto, alEscuchar, alOcupar, deshabilitado = false }: {
    alTexto: (texto: string) => void; alEscuchar?: (activo: boolean) => void; alOcupar?: (activo: boolean) => void; deshabilitado?: boolean;
  } = $props();
  type Fase = 'reposo' | 'abriendo' | 'oferta' | 'descargando' | 'escuchando' | 'transcribiendo' | 'listo';
  let fase = $state<Fase>('reposo');
  let error = $state(''), aviso = $state(''), segundos = $state(0), progreso = $state(0);
  let oferta = $state<Awaited<ReturnType<typeof vozEstado>>>();
  let timeline = $state.raw<Timeline>();
  let palabras = $state.raw<string[]>([]);
  let captura: Captura | undefined;
  let contenidoReducido = $state('');
  let botonMic: HTMLButtonElement;
  let botonDescarga = $state<HTMLButtonElement>();
  let sesion: AbortController | undefined;
  let reloj: number | undefined, limpiar: number | undefined;
  let vigente = true;
  const lecturaNivel = () => captura?.nivel() ?? 0;
  const etiqueta = $derived(fase === 'escuchando' ? 'Detener dictado' : fase === 'transcribiendo' ? 'Transcribiendo dictado' : 'Dictar con el micrófono');
  const entrada = { vars: { opacidad: 0, y: 4 }, dur: .18 };

  function cerrarCaptura() {
    sesion?.abort(); sesion = undefined;
    captura = undefined;
    window.clearInterval(reloj);
    window.clearTimeout(limpiar);
  }

  $effect(() => {
    const ocupado = fase === 'abriendo' || fase === 'escuchando' || fase === 'transcribiendo';
    untrack(() => alOcupar?.(ocupado));
  });

  onDestroy(() => {
    vigente = false;
    if (fase === 'escuchando') alEscuchar?.(false);
    alOcupar?.(false);
    cerrarCaptura();
  });

  async function iniciar() {
    if (fase === 'escuchando') { captura?.detener(); return; }
    if (deshabilitado || ['abriendo', 'descargando', 'transcribiendo'].includes(fase)) return;
    if (fase === 'oferta') { fase = 'reposo'; return; }
    cerrarCaptura();
    palabras = []; contenidoReducido = ''; error = ''; aviso = ''; timeline = undefined; segundos = 0;
    fase = 'abriendo';
    const modelo = modeloVozGuardado();
    try {
      const estado = await vozEstado(modelo);
      if (!vigente) return;
      if (!estado.instalado) {
        oferta = estado; fase = 'oferta';
        await tick();
        if (vigente && (fase as Fase) === 'oferta') botonDescarga?.focus();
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
      reloj = window.setInterval(() => { segundos = Math.min(60, Math.floor((performance.now() - inicio) / 1000)); }, 250);
    } catch (e) {
      if (!vigente) return;
      fase = 'reposo'; error = errorMicrofono(e);
      cerrarCaptura();
    }
  }

  async function instalar() {
    if (!oferta || fase !== 'oferta') return;
    fase = 'descargando'; progreso = 0;
    const { activo, bytes } = oferta;
    try {
      await descargarVoz(activo, recibidos => { if (vigente) progreso = recibidos / bytes; });
      if (vigente) aviso = 'Modelo listo. Pulsa el micrófono para dictar.';
    } catch (e) { if (vigente) error = String(e); }
    finally {
      if (vigente) {
        fase = 'reposo'; oferta = undefined;
        await tick();
        if (vigente && document.activeElement === document.body) botonMic?.focus();
      }
    }
  }

  async function reconocer(pcm: Float32Array | null, modelo: ReturnType<typeof modeloVozGuardado>) {
    alEscuchar?.(false);
    cerrarCaptura();
    if (pcm === null) {
      fase = 'reposo'; timeline = undefined; error = 'Se interrumpió el acceso al micrófono. Vuelve a intentarlo.';
      return;
    }
    const ahora = performance.now();
    const grabacion = stopEarly(timeline ?? makeTimeline(ahora), ahora);
    timeline = grabacion;
    fase = 'transcribiendo';
    try {
      const { texto } = await transcribirAudio(pcm, modelo);
      if (!vigente) return;
      if (!texto) {
        fase = 'reposo'; timeline = undefined;
        aviso = 'No se detectó voz clara. Puedes dictar otra vez.';
        return;
      }
      alTexto(texto);
      palabras = texto.split(/\s+/u);
      const t = makeTimeline(grabacion.inicio, grabacion.finGrabacion, performance.now(), palabras.length);
      timeline = t;
      const reducido = movimientoReducido();
      contenidoReducido = reducido ? texto : '';
      fase = 'listo';
      aviso = 'Dictado en el borrador.';
      limpiar = window.setTimeout(() => {
        if (fase === 'listo') { timeline = undefined; palabras = []; contenidoReducido = ''; }
      }, reducido ? 1400 : palabraEn(t, palabras.length - 1) - performance.now() + vuelo + resolver + Math.min(clearSpan(palabras.length), 600));
    } catch (e) {
      if (vigente) { fase = 'reposo'; timeline = undefined; error = String(e); }
    }
  }
</script>

<div class="dictado">
  {#if timeline || fase === 'oferta' || fase === 'descargando' || error || aviso}
    <section class="placa" aria-label="Dictado local" in:alternarMovimiento={entrada}>
      <header>
        <strong>Dictado local</strong>
        {#if fase === 'escuchando'}
          <span class="tiempo" aria-hidden="true">● {Math.floor(segundos / 60)}:{String(segundos % 60).padStart(2, '0')}</span>
        {/if}
        {#if error || aviso}
          <button type="button" class="control-vista icono-vista" aria-label="Cerrar aviso de dictado"
            onclick={() => { error = ''; aviso = ''; }}><Icono nombre="cerrar" tamano={14} /></button>
        {/if}
      </header>
      {#if timeline}<DictadoMonticulo {timeline} {palabras} nivel={lecturaNivel} />{/if}
      {#if contenidoReducido}
        <p class="texto-reducido" aria-hidden="true" use:aparecer={{ vars: { opacidad: 0 }, dur: .18, fundirReducido: true }}>{contenidoReducido}</p>
      {/if}
      {#if fase === 'oferta' && oferta}
        <p>Descarga el modelo de español ({Math.round(oferta.bytes / 1_000_000)} MB) para dictar en este equipo.</p>
        <div class="acciones">
          <button type="button" class="control-vista" onclick={() => { fase = 'reposo'; botonMic?.focus(); }}>Ahora no</button>
          <button type="button" class="control-vista primaria-vista" bind:this={botonDescarga} use:relleno onclick={instalar}>Descargar modelo</button>
        </div>
      {:else if fase === 'descargando'}
        <p>Descargando y verificando el modelo…</p>
        <progress max="1" value={progreso} aria-label="Descarga del modelo de voz"></progress>
      {:else if fase === 'escuchando' || fase === 'transcribiendo' || aviso}
        <p role="status">{fase === 'escuchando' ? 'Escuchando…' : fase === 'transcribiendo' ? 'Transcribiendo en este equipo…' : aviso}</p>
      {/if}
      {#if error}<p role="alert">{error}</p>{/if}
    </section>
  {/if}
  <button type="button" class="control-vista icono-vista mic" bind:this={botonMic} class:grabando={fase === 'escuchando'}
    aria-label={etiqueta} title={etiqueta} aria-pressed={fase === 'escuchando'}
    disabled={fase !== 'escuchando' && (deshabilitado || ['abriendo', 'descargando', 'transcribiendo'].includes(fase))} onclick={iniciar}>
    {#key etiqueta}
      <span use:aparecer={{ vars: { opacidad: 0 }, dur: .15 }}>
        {#if fase === 'escuchando'}<span class="cuadro"></span>
        {:else}<Icono nombre={fase === 'transcribiendo' ? 'ordenar' : 'mic'} tamano={17} />{/if}
      </span>
    {/key}
  </button>
</div>

<style>
  .dictado { position:relative; flex:none; align-self:end; }
  .mic { border-radius:50%; }
  .mic > span { display:grid; place-items:center; }
  .mic.grabando { color:var(--atn); background:var(--hover); }
  .cuadro { width:10px; height:10px; border-radius:2px; background:currentColor; }
  .placa { position:absolute; z-index:4; inset-inline-end:0; inset-block-end:calc(100% + 8px); inline-size:min(22rem, 62vw);
    display:grid; gap:8px; padding:12px; border-radius:16px; border:1px solid var(--linea2);
    background:var(--panel); color:var(--txt); box-shadow:0 12px 28px var(--sombra-dictado); }
  header,.acciones { display:flex; align-items:center; justify-content:space-between; gap:8px; }
  .acciones { justify-content:flex-end; flex-wrap:wrap; }
  p { margin:0; color:var(--txt2); line-height:1.45; font-size:var(--f-sec); }
  [role='alert'] { color:var(--rojo); }
  .tiempo { font:var(--f-sec) var(--mono); color:var(--atn); }
  .texto-reducido { white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  progress { inline-size:100%; accent-color:var(--pri); }
</style>
