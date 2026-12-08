<script lang="ts">
  import { setContext, type Snippet } from 'svelte';
  import { REINTENTAR_VISTA } from './cargaVistaModelo';
  import FalloVista from './FalloVista.svelte';
  let { mensaje, children }: { mensaje: string; children: Snippet } = $props();
  let intento = $state(0);
  setContext(REINTENTAR_VISTA, () => { intento += 1; });
</script>

<svelte:boundary>
  {#key intento}{@render children()}{/key}
  {#snippet failed(error, reset)}
    <FalloVista {mensaje} {error} reintentar={reset} />
  {/snippet}
</svelte:boundary>
