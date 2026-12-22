<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy, type Snippet } from "svelte";
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import BrowserStart from "./BrowserStart.svelte";
  import { command } from "./service";
  import { protectionStatus, type ProtectionStatus } from "./browserPrivacy";
  let {
    project,
    ready,
    blocked,
    protege = true,
    home = $bindable(true),
    protecciones = $bindable(false),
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
    /** El navegador propio no filtra anuncios: ahí este panel no aplica. */
    protege?: boolean;
    home?: boolean;
    protecciones?: boolean;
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
  let panel = $state<HTMLElement>();
  let generation = 0,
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
      available = ready && protege,
      ticket = ++generation;
    status = null;
    rules = "";
    error = "";
    loadError = "";
    message = "";
    if (available) void load(id, ticket);
  });
  sondearVisible(async () => {
    if (ready && protege && !blocked && !saving) await load(project, generation);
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
    if (protecciones && event.target instanceof Node && !panel?.contains(event.target)) protecciones = false;
  }}
  onkeydown={(event) => {
    if (event.key === "Escape" && protecciones) {
      protecciones = false;
      document.querySelector<HTMLElement>('#seccion-activa [data-mas-diseno]')?.focus();
    }
  }}
/>
<div class="browser-hub">
  {#if protecciones && ready}
      <section class="shield-panel" aria-label="Panel de protecciones" bind:this={panel}>
        <h2 tabindex="-1" {@attach (nodo: HTMLElement) => nodo.focus({ preventScroll: true })}>Protecciones</h2>
        <p>
          Bloquea anuncios y rastreadores en la página de este proyecto, durante esta sesión.
        </p>
        <div class="toggle-row">
          <div>
            <strong>Anuncios y rastreadores</strong><small
              >{status
                ? status.enabled
                  ? "Bloqueo activo"
                  : "Bloqueo pausado"
                : "Abrí el proyecto para consultar el motor"}</small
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
          El acceso sigue limitado a servidores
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
  {/if}
  <div class="canvas">
    {#if !hasPage && sinPagina}{@render sinPagina()}
    {:else if home || !hasPage}<BrowserStart
        {status}
        {ready}
        {blocked}
        {address}
        {history}
        {hasPage}
        onopen={(url) => void onopen(url)}
        onresume={() => (home = false)}
      />{:else}{@render children()}{/if}
  </div>
</div>

<style>
  .browser-hub { position:relative; display:flex; flex-direction:column; height:100%; min-height:0; color:var(--txt); }
  .canvas { flex:1; min-width:0; min-height:0; overflow:auto; scrollbar-width:thin; }
  .shield-panel { position:absolute; inset:0 0 auto auto; z-index:4; inline-size:min(340px, 100%); max-block-size:100%; overflow:auto; padding:16px 18px; border-radius:14px; background:var(--hoy-suave); box-shadow:var(--sombra-flotante); font-size:14px; }
  h2 { margin:0; outline:none; }
  p { margin:8px 0; color:var(--txt2); line-height:1.45; }
  small { margin:0; color:var(--txt2); }
  .toggle-row { display:flex; align-items:center; justify-content:space-between; gap:12px; padding:8px 0; }
  .toggle-row strong { display:block; font-weight:600; }
  .toggle-row [role='switch'] { flex:none; inline-size:42px; block-size:26px; min-block-size:0; padding:3px; border-radius:13px; background:var(--hoy-suave-hover); }
  [role='switch'] > span { display:block; inline-size:20px; block-size:20px; border-radius:50%; background:var(--txt2); }
  [role='switch'][aria-checked='true'] { background:var(--hoy-lleno); }
  [role='switch'][aria-checked='true'] > span { background:var(--hoy-sobre-lleno); transform:translateX(16px); }
  dl { display:grid; gap:6px; margin:8px 0; }
  dl > div { display:flex; justify-content:space-between; gap:8px; }
  dt { color:var(--txt2); }
  dd { margin:0; font-weight:600; font-variant-numeric:tabular-nums; }
  details { margin-top:8px; }
  summary { color:var(--txt2); font-weight:600; cursor:default; }
  summary:hover { color:var(--hoy-titulo); }
  label { margin-top:8px; }
  textarea { font:13px/1.5 var(--mono); }
  .activity ul { margin:6px 0 0; padding:0; list-style:none; }
  .activity li { display:flex; align-items:baseline; gap:8px; padding:4px 0; }
  .activity code { flex:1; overflow-wrap:anywhere; }
  footer { display:flex; align-items:center; justify-content:space-between; gap:10px; margin-top:14px; }
  .failure { color:var(--hoy-rojo-texto); }
</style>
