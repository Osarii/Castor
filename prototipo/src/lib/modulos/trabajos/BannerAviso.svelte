<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import {
    resolverAvisoActual,
    avisos,
    cerrarBannerAviso,
    dispositivos,
    abrirTrabajo,
    irVistaTrabajos,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const banner = $derived(avisos.bannerActivo);
  let procesando = $state(false);

  async function elegir(accionId: string) {
    if (!banner || procesando) return;
    if (!dispositivos.escritorioConectado) return;
    procesando = true;
    const res = await resolverAvisoActual(banner.id, accionId);
    procesando = false;
    if (res && accionId === 'ver') {
      abrirTrabajo(res.trabajoId);
    }
  }
</script>

{#if banner}
  <aside transition:suave|global class="banner" role="alert" aria-live="polite">
    <div class="banner-top">
      <span class="etq"><Icono nombre="campana" />Nuevo aviso</span>
      <button type="button" class="cerrar" aria-label="Cerrar aviso" onclick={cerrarBannerAviso}>
        <Icono nombre="cerrar" />
      </button>
    </div>
    <p class="titulo">{banner.titulo}</p>
    <p class="sub-b">{banner.cliente} · {banner.cuando}</p>
    <div class="acc">
      {#each banner.acciones.slice(0, 2) as ac (ac.id)}
        <button
          type="button"
          class={ac.primaria ? 'b-pri' : 'b-sec'}
          disabled={procesando || !dispositivos.escritorioConectado}
          onclick={() => elegir(ac.id)}
        >
          {ac.etiqueta}
        </button>
      {/each}
      <button type="button" class="b-ver" onclick={() => { cerrarBannerAviso(); irVistaTrabajos('avisos'); }}>
        Ver bandeja
      </button>
    </div>
  </aside>
{/if}

<style>
  .banner {
    padding: 14px 16px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
    display: grid;
    gap: 6px;
    animation:none;
  }
  .banner-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .etq {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 0.71875rem var(--mono);
    color: var(--pri-t);
  }
  .etq :global(.ic) { width: 14px; height: 14px; }
  .cerrar {
    width: 44px;
    height: 44px;
    margin: -10px -10px -10px 0;
    display: grid;
    place-items: center;
    border-radius: 10px;
    color: var(--txt2);
  }
  .cerrar:hover { background: var(--hover); color: var(--txt); }
  .titulo { margin: 0; font-weight: 700; font-size: 0.90625rem; line-height: 1.3; }
  .sub-b { margin: 0; font-size: 0.78125rem; color: var(--txt2); }
  .acc { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }
  .b-pri, .b-sec, .b-ver {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 10px;
    font-size: 0.8125rem;
    font-weight: 600;
  }
  .b-pri { background: var(--pri); color: var(--sobre-pri); box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent); }
  .b-sec { background: var(--campo); border: 1px solid var(--linea2); color: var(--txt); }
  .b-sec:hover { background: var(--hover); }
  .b-ver { color: var(--pri-t); text-decoration: underline; text-underline-offset: 3px; }
  .b-pri:disabled, .b-sec:disabled { opacity: 0.5; cursor: not-allowed; }
</style>
