<script lang="ts">
  import { fde, resolverAvisoFde } from '../estado/fde.svelte';

  const pendientes = $derived(fde.avisos.filter((a) => !a.resuelto));
  const resueltos = $derived(fde.avisos.filter((a) => a.resuelto));
  let procesandoId = $state<string | null>(null);

  async function resolver(id: string) {
    if (!fde.escritorioConectado || procesandoId) return;
    procesandoId = id;
    await resolverAvisoFde(id);
    procesandoId = null;
  }
</script>

<div class="bandeja">
  <header><h1 class="movil-h1">Bandeja</h1><p class="movil-sub">Lo que espera una decisión tuya.</p></header>
  {#if !fde.escritorioConectado}
    <p class="nota">Reconectá el escritorio para resolver avisos.</p>
  {/if}
  {#if fde.cargando}
    <p class="vacio">Cargando avisos…</p>
  {:else if pendientes.length === 0}
    <p class="vacio">No tenés avisos pendientes.</p>
  {:else}
    <div class="grupo">
      {#each pendientes as aviso (aviso.id)}
        <article class="aviso">
          <div class="meta"><span class="tipo">{aviso.tipo.replaceAll('_', ' ')}</span><time datetime={aviso.creado}>{new Date(aviso.creado).toLocaleString('es', { dateStyle: 'short', timeStyle: 'short' })}</time></div>
          <h2>{aviso.titulo}</h2>
          {#if aviso.detalle}<p>{aviso.detalle}</p>{/if}
          <button type="button" class="resolver" disabled={!fde.escritorioConectado || procesandoId === aviso.id} onclick={() => void resolver(aviso.id)}>{procesandoId === aviso.id ? 'Guardando…' : 'Marcar como resuelto'}</button>
        </article>
      {/each}
    </div>
  {/if}

  {#if resueltos.length > 0}
    <section><h2 class="seccion">Resueltos</h2><div class="grupo">
      {#each resueltos as aviso (aviso.id)}
        <article class="resuelto"><strong>{aviso.titulo}</strong>{#if aviso.detalle}<p>{aviso.detalle}</p>{/if}</article>
      {/each}
    </div></section>
  {/if}
</div>

<style>
  .bandeja { display: grid; gap: 16px; }
  .bandeja header p { margin-top: 3px; }
  .grupo { background: var(--m-caja); border-radius: 18px; overflow: hidden; }
  .aviso { padding: 16px; display: grid; gap: 12px; }
  .aviso + .aviso, .resuelto + .resuelto { border-top: 1px solid var(--m-linea); }
  .meta { display: flex; justify-content: space-between; gap: 8px; color: var(--m-suave); font-size: 0.75rem; }
  .tipo { color: var(--m-acento); text-transform: capitalize; }
  h2 { margin: 0; font-size: 0.9375rem; font-weight: 600; }
  p { margin: 0; color: var(--m-suave); font-size: 0.8125rem; line-height: 1.45; }
  .resolver { min-height: 46px; padding: 0 16px; border-radius: 999px; background: var(--pri); color: var(--sobre-pri); font-weight: 600; text-align: center; }
  .resolver:disabled { opacity: .5; }
  .seccion { margin: 0 0 10px 4px; font-size: 1.0625rem; }
  .resuelto { padding: 14px 16px; display: grid; gap: 4px; }
  .resuelto strong { font-size: 0.875rem; }
  .nota, .vacio { padding: 14px 16px; border-radius: 14px; background: var(--m-caja); }
</style>
