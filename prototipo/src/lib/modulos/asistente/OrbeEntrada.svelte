<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import type { Estado } from './modelo';
  import { createOrb } from './orbeCanvas';
  import { ASSEMBLE, CONDENSE, RESOLVE, R_CONDENSE, R_IN, R_OUT, R_RESOLVE, R_UNFOLD, T, UNFOLD,
    faseOrbe, launch, play, sleep, type Track } from './orbeTiempo';
  import TextoRespuesta from './TextoRespuesta.svelte';

  let { borrador = $bindable(''), abierto, estado, texto, respuesta, activo, enfocar, alternar, preparar }: {
    borrador?: string; abierto: boolean; estado: Estado; texto: string; respuesta: string;
    activo: boolean; enfocar: number; alternar: () => void; preparar: () => void;
  } = $props();
  const etiquetas = ['Pensando', 'Buscando', 'Analizando', 'Redactando'];
  const TAMAÑO = 60;
  const BOLA = 48;
  const INICIAL = { formulario: 1, bola: 0, orbAlpha: 0, orbK: 0, orbSpin: 0, orbSweep: 0, orbVortex: 0, rotulo: 0, tarjeta: 0 };
  const canales = { ...INICIAL, ancho: 0 };
  let raiz: HTMLDivElement, canvas: HTMLCanvasElement, campo: HTMLInputElement;
  let motor: ReturnType<typeof createOrb> | undefined;
  let lanzada = $state(false);
  let fase = $derived(faseOrbe(abierto, estado, respuesta, lanzada));
  let mediaReducida = $state(false);
  let reducido = $derived(mediaReducida || movimientoReducido());
  let lista = $state(false);
  let programa = $state(0);
  let mostrando = $state(false);
  let textoTarjeta = $state('');
  let sacudida = $state(0);
  let componiendo = false;
  let ultimoFoco = 0, estadoAnterior: Estado = 'reposo';
  let cuadro = 0, anterior = 0;
  const especifica = $derived(!/^(pensando|comprobando sesión|disponible)[. …]*$/i.test(texto) && texto.trim());
  const etiqueta = $derived(lista ? 'Listo' : especifica || etiquetas[programa]);
  const entradaVisible = $derived(fase === 'reposo');

  onMount(() => {
    const media = window.matchMedia('(prefers-reduced-motion: reduce)');
    const actualizar = () => { mediaReducida = media.matches; };
    actualizar();
    media.addEventListener('change', actualizar);
    motor = createOrb(canvas, TAMAÑO, 24);
    return () => { media.removeEventListener('change', actualizar); cancelAnimationFrame(cuadro); };
  });

  function dibujar(dt: number) {
    const estilo = colores;
    motor?.dibujar(dt, {
      apertura: canales.orbK, opacidad: canales.orbAlpha, giro: canales.orbSpin,
      barrido: canales.orbSweep, vortice: canales.orbVortex, programa, estatico: reducido,
    }, estilo.luz, estilo.listo);
  }

  let colores = { luz: '', listo: '' };
  function actualizarColores() {
    const estilo = getComputedStyle(raiz);
    colores = { luz: estilo.getPropertyValue('--txt').trim(), listo: estilo.getPropertyValue('--ok').trim() };
  }

  function cuadroCanvas(ahora: number) {
    cuadro = 0;
    if (!activo || reducido || canales.orbAlpha <= .001) return;
    dibujar(Math.min(.05, Math.max(0, (ahora - anterior) / 1000)));
    anterior = ahora;
    cuadro = requestAnimationFrame(cuadroCanvas);
  }

  function activarCanvas() {
    if (!cuadro && activo && !reducido && canales.orbAlpha > .001) {
      anterior = performance.now();
      cuadro = requestAnimationFrame(cuadroCanvas);
    }
  }

  $effect(() => {
    if (!activo || reducido) { cancelAnimationFrame(cuadro); cuadro = 0; }
    if (activo) untrack(() => {
      if (reducido || canales.orbAlpha <= .001) dibujar(0);
      else activarCanvas();
    });
  });

  function pintar(valores: Record<string, number>) {
    Object.assign(canales, valores);
    for (const [canal, valor] of Object.entries(valores)) {
      if (canal.startsWith('orb')) continue;
      raiz.style.setProperty(`--${canal}`, canal === 'ancho' ? `${valor}px` : String(valor));
    }
    if (!activo) return;
    if (reducido || canales.orbAlpha <= .001) dibujar(0);
    else activarCanvas();
  }

  $effect(() => {
    const destino = fase;
    const sinMovimiento = reducido;
    const respuestaActual = destino === 'tarjeta' ? respuesta : '';
    const control = new AbortController();
    const { signal } = control;
    untrack(() => {
      const ancho = raiz.clientWidth;
      const bola = Math.min(BOLA, ancho);
      const animar = (pistas: Track[]) => play(pistas, signal, pintar);
      actualizarColores();
      void (async () => {
        if (destino === 'reposo') {
          lista = false;
          if (canales.formulario === 1 && !mostrando) return;
          if (sinMovimiento) pintar({ ancho });
          await animar([
            T('orbAlpha', canales.orbAlpha, 0, 0, 145), T('rotulo', canales.rotulo, 0, 0, 145),
            T('tarjeta', canales.tarjeta, 0, 0, 145), T('bola', canales.bola, 0, 0, 145),
            ...(sinMovimiento ? [] : [T('ancho', canales.ancho || ancho, ancho, 0, 220)]),
            T('formulario', canales.formulario, 1, 45, 220),
          ]);
          if (!signal.aborted) {
            pintar(INICIAL);
            mostrando = false;
            textoTarjeta = '';
            raiz.style.removeProperty('--ancho');
            canales.ancho = 0;
          }
          return;
        }
        lista = false;
        mostrando = true;
        if (destino === 'bola') {
          if (sinMovimiento) await animar([T('formulario', canales.formulario, 0, 0, 140), T('bola', canales.bola, 1, 0, 140)]);
          else await animar(launch(canales.ancho || ancho, bola, canales.formulario));
          await sleep(400, signal);
          if (!signal.aborted) lanzada = false;
          return;
        }
        if (destino === 'orbe') {
          programa = 0;
          pintar({ orbSweep: 0, orbVortex: 0 });
          if (sinMovimiento) {
            pintar({ ancho, orbK: 1 });
            await animar([...R_OUT(canales.formulario, canales.bola, canales.tarjeta), ...R_IN]);
          } else {
            if (canales.formulario > 0) await animar(launch(canales.ancho || ancho, bola, canales.formulario));
            if (signal.aborted) return;
            pintar({ ancho: bola, tarjeta: 0 });
            await animar(ASSEMBLE);
          }
          while (!signal.aborted) {
            await sleep(1150, signal);
            if (!signal.aborted) programa = (programa + 1) % etiquetas.length;
          }
          return;
        }
        pintar({ ancho: sinMovimiento ? ancho : bola, formulario: 0, bola: 0, orbAlpha: 1, orbK: 1, rotulo: 1 });
        lista = true;
        await animar(sinMovimiento ? R_RESOLVE : RESOLVE);
        if (signal.aborted) return;
        await animar(sinMovimiento ? R_CONDENSE : CONDENSE);
        if (signal.aborted) return;
        textoTarjeta = respuestaActual;
        await animar(sinMovimiento ? R_UNFOLD : UNFOLD(bola, raiz.clientWidth));
        if (!signal.aborted) raiz.style.removeProperty('--ancho');
      })();
    });
    return () => control.abort();
  });

  $effect(() => {
    if (!abierto || estado === 'error' || fase === 'orbe' || fase === 'tarjeta') lanzada = false;
  });

  $effect(() => {
    const devolver = enfocar !== ultimoFoco || (estado === 'error' && estadoAnterior !== 'error');
    ultimoFoco = enfocar;
    estadoAnterior = estado;
    if (devolver) void tick().then(() => { if (fase === 'reposo') campo.focus(); });
  });

  function enviar() {
    if (abierto || componiendo) return;
    if (!borrador.trim()) { sacudida++; return; }
    lanzada = true;
    preparar();
  }

  function teclado(evento: KeyboardEvent) {
    if (evento.key !== 'Enter' || evento.isComposing || evento.keyCode === 229) return;
    evento.preventDefault();
    if (!evento.shiftKey) enviar();
  }
</script>

<div bind:this={raiz} class="entrada-asistente" class:moviendo={mostrando} class:lista data-fase={fase}>
  <div class="forma" aria-hidden="true"></div>
  <button class="acceso" data-panda-acceso type="button" aria-expanded={abierto}
    aria-label={abierto ? 'Cerrar asistente' : 'Abrir asistente'}
    aria-keyshortcuts="Control+Alt+P Meta+Alt+P"
    title={`${abierto ? 'Cerrar' : 'Abrir'} asistente · Ctrl/⌘ + Alt + P`} onclick={alternar}>
    <Icono nombre="destellos" />
  </button>
  <form class="entrada" inert={!entradaVisible} onsubmit={(e) => { e.preventDefault(); enviar(); }}>
    <input bind:this={campo} bind:value={borrador} readonly={abierto}
      aria-label="Mensaje para el asistente" placeholder="¿Qué quieres resolver?" maxlength="3000"
      onkeydown={teclado} oncompositionstart={() => componiendo = true} oncompositionend={() => componiendo = false} />
    <button type="submit" aria-label="Preparar mensaje en el asistente" disabled={abierto || !borrador.trim()} title="Revisar antes de enviar">
      <Icono nombre="arriba" />
    </button>
  </form>
  {#if sacudida}
    {#key sacudida}<span class="sacudida" aria-hidden="true"></span>{/key}
  {/if}
  <canvas bind:this={canvas} class="orbe" aria-hidden="true"></canvas>
  <span class="rotulo" aria-hidden="true">
    <span class="nombre-etiqueta" title={etiqueta}>{etiqueta}</span>
    {#if fase === 'orbe' && !lista}<span class="puntos"><i></i><i></i><i></i></span>{/if}
  </span>
  <div class="tarjeta-respuesta" aria-hidden="true">
    {#if textoTarjeta && mostrando}
      {#key textoTarjeta}<TextoRespuesta texto={textoTarjeta} unaLinea animar={!reducido} />{/key}
    {/if}
  </div>
  <span class="solo-lector" role="status" aria-live="polite">{texto}</span>
</div>

<style>
  @property --quimera-orbe-angle { syntax:'<angle>'; inherits:false; initial-value:35deg }
  .entrada-asistente{position:relative;isolation:isolate;display:flex;align-items:center;min-width:0;min-height:62px;color:var(--txt)}
  .forma{position:absolute;z-index:-1;inset-block:6px;left:50%;width:min(100%,var(--ancho,100%));transform:translateX(-50%);border-radius:999px;border:1px solid var(--linea2);overflow:hidden;background:var(--glass-reflejo,none),var(--barra-cristal);box-shadow:var(--sombra-ventana)}
  .forma::before{content:'';position:absolute;inset:0;padding:1px;border-radius:inherit;background:conic-gradient(from var(--quimera-orbe-angle,35deg),var(--pri-t),var(--rojo),var(--a2),var(--pri),var(--pri-t));mask:linear-gradient(#fff 0 0) content-box,linear-gradient(#fff 0 0);mask-composite:exclude;opacity:calc(var(--formulario,1) * .8);animation:mo-spin 7s linear infinite}
  .forma::after{content:'';position:absolute;inset:1px 12%;background:radial-gradient(ellipse at bottom,color-mix(in srgb,var(--pri-t) 25%,transparent),transparent 72%);opacity:var(--formulario,1);animation:mo-drift 5s var(--e-out) infinite alternate}
  .moviendo .forma{box-shadow:none}
  .moviendo:not(.lista) .forma{border-color:color-mix(in srgb,var(--pri) calc(var(--bola,0) * 72%),transparent)}
  .lista .forma{border-color:color-mix(in srgb,var(--ok) 55%,var(--linea));background:linear-gradient(100deg,var(--okf),transparent),var(--barra-cristal)}
  .acceso{display:grid;place-items:center;min-height:48px;min-width:48px;flex:none;margin-inline-start:2px;border-radius:999px;color:var(--pri-t,var(--txt))}
  .acceso:hover{background:var(--hover)}
  .entrada{display:flex;align-items:center;gap:4px;flex:1;min-width:0;padding-right:5px;opacity:var(--formulario,1)}
  input{min-width:0;width:100%;padding:8px 4px;border:0;background:transparent;color:var(--txt);font:var(--f-sec) var(--sans)}
  input::placeholder{color:var(--txt2);opacity:1}
  .entrada button{display:grid;place-items:center;flex:none;min-width:40px;min-height:40px;border-radius:999px;background:var(--pri);color:var(--sobre-pri)}
  .entrada button:disabled{background:var(--panel-2);color:var(--txt2)}
  :is(button,input):focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px;border-radius:var(--r-control)}
  .orbe{position:absolute;pointer-events:none;left:50%;top:50%;transform:translate(-50%,-50%);width:60px;height:60px}
  .rotulo{position:absolute;left:calc(50% + 27px);right:3px;display:flex;align-items:center;gap:5px;min-width:0;opacity:var(--rotulo,0);pointer-events:none;color:var(--txt2);font-size:var(--f-sec)}
  .nombre-etiqueta{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .lista .rotulo{color:var(--ok)}
  .puntos{display:inline-flex;gap:2px}
  .puntos i{width:3px;height:3px;border-radius:50%;background:currentColor;animation:mo-dot 1.2s linear infinite}
  .puntos i:nth-child(2){animation-delay:150ms}.puntos i:nth-child(3){animation-delay:300ms}
  .tarjeta-respuesta{position:absolute;inset-inline:50px 14px;pointer-events:none;opacity:var(--tarjeta,0);color:var(--txt);font-size:var(--f-sec)}
  .sacudida{position:absolute;inset:6px 0;border:1px solid var(--rojo);border-radius:999px;pointer-events:none;animation:mo-shake 240ms var(--e-out) both}
  .solo-lector{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
  @keyframes mo-spin{to{--quimera-orbe-angle:395deg}}
  @keyframes mo-drift{from{transform:translateX(-14%)}to{transform:translateX(14%)}}
  @keyframes mo-dot{0%,80%,100%{opacity:.25}40%{opacity:1}}
  @keyframes mo-shake{25%{transform:translateX(-4px)}70%{transform:translateX(4px)}100%{opacity:0}}
  @media(prefers-reduced-motion:reduce){
    .forma::before,.forma::after,.puntos i{animation:none}
    .sacudida{animation:none;opacity:0}
  }
  :global([data-estimulacion='reducida']) .forma::before,
  :global([data-estimulacion='reducida']) .forma::after,
  :global([data-estimulacion='reducida']) .puntos i{animation:none}
  :global([data-estimulacion='reducida']) .sacudida{animation:none;opacity:0}
</style>
