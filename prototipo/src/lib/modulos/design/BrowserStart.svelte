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

<section class="start" aria-label="Inicio del navegador">
  <div class="start-top">
    <span class="session"><span></span>Espacio de {name || "tu proyecto"}</span
    ><time datetime={now.toISOString()}
      >{new Intl.DateTimeFormat("es", {
        hour: "2-digit",
        minute: "2-digit",
      }).format(now)}</time
    >
  </div>
  <div class="stats" aria-label="Actividad de esta sesión">
    <div>
      <strong>{format(status?.adblock_blocked)}</strong><span
        >Anuncios y rastreadores bloqueados</span
      >
    </div>
    <div>
      <strong>{format(status?.checked)}</strong><span
        >Solicitudes revisadas</span
      >
    </div>
    <div>
      <strong>{format(status?.policy_blocked)}</strong><span
        >Otros destinos bloqueados</span
      >
    </div>
  </div>
  <div class="center">
    <div class="wordmark">
      <span>C</span>Castor<span class="browser-label">Navegador</span>
    </div>
    <h2>Tu proyecto empieza aquí.</h2>
    <p>
      Explora, selecciona y mejora. Con las protecciones de tu espacio de
      trabajo.
    </p>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        if (ready && !blocked && input.trim()) onopen(input.trim());
      }}
    >
      <Icono nombre="buscar" /><input
        aria-label="Abrir dirección local desde inicio"
        bind:value={input}
        placeholder="http://localhost:5173"
        spellcheck="false"
      />
      <button
        disabled={!ready || blocked || !input.trim()}
        aria-label="Abrir dirección local"><Icono nombre="sig" /></button
      >
    </form>
    {#if !ready}<p class="hint">
        Elige el proyecto y pulsa «Abrir proyecto» en la configuración superior.
      </p>{:else}<p class="hint">
        Solo servidores HTTP(S) locales del proyecto. Las protecciones no
        amplían el acceso de red.
      </p>{/if}
    {#if hasPage}<button class="resume" onclick={onresume}
        >Continuar en el proyecto <Icono nombre="sig" /></button
      >{/if}
    {#if recent.length}<nav
        class="shortcuts"
        aria-label="Visitados en esta sesión"
      >
        {#each recent as target}<button
            disabled={blocked || !ready}
            title={label(target)}
            onclick={() => onopen(target)}
            ><span><Icono nombre="portatil" /></span><small
              >{label(target)}</small
            ></button
          >{/each}
      </nav>{/if}
  </div>
  <footer>
    <Icono nombre="escudo" /><span
      >Motor de bloqueo de Brave · {status
        ? status.enabled
          ? "Protecciones activas"
          : "Bloqueo de anuncios pausado"
        : "Abre el proyecto para consultar la actividad"}</span
    ><small>Contadores reales · Esta sesión</small>
  </footer>
</section>

<style>
  .start {
    height: 100%;
    min-height: 380px;
    display: flex;
    flex-direction: column;
    padding: 24px 30px;
    box-sizing: border-box;
    background: var(--bg);
    color: var(--txt);
    overflow: auto;
  }
  .start-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
  }
  .session {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--txt2);
  }
  .session > span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--pri-t);
  }
  time {
    font-size: 28px;
    font-weight: 400;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
  }
  .stats {
    display: flex;
    gap: 36px;
    flex-wrap: wrap;
    margin: 24px 0;
  }
  .stats > div {
    max-width: 170px;
  }
  .stats strong {
    display: block;
    font-size: 32px;
    font-weight: 500;
    letter-spacing: -0.05em;
    font-variant-numeric: tabular-nums;
    color: var(--pri-t);
  }
  .stats > div:nth-child(2) strong {
    color: var(--ok);
  }
  .stats > div:nth-child(3) strong {
    color: var(--atn);
  }
  .stats span {
    display: block;
    font-size: 11px;
    line-height: 1.5;
    color: var(--txt2);
    margin-top: 3px;
  }
  .center {
    width: min(100%, 620px);
    margin: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 24px 0 40px;
    text-align: center;
  }
  .wordmark {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.05em;
  }
  .wordmark > span:first-child {
    width: 34px;
    height: 38px;
    display: grid;
    place-items: center;
    border: 1px solid var(--linea2);
    border-radius: 10px;
    color: var(--ok);
    background: var(--panel);
    font-size: 24px;
  }
  .browser-label {
    font-size: 11px;
    font-weight: 400;
    letter-spacing: 0.04em;
    color: var(--txt3);
    align-self: flex-end;
    padding-bottom: 4px;
  }
  .center h2 {
    font-size: 22px;
    font-weight: 500;
    margin: 24px 0 8px;
    letter-spacing: -0.03em;
  }
  .center > p {
    color: var(--txt2);
    font-size: 12px;
    line-height: 1.7;
    max-width: 390px;
    margin: 0 0 22px;
  }
  form {
    display: flex;
    align-items: center;
    width: 100%;
    gap: 12px;
    padding: 8px 10px 8px 16px;
    border: 1px solid var(--linea2);
    border-radius: 14px;
    background: var(--panel);
    box-sizing: border-box;
    text-align: left;
  }
  form:focus-within {
    outline: 2px solid var(--pri);
  }
  form :global(.ic) {
    color: var(--txt3);
  }
  input {
    min-width: 0;
    flex: 1;
    background: transparent !important;
    border: 0 !important;
    outline: 0;
    padding: 7px !important;
    font: inherit;
    font-size: 13px;
  }
  form button {
    display: grid;
    place-items: center;
    border: 0 !important;
    background: var(--pri) !important;
    border-radius: 9px !important;
    padding: 8px !important;
  }
  form button :global(.ic) {
    color: var(--sobre-pri);
  }
  form button:disabled {
    opacity: 0.4;
  }
  .center .hint {
    font-size: 10px;
    margin: 10px 0 0;
    color: var(--txt3);
  }
  .resume {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 18px;
    font-size: 12px;
    background: transparent !important;
    border: 0 !important;
    color: var(--pri-t) !important;
  }
  .shortcuts {
    display: flex;
    justify-content: center;
    gap: 14px;
    flex-wrap: wrap;
    margin-top: 22px;
  }
  .shortcuts button {
    width: 78px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    background: transparent !important;
    border: 0 !important;
    padding: 4px !important;
  }
  .shortcuts button > span {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border: 1px solid var(--linea);
    border-radius: 12px;
    background: var(--panel);
  }
  .shortcuts small {
    max-width: 78px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10px;
    color: var(--txt2);
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 7px;
    color: var(--txt3);
    font-size: 10px;
    line-height: 1.5;
  }
  footer :global(.ic) {
    width: 13px;
    height: 13px;
    color: var(--ok);
  }
  footer small {
    margin-left: auto;
    font-size: 10px;
  }
  @media (max-width: 650px) {
    .start {
      padding: 16px;
      min-height: 380px;
    }
    .stats {
      gap: 18px;
      margin: 14px 0;
    }
    .stats > div {
      flex: 1;
      min-width: 75px;
    }
    .stats strong {
      font-size: 25px;
    }
    .stats span {
      font-size: 10px;
    }
    .center {
      padding-block: 12px 24px;
    }
    .center h2 {
      font-size: 20px;
    }
    time {
      font-size: 22px;
    }
    footer small {
      margin-left: 0;
    }
    .session {
      font-size: 10px;
    }
  }
</style>
