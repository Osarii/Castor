<script lang="ts">
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import Icono from "$lib/ui/Icono.svelte";
  import type { ProtectionStatus } from "./browserPrivacy";
  let {
    status,
    ready,
    blocked,
    address,
   
    history = [],
    hasPage,
    onopen,
    onresume,
  }: {
    status: ProtectionStatus | null;
    ready: boolean;
    blocked: boolean;
    address: string;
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
  sondearVisible(() => { now = new Date(); }, 30_000);
  const recent = $derived([...new Set(history)].slice(-6).reverse());
  const format = (value: number | undefined) =>
    value === undefined ? "—" : value.toLocaleString("es-CR");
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
    <h2>Abrí el proyecto para ver la página</h2>
  {:else}
  <div class="center">
    <h2>¿Qué querés abrir?</h2>
    <time datetime={now.toISOString()}>{new Intl.DateTimeFormat("es-CR", {weekday: "long", day: "numeric", month: "long", hour: "2-digit", minute: "2-digit"}).format(now)}</time>
    <form onsubmit={(event) => {
      event.preventDefault();
      if (ready && !blocked && input.trim()) onopen(input.trim());
    }}>
      <input aria-label="Abrir dirección local desde inicio" bind:value={input} placeholder="Dirección de tu proyecto" spellcheck="false" />
      <button disabled={!ready || blocked || !input.trim()} aria-label="Abrir dirección local"><Icono nombre="sig" /></button>
    </form>
    {#if hasPage}<button class="control-vista primaria-vista" use:relleno onclick={onresume}>Volver a la página</button>{/if}
    {#if recent.length}
      <nav class="shortcuts" aria-label="Visitados en esta sesión">
        {#each recent as target}
          <button disabled={blocked || !ready} title={label(target)} onclick={() => onopen(target)}>
            {label(target)}
          </button>
        {/each}
      </nav>
    {/if}
  </div>
  <footer>
    <div class="stats" aria-label="Actividad de esta sesión">
      <div><strong>{format(status?.adblock_blocked)}</strong><span>Anuncios y rastreadores bloqueados</span></div>
      <div><strong>{format(status?.checked)}</strong><span>Solicitudes revisadas</span></div>
      <div><strong>{format(status?.policy_blocked)}</strong><span>Otros destinos bloqueados</span></div>
    </div>
    <p class="protection">{status ? status.enabled ? "Protecciones activas" : "Bloqueo de anuncios pausado" : "Se ve al abrir el proyecto"}</p>
  </footer>
  {/if}
</section>

<style>
  .start { display:flex; flex-direction:column; align-items:center; box-sizing:border-box; min-height:100%; padding:24px; text-align:center; }
  .start-empty { justify-content:center; }
  .center { display:grid; justify-items:center; inline-size:min(100%, 620px); margin:auto; }
  h2 { margin:0; font-size:clamp(34px, 5vw, 46px); line-height:1.05; }
  time { margin:8px 0 22px; color:var(--txt2); font-size:17px; font-variant-numeric:tabular-nums; }
  form { display:flex; align-items:center; inline-size:100%; margin-bottom:16px; padding:6px 6px 6px 20px; border-radius:26px; background:var(--hoy-fila); }
  form:has(input:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  input { flex:1; min-width:0; block-size:40px; border:0; outline:none; background:none; color:var(--txt); font-size:16px; }
  form button { display:grid; place-items:center; inline-size:40px; block-size:40px; border-radius:50%; color:var(--txt2); }
  form button:hover:not(:disabled) { background:var(--hoy-suave); color:var(--hoy-titulo); }
  .shortcuts { display:flex; flex-wrap:wrap; justify-content:center; gap:4px; margin-top:16px; }
  .shortcuts button { min-block-size:32px; padding:0 12px; border-radius:16px; color:var(--txt2); font-size:14px; font-weight:600; overflow-wrap:anywhere; }
  .shortcuts button:hover:not(:disabled) { background:var(--hoy-fila); color:var(--hoy-titulo); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  button:disabled { opacity:.5; }
  footer { color:var(--txt2); font-size:14px; }
  .stats { display:flex; flex-wrap:wrap; justify-content:center; gap:4px 22px; }
  .stats > div { display:flex; gap:6px; }
  .stats strong { color:var(--txt); font-weight:600; font-variant-numeric:tabular-nums; }
  .protection { margin:6px 0 0; }
</style>
