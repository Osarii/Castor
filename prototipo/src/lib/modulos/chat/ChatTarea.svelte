<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { cargarVistaChat } from './cargaVista';
  let carga = $state(cargarVistaChat());
  const detalle = (error: unknown) => error instanceof Error ? error.message : String(error);
</script>

<svelte:boundary>
  {#await carga}
    <div role="status">
      <span>Abriendo chat…</span>
      <div class="esqueleto" aria-hidden="true"><i></i><i></i><i></i></div>
    </div>
  {:then modulo}
    <modulo.default />
  {:catch error}
    <div class="banda" transition:suave|global>
      <div class="tx" role="alert">No se pudo abrir el chat: {detalle(error)}</div>
      <button class="b" onclick={() => carga = cargarVistaChat()}>Reintentar</button>
    </div>
  {/await}
  {#snippet failed(error, reset)}
    <div class="banda">
      <div class="tx" role="alert">No se pudo mostrar el chat: {detalle(error)}</div>
      <button class="b" onclick={reset}>Reintentar</button>
    </div>
  {/snippet}
</svelte:boundary>

<style>
  .esqueleto { margin-top: 8px; }
  .banda { flex-wrap: wrap; }
  .banda .tx { flex-basis: 14rem; overflow-wrap: anywhere; }
</style>
