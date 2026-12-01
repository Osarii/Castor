<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { untrack, type Component } from 'svelte';
  import { conPlazo } from '$lib/util/conPlazo';
  let { cargar, mensajes, visible, id }: {
    cargar: () => Promise<{ default: Component<{ visible?: boolean; id?: string }> }>;
    mensajes: readonly [string, string];
    visible: boolean;
    id?: string;
  } = $props();
  const iniciar = () => conPlazo(cargar(), 'La vista tardó demasiado en abrirse.');
  let carga = $state(untrack(iniciar));
  const detalle = (error: unknown) => error instanceof Error ? error.message : String(error);
</script>

<svelte:boundary>
  {#await carga}
    <p role="status">{mensajes[0]}</p>
  {:then modulo}
    <modulo.default {visible} {id} />
  {:catch error}
    <p transition:suave|global role="alert">{mensajes[1]} {detalle(error)}</p>
    <button class="b" onclick={() => carga = iniciar()}>Reintentar</button>
  {/await}
  {#snippet failed(error, reset)}
    <p role="alert">{mensajes[1]} {detalle(error)}</p>
    <button class="b" onclick={reset}>Reintentar</button>
  {/snippet}
</svelte:boundary>
