<script lang="ts">
  import { abrirTrabajo, avisos, cerrarBannerAviso, dispositivos, irVistaTrabajos, resolverAvisoActual } from '$lib/estado';

  const banner = $derived(avisos.bannerActivo);
  let procesando = $state(false);

  async function elegir(accionId: string) {
    if (!banner || procesando || !dispositivos.escritorioConectado) return;
    procesando = true;
    const res = await resolverAvisoActual(banner.id, accionId);
    procesando = false;
    if (res && accionId === 'ver') abrirTrabajo(res.trabajoId);
  }
</script>

{#if banner}
  <aside role="alert">
    <div><strong>{banner.titulo}</strong><p>{banner.cliente} · {banner.cuando}</p></div>
    <div class="acciones">
      {#each banner.acciones.slice(0, 2) as ac (ac.id)}<button type="button" class="aj-b" class:lleno={ac.primaria} disabled={procesando || !dispositivos.escritorioConectado} onclick={() => elegir(ac.id)}>{ac.etiqueta}</button>{/each}
      <button type="button" class="aj-b suelto" onclick={() => { cerrarBannerAviso(); irVistaTrabajos('avisos'); }}>Ver avisos</button>
      <button type="button" class="aj-b suelto" onclick={cerrarBannerAviso}>Cerrar</button>
    </div>
  </aside>
{/if}

<style>
  aside { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:10px 24px; margin-bottom:22px; padding:12px 16px 12px 18px; border-inline-start:4px solid var(--figura-atencion); background:var(--aj-card); }
  div { min-width:0; } strong { font-size:16px; font-weight:600; overflow-wrap:anywhere; } p { margin:0; font-size:14px; color:var(--txt2); }
  .acciones { display:flex; flex-wrap:wrap; gap:8px; }
</style>
