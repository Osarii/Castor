<script lang="ts">
  import { onMount, type Snippet } from "svelte";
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
  onMount(() => {
    const timer = setInterval(() => {
      if (ready && !blocked && !saving) void load(project, generation);
    }, 2000);
    return () => {
      generation++;
      clearInterval(timer);
    };
  });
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
  <aside class="browser-rail" aria-label="Espacio del navegador">
    <div class="rail-brand"><span>C</span><strong>Castor</strong><small>EXPLORAR</small></div>
    <div class="rail-project"><Icono nombre="maletin" /><span>{name || "Tu proyecto"}<small>{ready ? "Conectado" : "Por conectar"}</small></span></div>
    <nav aria-label="Navegación del espacio">
      <button class:current={home || !hasPage} aria-pressed={home || !hasPage} onclick={() => (home = true)}><Icono nombre="panel" />Inicio</button>
      <button class:current={!home && hasPage} disabled={!hasPage} aria-pressed={!home && hasPage} onclick={() => (home = false)}><Icono nombre="portatil" />Página abierta</button>
    </nav>
    <div class="rail-recent"><small>RECIENTES · ESTA SESIÓN</small>
      {#each [...new Set(history)].slice(-6).reverse() as target}
        <button disabled={!ready || blocked} title={target} onclick={() => void onopen(target)}><Icono nombre="reloj" /><span>{target.replace(/^https?:\/\//, "")}</span></button>
      {:else}<p>Las páginas que abras aparecerán aquí.</p>{/each}
    </div>
    <div class="rail-foot"><Icono nombre="candado" /><span>Espacio del proyecto<small>Servidores locales</small></span></div>
  </aside>
  <div class="privacy-bar">
    <button
      class="home"
      aria-label="Inicio del navegador"
      aria-pressed={home || !hasPage}
      onclick={() => (home = true)}
      ><Icono nombre="panel" /><span>Inicio</span></button
    >
    <span class="context">{name || "Navegador de proyecto"}</span>
    <details class="shields" bind:this={panel}>
      <summary aria-label="Protecciones del navegador"
        ><Icono nombre="escudo" /><span>Protecciones</span>{#if status}<b
            >{status.adblock_blocked + status.policy_blocked}</b
          >{/if}</summary
      >
      <section class="shield-panel" aria-label="Panel de protecciones">
        <header>
          <div>
            <small>NAVEGADOR DE CASTOR</small>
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
        <details class="advanced">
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
        <details class="activity">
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
    {#if home || !hasPage}<BrowserStart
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
    display: grid;
    grid-template-columns: 184px minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    background: var(--bg);
    color: var(--txt);
  }
  .browser-rail { grid-row: 1 / 3; display: flex; flex-direction: column; min-height: 0; padding: 20px 12px 14px; border-right: 1px solid var(--linea); background: var(--panel); gap: 22px; }
  .rail-brand { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; padding-inline: 6px; }
  .rail-brand > span { display: grid; place-items: center; width: 25px; height: 25px; border: 1px solid var(--linea2); border-radius: 8px; font: italic 20px Georgia, serif; }
  .rail-brand strong { font-size: 17px; font-weight: 500; letter-spacing: -.04em; }
  .rail-brand > small { width: 100%; padding-top: 4px; font-size: 8px; letter-spacing: .2em; color: var(--txt3); }
  .rail-project, .rail-foot { display: flex; align-items: center; gap: 8px; padding-inline: 6px; font-size: 11px; }
  .rail-project > span { overflow-wrap: anywhere; }
  .rail-project small, .rail-foot small { display: block; font-size: 9px; color: var(--txt3); margin-top: 3px; }
  .browser-rail nav { display: flex; flex-direction: column; gap: 4px; }
  .browser-rail button { display: flex; align-items: center; gap: 8px; text-align: left; background: transparent; border: 0; font-size: 11px; padding: 10px; border-radius: 10px; }
  .browser-rail button.current { background: var(--sel); color: var(--pri-t); }
  .browser-rail button:hover:not(:disabled) { background: var(--hover); }
  .browser-rail button:focus-visible { outline: 2px solid var(--pri-t); outline-offset: 2px; }
  .browser-rail :global(.ic) { width: 15px; height: 15px; flex-shrink: 0; }
  .rail-recent { overflow: auto; flex: 1; min-height: 40px; }
  .rail-recent > small { display: block; font-size: 8px; color: var(--txt3); letter-spacing: .08em; padding: 0 6px 10px; }
  .rail-recent button { width: 100%; }
  .rail-recent button span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .rail-recent p { font-size: 10px; color: var(--txt3); padding: 0 6px; line-height: 1.6; }
  .rail-foot { padding-top: 14px; border-top: 1px solid var(--linea); color: var(--txt2); font-size: 10px; }
  .privacy-bar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 10px;
    border-bottom: 1px solid var(--linea);
    background: var(--panel);
  }
  .privacy-bar button {
    padding: 5px 8px;
    font-size: 11px;
  }
  .home {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .context {
    font-size: 11px;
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
    cursor: pointer;
    list-style: none;
    font-size: 11px;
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
    font-size: 10px;
  }
  .shields[open] > summary {
    background: var(--hover);
  }
  .canvas {
    grid-column: 2;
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
    font-size: 9px;
    letter-spacing: 0.1em;
    color: var(--txt3);
  }
  .shield-panel header :global(.ic) {
    width: 30px;
    height: 30px;
    color: var(--pri-t);
  }
  .shield-panel h2 {
    font-size: 21px;
    margin: 6px 0;
    font-weight: 600;
    letter-spacing: -0.03em;
  }
  .shield-panel p {
    font-size: 11px;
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
    font-size: 12px;
  }
  .toggle-row small {
    display: block;
    color: var(--txt3);
    font-size: 10px;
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
    transition: transform 0.15s;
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
    font-size: 11px;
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
    font-size: 10px;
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
    cursor: pointer;
    font-size: 11px;
    color: var(--txt2);
  }
  .shield-panel label {
    display: block;
    font-size: 10px;
    color: var(--txt3);
    margin-top: 12px;
  }
  .shield-panel textarea {
    width: 100%;
    box-sizing: border-box;
    margin-top: 6px;
    background: var(--campo);
    font: 11px/1.6 var(--mono);
  }
  .shield-panel small {
    font-size: 9px;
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
    font-size: 10px;
  }
  .activity code {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10px;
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
    font-size: 10px;
  }
  .shield-panel .failure {
    color: var(--rojo);
  }
  @media (max-width: 850px) {
    .browser-hub { grid-template-columns: minmax(0, 1fr); }
    .browser-rail { display: none; }
    .canvas { grid-column: 1; }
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
