<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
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
  <section class="movil-card">
    <div class="cab">
      <div>
        <span class="mono">Tiempo real · Supabase</span>
        <h1 class="movil-h1">Necesitan tu decisión</h1>
      </div>
      <span class="badge mono">{pendientes.length} pendientes</span>
    </div>

    {#if !fde.escritorioConectado}
      <p class="off-nota">Escritorio desconectado: reconecta para resolver avisos.</p>
    {/if}

    {#if fde.cargando}
      <p class="movil-sub">Cargando avisos…</p>
    {:else if pendientes.length === 0}
      <div class="vacio">
        <Icono nombre="hecho" />
        <p>No tienes avisos pendientes. Cuando llegue uno nuevo, aparecerá aquí al instante.</p>
      </div>
    {:else}
      <div class="lista">
        {#each pendientes as av (av.id)}
          <article class="card">
            <div class="meta">
              <span class="mono">{av.tipo}</span>
              <span class="mono">{new Date(av.creado).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' })}</span>
            </div>
            <h2>{av.titulo}</h2>
            {#if av.detalle}<p>{av.detalle}</p>{/if}
            <button
              type="button"
              class="movil-cta"
              disabled={!fde.escritorioConectado || procesandoId === av.id}
              onclick={() => void resolver(av.id)}
            >
              {procesandoId === av.id ? 'Guardando…' : 'Marcar como resuelto'}
            </button>
          </article>
        {/each}
      </div>
    {/if}
  </section>

  {#if resueltos.length > 0}
    <section class="movil-card">
      <span class="mono">Resueltos</span>
      <ul class="resueltos">
        {#each resueltos as r (r.id)}
          <li>
            <strong>{r.titulo}</strong>
            {#if r.detalle}<small>{r.detalle}</small>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</div>

<style>
  .bandeja { display: grid; gap: 12px; }
  .cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; margin-bottom: 12px; }
  .badge { padding: 4px 10px; border-radius: 99px; background: var(--atnf); color: var(--atn); font-weight: 600; }
  .off-nota { margin: 0 0 10px; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem; }
  .vacio {
    padding: 20px 12px; border-radius: 14px; background: var(--panel-2);
    text-align: center; color: var(--txt2); display: grid; justify-items: center; gap: 8px;
  }
  .vacio :global(.ic) { width: 28px; height: 28px; color: var(--pri); }
  .vacio p { margin: 0; font-size: 0.84375rem; }
  .lista { display: grid; gap: 10px; }
  .card {
    padding: 14px; border-radius: 15px; background: var(--panel-2);
    border: 1px solid var(--linea); display: grid; gap: 8px;
  }
  .meta { display: flex; justify-content: space-between; color: var(--txt3); }
  .card h2 { margin: 0; font-size: 0.96875rem; }
  .card p { margin: 0; font-size: 0.84375rem; color: var(--txt2); }
  .resueltos { list-style: none; padding: 0; margin: 8px 0 0; display: grid; gap: 6px; }
  .resueltos li { padding: 10px 12px; border-radius: 11px; background: var(--panel-2); display: grid; gap: 2px; font-size: 0.8125rem; }
  .resueltos small { color: var(--txt3); }
</style>
