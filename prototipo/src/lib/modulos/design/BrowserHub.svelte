<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy, type Snippet } from "svelte";
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import Icono from "$lib/ui/Icono.svelte";
  import BrowserStart from "./BrowserStart.svelte";
  import { command } from "./service";
  import { protectionStatus, type ProtectionStatus } from "./browserPrivacy";
  let {
    project,
    ready,
    blocked,
    home = $bindable(true),
    hasPage,
    name,
    address,
    history,
    onopen,
    sinPagina,
    children,
  }: {
    project: string;
    ready: boolean;
    blocked: boolean;
    home?: boolean;
    hasPage: boolean;
    name: string;
    address: string;
    history: string[];
    onopen: (url: string) => Promise<void>;
    sinPagina?: Snippet;
    children: Snippet;
  } = $props();
  let status = $state<ProtectionStatus | null>(null),
    error = $state(""),
    loadError = $state(""),
    message = $state("");
  let rules = $state(""),
    saving = $state(false);
  let panel: HTMLDetailsElement | undefined,
    generation = 0,
    loading = false;
  function accept(value: unknown) {
    const next = protectionStatus(value);
    if (!status || rules === status.custom_rules) rules = next.custom_rules;
    status = next;
  }
  async function load(id: string, ticket: number) {
    if (loading || !id) return;
    loading = true;
    try {
      const value = await command(id, "protection_status");
      if (id === project && ticket === generation) {
        accept(value);
        loadError = "";
      }
    } catch (e) {
      if (id === project && ticket === generation) loadError = String(e);
    } finally {
      loading = false;
    }
  }
  $effect(() => {
    const id = project,
      available = ready,
      ticket = ++generation;
    status = null;
    rules = "";
    error = "";
    loadError = "";
    message = "";
    if (available) void load(id, ticket);
  });
  sondearVisible(async () => {
    if (ready && !blocked && !saving) await load(project, generation);
  }, 2000, undefined, false);
  onDestroy(() => { generation++; });
  async function change(action: string, data: Record<string, unknown> = {}) {
    if (!ready || blocked || saving) return;
    const id = project,
      ticket = generation;
    saving = true;
    error = "";
    message = "";
    try {
      const value = await command(id, action, data);
      if (id === project && ticket === generation) {
        accept(value);
        message =
          "Protecciones actualizadas. Los cambios se aplican a las siguientes solicitudes.";
      }
    } catch (e) {
      if (id === project && ticket === generation) error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<svelte:window
  onpointerdown={(event) => {
    if (
      panel?.open &&
      event.target instanceof Node &&
      !panel.contains(event.target)
    )
      panel.open = false;
  }}
  onkeydown={(event) => {
    if (event.key === "Escape" && panel?.open) {
      panel.open = false;
      panel.querySelector("summary")?.focus();
    }
  }}
/>
<div class="browser-hub">
  <div class="privacy-bar" hidden={!ready}>
    <button
      class="home"
      aria-label="Inicio del navegador"
      aria-pressed={home || !hasPage}
      onclick={() => (home = true)}
      ><Icono nombre="globo" /><span>Inicio</span></button
    >
    <span class="context">{name || "Navegador de proyecto"}</span>
    <details use:plegable class="shields" bind:this={panel}>
      <summary aria-label="Protecciones del navegador"
        ><Icono nombre="escudo" /><span>Protecciones</span>{#if status}<b
            >{status.adblock_blocked + status.policy_blocked}</b
          >{/if}</summary
      >
      <section class="shield-panel" aria-label="Panel de protecciones">
        <header>
          <div>
            <small>NAVEGADOR DE QUIMERA</small>
            <h2>Protecciones</h2>
          </div>
          <Icono nombre="escudo" />
        </header>
        <p>
          Motor de bloqueo de Brave. Actividad de este proyecto durante la
          sesión actual.
        </p>
        <div class="toggle-row">
          <div>
            <strong>Anuncios y rastreadores</strong><small
              >{status
                ? status.enabled
                  ? "Bloqueo activo"
                  : "Bloqueo pausado"
                : "Abre el proyecto para consultar el motor"}</small
            >
          </div>
          <button
            role="switch"
            aria-label="Bloquear anuncios y rastreadores"
            aria-checked={status?.enabled ?? false}
            disabled={!status || blocked || saving}
            onclick={() =>
              void change("protection_enabled", { enabled: !status?.enabled })}
            ><span></span></button
          >
        </div>
        <dl>
          <div>
            <dt>Bloqueados por filtros</dt>
            <dd>{status?.adblock_blocked ?? "—"}</dd>
          </div>
          <div>
            <dt>Otros destinos bloqueados</dt>
            <dd>{status?.policy_blocked ?? "—"}</dd>
          </div>
          <div>
            <dt>Solicitudes permitidas</dt>
            <dd>{status?.allowed ?? "—"}</dd>
          </div>
        </dl>
        <p class="boundary">
          <Icono nombre="candado" />El acceso sigue limitado a servidores
          locales, incluso al pausar el bloqueo.
        </p>
        <details use:plegable class="advanced">
          <summary>Filtros adicionales</summary><label
            >Reglas de red Adblock<textarea
              bind:value={rules}
              rows="4"
              maxlength="65536"
              placeholder="/publicidad.js$script"
              spellcheck="false"
            ></textarea></label
          ><small
            >Esta sesión · Hasta 64 KiB y 1000 líneas. No se ejecutan filtros
            cosméticos ni scriptlets.</small
          ><button
            disabled={!status ||
              blocked ||
              saving ||
              rules === status.custom_rules}
            onclick={() => void change("protection_rules", { rules })}
            >Guardar filtros</button
          >
        </details>
        <details use:plegable class="activity">
          <summary>Actividad por dominio</summary>{#if status?.hosts.length}<ul>
              {#each status.hosts as entry}<li>
                  <code>{entry.host}</code><small
                    >{entry.reason === "adblock"
                      ? "Filtro"
                      : "Política local"}</small
                  ><b>{entry.count}</b>
                </li>{/each}
            </ul>{:else}<p>
              Todavía no hay solicitudes bloqueadas registradas.
            </p>{/if}
        </details>
        {#if error || loadError}<p role="alert" class="failure">
            {error || loadError}
          </p>{/if}{#if message}<p role="status">{message}</p>{/if}
        <footer>
          <small
            >Brave adblock-rust · Red HTTP(S)<br />Lista local de Steven Black y
            tus filtros</small
          ><button
            disabled={!status || saving || blocked}
            onclick={() => void change("protection_reset")}
            >Reiniciar contadores</button
          >
        </footer>
      </section>
    </details>
  </div>
  <div class="canvas">
    {#if !hasPage && sinPagina}{@render sinPagina()}
    {:else if home || !hasPage}<BrowserStart
        {status}
        {ready}
        {blocked}
        {address}
        {name}
        {history}
        {hasPage}
        onopen={(url) => void onopen(url)}
        onresume={() => (home = false)}
      />{:else}{@render children()}{/if}
  </div>
</div>

<style>
  .browser-hub {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    color: var(--txt);
  }
  .privacy-bar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 10px;
    border-bottom: 1px solid var(--marco-linea);
    background: var(--panel);
  }
  .privacy-bar button {
    padding: 5px 8px;
    font-size: 0.6875rem;
  }
  .home {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .context {
    font-size: 0.6875rem;
    color: var(--txt3);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    flex: 1;
  }
  .shields {
    position: relative;
  }
  .shields > summary {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: default;
    list-style: none;
    font-size: 0.6875rem;
    color: var(--txt2);
    padding: 5px 7px;
    border-radius: 8px;
  }
  .shields > summary::-webkit-details-marker {
    display: none;
  }
  .shields > summary :global(.ic) {
    color: var(--pri-t);
    width: 16px;
    height: 16px;
  }
  .shields > summary b {
    min-width: 18px;
    background: var(--sel);
    color: var(--pri-t);
    text-align: center;
    padding: 1px 4px;
    border-radius: 5px;
    font-size: 0.625rem;
  }
  .shields[open] > summary {
    background: var(--hover);
  }
  .canvas {
    min-width: 0;
    flex: 1;
    min-height: 0;
    overflow: auto;
  }
  .shield-panel {
    position: absolute;
    right: 0;
    top: calc(100% + 9px);
    width: 340px;
    max-width: calc(100vw - 90px);
    box-sizing: border-box;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: 14px;
    box-shadow: var(--sombra-menu);
    padding: 18px;
    z-index: 40;
    max-height: min(70vh, 650px);
    overflow: auto;
    text-align: left;
  }
  .shield-panel header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .shield-panel header small {
    font-size: 0.5625rem;
    letter-spacing: 0.1em;
    color: var(--txt3);
  }
  .shield-panel header :global(.ic) {
    width: 30px;
    height: 30px;
    color: var(--pri-t);
  }
  .shield-panel h2 {
    font-size: 1.3125rem;
    margin: 6px 0;
    font-weight: 600;
    letter-spacing: -0.03em;
  }
  .shield-panel p {
    font-size: 0.6875rem;
    line-height: 1.6;
    color: var(--txt2);
    margin: 10px 0;
  }
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 0;
    border-block: 1px solid var(--linea);
    margin-top: 16px;
  }
  .toggle-row strong {
    display: block;
    font-size: 0.75rem;
  }
  .toggle-row small {
    display: block;
    color: var(--txt3);
    font-size: 0.625rem;
    margin-top: 4px;
  }
  .toggle-row [role="switch"] {
    width: 36px;
    height: 22px;
    border-radius: 20px;
    padding: 3px;
    border: 1px solid var(--linea2);
    background: var(--campo);
  }
  [role="switch"] > span {
    display: block;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--txt3);
  }
  [role="switch"][aria-checked="true"] {
    background: var(--pri);
  }
  [role="switch"][aria-checked="true"] > span {
    background: var(--sobre-pri);
    transform: translateX(13px);
  }
  .shield-panel dl {
    display: grid;
    grid-template-columns: 1fr;
    gap: 10px;
    margin: 16px 0;
  }
  .shield-panel dl > div {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 0.6875rem;
  }
  .shield-panel dd {
    margin: 0;
    color: var(--pri-t);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .shield-panel .boundary {
    display: flex;
    gap: 7px;
    font-size: 0.625rem;
    color: var(--txt3);
  }
  .boundary :global(.ic) {
    width: 13px;
    min-width: 13px;
  }
  .advanced,
  .activity {
    border-top: 1px solid var(--linea);
    margin-top: 14px;
    padding-top: 12px;
  }
  .shield-panel details > summary {
    cursor: default;
    font-size: 0.6875rem;
    color: var(--txt2);
  }
  .shield-panel label {
    display: block;
    font-size: 0.625rem;
    color: var(--txt3);
    margin-top: 12px;
  }
  .shield-panel textarea {
    width: 100%;
    box-sizing: border-box;
    margin-top: 6px;
    background: var(--campo);
    font: 0.6875rem/1.6 var(--mono);
  }
  .shield-panel small {
    font-size: 0.5625rem;
    line-height: 1.6;
    color: var(--txt3);
  }
  .advanced > button {
    margin-top: 10px;
  }
  .activity ul {
    list-style: none;
    padding: 0;
  }
  .activity li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    font-size: 0.625rem;
  }
  .activity code {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.625rem;
  }
  .activity b {
    color: var(--txt2);
  }
  .shield-panel footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--linea);
  }
  .shield-panel footer button {
    font-size: 0.625rem;
  }
  .shield-panel .failure {
    color: var(--rojo);
  }
  @media (max-width: 600px) {
    .privacy-bar {
      gap: 6px;
    }
    .home span,
    .context {
      display: none;
    }
    .shields {
      margin-left: auto;
    }
    .shield-panel {
      width: 300px;
      padding: 14px;
    }
    .privacy-bar {
      padding-inline: 6px;
    }
  }
</style>
