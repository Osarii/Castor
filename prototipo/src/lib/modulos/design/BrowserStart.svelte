<script lang="ts">
  import { onMount } from "svelte";
  import Icono from "$lib/ui/Icono.svelte";
  import type { ProtectionStatus } from "./browserPrivacy";
  let {
    status,
    ready,
    blocked,
    address,
    name,
    history = [],
    hasPage,
    onopen,
    onresume,
  }: {
    status: ProtectionStatus | null;
    ready: boolean;
    blocked: boolean;
    address: string;
    name: string;
    history?: string[];
    hasPage: boolean;
    onopen: (url: string) => void;
    onresume: () => void;
  } = $props();
  let input = $state(""),
    now = $state(new Date());
  $effect(() => {
    input = address;
  });
  onMount(() => {
    const timer = setInterval(() => (now = new Date()), 30_000);
    return () => clearInterval(timer);
  });
  const recent = $derived([...new Set(history)].slice(-6).reverse());
  const format = (value: number | undefined) =>
    value === undefined ? "—" : value.toLocaleString("es");
  function label(raw: string) {
    try {
      const u = new URL(raw);
      return u.host + (u.pathname === "/" ? "" : u.pathname);
    } catch {
      return raw;
    }
  }
</script>

<section class="start" class:start-empty={!ready} aria-label="Inicio del navegador">
  {#if !ready}
    <div class="unconnected"><span><Icono nombre="panel" /></span><h2>Abre el proyecto para ver la página</h2><p>Al abrirlo se cargará la vista previa.</p></div>
  {:else}
  <header class="start-top">
    <span class="session"><span class:connected={ready}></span>{name || "Tu espacio de trabajo"}</span>
    <span class="connection">{ready ? "Proyecto conectado" : "Sin conexión al proyecto"}</span>
  </header>
  <div class="center">
    <p class="eyebrow">QUIMERA · NAVEGADOR</p>
    <h2>Un espacio para explorar.<br /><em>Y construir.</em></h2>
    <div class="clock">
      <time datetime={now.toISOString()}>{new Intl.DateTimeFormat("es", {hour: "2-digit", minute: "2-digit"}).format(now)}</time>
      <span>{new Intl.DateTimeFormat("es", {weekday: "long", day: "numeric", month: "long"}).format(now)}</span>
    </div>
    <form onsubmit={(event) => {
      event.preventDefault();
      if (ready && !blocked && input.trim()) onopen(input.trim());
    }}>
      <Icono nombre="buscar" />
      <input aria-label="Abrir dirección local desde inicio" bind:value={input} placeholder="Abre la dirección de tu proyecto" spellcheck="false" />
      <button disabled={!ready || blocked || !input.trim()} aria-label="Abrir dirección local"><Icono nombre="sig" /></button>
    </form>
    <p class="hint">{ready ? "Navega por los servidores locales de tu proyecto." : "Selecciona un proyecto y pulsa «Abrir proyecto» para empezar."}</p>
    {#if hasPage}<button class="resume" onclick={onresume}>Continuar en el proyecto <Icono nombre="sig" /></button>{/if}
    {#if recent.length}
      <nav class="shortcuts" aria-label="Visitados en esta sesión">
        {#each recent as target}
          <button disabled={blocked || !ready} title={label(target)} onclick={() => onopen(target)}>
            <span><Icono nombre="portatil" /></span><small>{label(target)}</small>
          </button>
        {/each}
      </nav>
    {/if}
  </div>
  <footer>
    <div class="stats" aria-label="Actividad de esta sesión">
      <div><strong>{format(status?.adblock_blocked)}</strong><span>Anuncios y rastreadores bloqueados</span></div>
      <div><strong>{format(status?.checked)}</strong><span>Solicitudes revisadas</span></div>
      <div><strong>{format(status?.policy_blocked)}</strong><span>Destinos bloqueados por la política local</span></div>
    </div>
    <p class="protection"><Icono nombre="escudo" />{status ? status.enabled ? "Protecciones activas" : "Bloqueo de anuncios pausado" : "Actividad disponible al abrir el proyecto"}<span>Esta sesión · Acceso local</span></p>
  </footer>
  {/if}
</section>

<style>
  .start {
    min-height: 440px; height: 100%; box-sizing: border-box;
    display: flex; flex-direction: column; padding: 24px clamp(20px, 4vw, 60px);
    color: var(--txt); background: var(--bg); position: relative; isolation: isolate;
    overflow: auto;
  }
  .start-top { display: flex; justify-content: space-between; gap: 16px; align-items: center; font-size: 0.6875rem; color: var(--txt2); }
  .session { display: flex; gap: 8px; align-items: center; }
  .session > span { width: 6px; height: 6px; border-radius: 50%; background: var(--txt3); }
  .session > .connected { background: var(--ok); box-shadow: 0 0 0 4px color-mix(in srgb, var(--ok) 12%, transparent); }
  .connection { font-size: 0.625rem; color: var(--txt3); }
  .center { width: min(100%, 650px); margin: auto; padding: 44px 0; text-align: center; }
  .eyebrow { font-size: 0.625rem; letter-spacing: .22em; color: var(--txt2); }
  h2 { font-size: clamp(1.5rem, calc(2.6vw * var(--escala-texto, 1)), 2.375rem); font-weight: 450; line-height: 1.15; letter-spacing: -.055em; margin: 24px 0; }
  h2 em { font-family: Georgia, serif; font-weight: 400; color: var(--txt2); }
  .clock { display: flex; flex-direction: column; gap: 4px; margin-bottom: 26px; }
  time { font-size: 1.6875rem; letter-spacing: -.04em; font-variant-numeric: tabular-nums; }
  .clock > span { font-size: 0.6875rem; color: var(--txt3); }
  form { display: flex; align-items: center; gap: 12px; padding: 8px 9px 8px 18px; border: 1px solid var(--linea2); border-radius: 18px; background: var(--panel); box-shadow: none; }
  form:focus-within { outline: 2px solid var(--pri-t); outline-offset: 3px; }
  form :global(.ic) { color: var(--txt2); flex-shrink: 0; }
  input { min-width: 0; width: 100%; background: transparent !important; border: 0 !important; padding: 10px 0 !important; outline: 0; font: inherit; font-size: 0.75rem; }
  form button { display: grid; place-items: center; border: 0 !important; border-radius: 12px !important; background: var(--txt) !important; padding: 10px !important; }
  form button :global(.ic) { color: var(--bg); }
  .hint { font-size: 0.625rem; line-height: 1.6; color: var(--txt3); margin: 14px 0 0; }
  .resume { display: inline-flex; gap: 8px; align-items: center; margin-top: 18px; background: transparent !important; border: 0 !important; font-size: 0.6875rem; color: var(--pri-t) !important; }
  .shortcuts { display: flex; justify-content: center; flex-wrap: wrap; gap: 12px; margin-top: 28px; }
  .shortcuts button { display: flex; flex-direction: column; align-items: center; gap: 8px; width: 80px; padding: 6px !important; border: 0 !important; background: transparent !important; }
  .shortcuts button > span { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 14px; background: var(--panel); border: 1px solid var(--linea); }
  .shortcuts small { max-width: 80px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.625rem; color: var(--txt2); }
  button:focus-visible { outline: 2px solid var(--pri-t); outline-offset: 3px; }
  button:disabled { opacity: .45; }
  .stats { display: grid; grid-template-columns: repeat(3, 1fr); border-top: 1px solid var(--linea2); padding: 22px 0; gap: 24px; }
  .stats strong { display: block; font-size: 1.5625rem; font-weight: 450; letter-spacing: -.04em; font-variant-numeric: tabular-nums; }
  .stats span { display: block; font-size: 0.625rem; color: var(--txt2); line-height: 1.5; margin-top: 4px; }
  .protection { display: flex; align-items: center; gap: 7px; font-size: 0.625rem; color: var(--txt2); margin: 0; padding-bottom: 2px; flex-wrap: wrap; }
  .protection :global(.ic) { width: 14px; height: 14px; color: var(--ok); }
  .protection > span { margin-left: auto; color: var(--txt3); }
  .start-empty { min-height:320px; display:grid; place-items:center; padding:24px; }
  .unconnected { display:flex; flex-direction:column; align-items:center; gap:12px; text-align:center; }
  .unconnected > span { width:48px; height:48px; display:grid; place-items:center; background:var(--sel); border:1px solid var(--focus-line); color:var(--pri-t); border-radius:14px; }
  .unconnected h2 { font: 650 1.125rem/1.3 var(--sans); letter-spacing:-.03em; margin:0; }
  .unconnected p { font-size: 0.8125rem; color:var(--txt2); margin:0; }
  @media (max-width: 600px) { .connection { display: none; } .start { padding: 18px; } .stats { gap: 12px; } .center { padding-block: 30px; } .protection > span { margin-left: 0; } }
</style>
