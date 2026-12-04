<script lang="ts">
  import { tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { Estado } from './modelo';
  import { faseOrbe } from './orbeTiempo';
  import TextoRespuesta from './TextoRespuesta.svelte';

  let { borrador = $bindable(''), abierto, estado, texto, respuesta, activo, enfocar, alternar, preparar }: {
    borrador?: string; abierto: boolean; estado: Estado; texto: string; respuesta: string;
    activo: boolean; enfocar: number; alternar: () => void; preparar: () => void;
  } = $props();
  let campo = $state<HTMLInputElement>();
  let lanzada = $state(false);
  const fase = $derived(faseOrbe(abierto, estado, respuesta, lanzada));
  const pendiente = $derived(fase === 'bola' || fase === 'orbe');
  const etiqueta = $derived(fase === 'bola' ? 'Preparando…' : texto.trim() || 'En curso…');
  const etiquetaEstado = $derived(pendiente ? etiqueta : texto);
  let componiendo = false;
  let ultimoFoco = 0, estadoAnterior: Estado = 'reposo';

  $effect(() => {
    if (!abierto || estado !== 'reposo') lanzada = false;
  });

  $effect(() => {
    const devolver = enfocar !== ultimoFoco || (estado === 'error' && estadoAnterior !== 'error');
    ultimoFoco = enfocar;
    estadoAnterior = estado;
    if (devolver) void tick().then(() => { if (fase === 'reposo') campo?.focus(); });
  });

  function enviar() {
    if (abierto || componiendo || !borrador.trim()) return;
    lanzada = true;
    preparar();
  }

  function teclado(evento: KeyboardEvent) {
    if (evento.key !== 'Enter' || evento.isComposing || evento.keyCode === 229) return;
    evento.preventDefault();
    if (!evento.shiftKey) enviar();
  }
</script>

<div class="entrada-asistente" class:lista={fase === 'tarjeta'}>
  <div class="forma" aria-hidden="true"></div>
  <button class="acceso" data-panda-acceso type="button" aria-expanded={abierto}
    aria-label={abierto ? 'Cerrar asistente' : 'Abrir asistente'}
    aria-keyshortcuts="Control+Alt+P Meta+Alt+P"
    title={`${abierto ? 'Cerrar' : 'Abrir'} asistente · Ctrl/⌘ + Alt + P`} onclick={alternar}>
    <Icono nombre="destellos" />
  </button>
  {#if fase === 'reposo'}
    <form class="entrada" onsubmit={(e) => { e.preventDefault(); enviar(); }}>
      <input bind:this={campo} bind:value={borrador} readonly={abierto}
        aria-label="Mensaje para el asistente" placeholder="¿Qué quieres resolver?" maxlength="3000"
        onkeydown={teclado} oncompositionstart={() => componiendo = true} oncompositionend={() => componiendo = false} />
      <button type="submit" aria-label="Preparar mensaje en el asistente" disabled={abierto || !borrador.trim()} title="Revisar antes de enviar">
        <Icono nombre="arriba" />
      </button>
    </form>
  {:else if pendiente}
    <span class="rotulo" aria-hidden="true">
      <span class="nombre-etiqueta" title={etiqueta}>{etiqueta}</span>
      {#if activo}<span class="puntos"><i></i><i></i><i></i></span>{/if}
    </span>
  {:else}
    <div class="tarjeta-respuesta" aria-hidden="true"><TextoRespuesta texto={respuesta} unaLinea /></div>
  {/if}
  <span class="solo-lector" role="status" aria-live="polite">{etiquetaEstado}</span>
</div>

<style>
  .entrada-asistente{position:relative;isolation:isolate;display:flex;align-items:center;min-width:0;min-height:62px;color:var(--txt)}
  .forma{position:absolute;z-index:-1;inset:6px 0;border-radius:999px;border:1px solid var(--linea2);overflow:hidden;background:var(--glass-reflejo,none),var(--barra-cristal);box-shadow:var(--sombra-ventana)}
  .forma::before{content:'';position:absolute;inset:0;padding:1px;border-radius:inherit;background:conic-gradient(from 35deg,var(--pri-t),var(--rojo),var(--a2),var(--pri),var(--pri-t));mask:linear-gradient(#fff 0 0) content-box,linear-gradient(#fff 0 0);mask-composite:exclude;opacity:.8;}
  .forma::after{content:'';position:absolute;inset:1px 12%;background:radial-gradient(ellipse at bottom,color-mix(in srgb,var(--pri-t) 25%,transparent),transparent 72%);opacity:1;}
  .lista .forma{border-color:color-mix(in srgb,var(--ok) 55%,var(--linea));background:linear-gradient(100deg,var(--okf),transparent),var(--barra-cristal)}
  .acceso{display:grid;place-items:center;min-height:48px;min-width:48px;flex:none;margin-inline-start:2px;border-radius:999px;color:var(--pri-t,var(--txt))}
  .acceso:hover{background:var(--hover)}
  .entrada{display:flex;align-items:center;gap:4px;flex:1;min-width:0;padding-right:5px}
  input{min-width:0;width:100%;padding:8px 4px;border:0;background:transparent;color:var(--txt);font:var(--f-sec) var(--sans)}
  input::placeholder{color:var(--txt2);opacity:1}
  .entrada button{display:grid;place-items:center;flex:none;min-width:40px;min-height:40px;border-radius:999px;background:var(--pri);color:var(--sobre-pri)}
  .entrada button:disabled{background:var(--panel-2);color:var(--txt2)}
  :is(button,input):focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px;border-radius:var(--r-control)}
  .rotulo{padding-inline:4px 14px;display:flex;align-items:center;gap:5px;min-width:0;pointer-events:none;color:var(--txt2);font-size:var(--f-sec)}
  .nombre-etiqueta{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .puntos{display:inline-flex;gap:2px}
  .puntos i{width:3px;height:3px;border-radius:50%;background:currentColor;animation:mo-dot 1.2s linear infinite}
  .puntos i:nth-child(2){animation-delay:150ms}.puntos i:nth-child(3){animation-delay:300ms}
  .tarjeta-respuesta{min-width:0;padding-inline:0 14px;color:var(--txt);font-size:var(--f-sec)}
  .solo-lector{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
  @keyframes mo-dot{0%,80%,100%{opacity:.25}40%{opacity:1}}
  @media(prefers-reduced-motion:reduce){.puntos i{animation:none}}
  :global([data-estimulacion='reducida']) .puntos i{animation:none}
</style>
