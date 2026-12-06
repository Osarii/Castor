<script lang="ts">
  import { onMount, type Component } from 'svelte';
  import { conPlazo } from '$lib/util/conPlazo';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  let { cargar, mensajes, visible, id }: {
    cargar: () => Promise<{ default: Component<{ visible?: boolean; id?: string }> | Component }>;
    mensajes: readonly [string, string];
    visible: boolean;
    id?: string;
  } = $props();
  const iniciar = () => conPlazo(cargar(), 'La vista tardó demasiado en abrirse.');
  let carga = $state<ReturnType<typeof iniciar>>();
  onMount(() => despuesDePintar(() => { carga = iniciar(); }));
  const detalle = (error: unknown) => error instanceof Error ? error.message : String(error);
</script>

<svelte:boundary>
  {#if !carga}
    <p role="status">{mensajes[0]}</p>
  {:else}
  {#await carga}
    <p role="status">{mensajes[0]}</p>
  {:then modulo}
    <modulo.default {visible} {id} />
  {:catch error}
    <p role="alert">{mensajes[1]} {detalle(error)}</p>
    <button class="b" onclick={() => carga = iniciar()}>Reintentar</button>
  {/await}
  {/if}
  {#snippet failed(error, reset)}
    <p role="alert">{mensajes[1]} {detalle(error)}</p>
    <button class="b" onclick={reset}>Reintentar</button>
  {/snippet}
</svelte:boundary>
