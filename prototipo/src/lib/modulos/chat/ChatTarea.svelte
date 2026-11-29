<script lang="ts">
  import { cargarVistaChat } from './cargaVista';
  let carga = $state(cargarVistaChat());
  const detalle = (error: unknown) => error instanceof Error ? error.message : String(error);
</script>

<svelte:boundary>
  {#await carga}
    <p role="status">Abriendo chat…</p>
  {:then modulo}
    <modulo.default />
  {:catch error}
    <p role="alert">No se pudo abrir el chat: {detalle(error)}</p>
    <button class="b" onclick={() => carga = cargarVistaChat()}>Reintentar</button>
  {/await}
  {#snippet failed(error, reset)}
    <p role="alert">No se pudo mostrar el chat: {detalle(error)}</p>
    <button class="b" onclick={reset}>Reintentar</button>
  {/snippet}
</svelte:boundary>
