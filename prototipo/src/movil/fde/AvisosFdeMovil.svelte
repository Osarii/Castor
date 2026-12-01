<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import { bandejaMovil } from '../estado/resumen';
  import { fde, resolverAvisoFde } from '../estado/fde.svelte';

  let { onabrirTrabajo }: { onabrirTrabajo: (id: string) => void } = $props();

  const bandeja = $derived(bandejaMovil(fde.avisos));
  const pendientes = $derived(bandeja.pendientes);
  const resueltos = $derived(bandeja.resueltos);
  const enLinea = $derived(estaEnLinea());
  let procesandoId = $state<string | null>(null);

  async function resolver(id: string) {
    if (!enLinea || procesandoId) return;
    procesandoId = id;
    await resolverAvisoFde(id);
    procesandoId = null;
  }
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="bandeja">
  <section class="movil-card bandeja-card">
    <div class="cab">
      <div>
        <span class="mono">Bandeja · Quimera</span>
        <h1 class="movil-h1">Pendientes</h1>
      </div>
      <span class="badge mono">{pendientes.length} pendientes</span>
    </div>

    {#if !enLinea}
      <p class="off-nota">Sin conexión. Los avisos cargados siguen visibles; reconecta para resolverlos.</p>
    {/if}

    {#if fde.cargando}
      <p class="movil-sub">Cargando avisos…</p>
    {:else if fde.error && fde.avisos.length === 0}
      <p class="movil-sub">No se pudieron cargar los avisos.</p>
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
            {#if av.trabajo_id && fde.trabajos.some((t) => t.id === av.trabajo_id)}
              <button type="button" class="enlace-trabajo" onclick={() => onabrirTrabajo(av.trabajo_id!)}>Ver trabajo relacionado</button>
            {/if}
            <button
              type="button"
              class="movil-cta"
              disabled={!enLinea || procesandoId !== null}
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
  .bandeja-card { border-top: 3px solid var(--pri); }
  .cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; margin-bottom: 12px; }
  .badge { padding: 4px 10px; border-radius: 99px; background: var(--atnf); color: var(--atn); font-weight: 600; }
  .off-nota { margin: 0 0 10px; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem; }
  .vacio {
    padding: 20px 12px; border-radius: 14px; background: var(--panel-2);
    text-align: center; color: var(--txt2); display: grid; justify-items: center; gap: 8px;
  }
  .vacio :global(.ic) { width: 28px; height: 28px; color: var(--pri-t); }
  .vacio p { margin: 0; font-size: 0.84375rem; }
  .lista { display: grid; gap: 10px; }
  .card {
    padding: 14px; border-radius: 15px; background: var(--panel-2);
    border: 1px solid var(--linea); display: grid; gap: 8px;
  }
  .meta { display: flex; justify-content: space-between; color: var(--txt3); }
  .card h2 { margin: 0; font-size: 0.96875rem; }
  .card p { margin: 0; font-size: 0.84375rem; color: var(--txt2); }
  .enlace-trabajo { min-height: 44px; justify-self: start; color: var(--pri-t); text-decoration: underline; text-underline-offset: 3px; font-weight: 600; }
  .resueltos { list-style: none; padding: 0; margin: 8px 0 0; display: grid; gap: 6px; }
  .resueltos li { padding: 10px 12px; border-radius: 11px; background: var(--panel-2); display: grid; gap: 2px; font-size: 0.8125rem; }
  .resueltos small { color: var(--txt3); }
</style>
