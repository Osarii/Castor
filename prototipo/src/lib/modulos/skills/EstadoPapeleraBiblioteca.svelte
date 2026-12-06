<script lang="ts">
  import { tick } from 'svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';

  let { mensaje, error }: { mensaje: string; error: string } = $props();
  let aviso = $state<HTMLElement>();

  $effect(() => {
    if (mensaje) void tick().then(() => {
      if (document.activeElement === document.body) aviso?.focus();
    });
  });
</script>

{#if mensaje || error}
  <Tarjeta>
    <p tabindex="-1" bind:this={aviso} role={error ? 'alert' : 'status'}>{error || mensaje}</p>
  </Tarjeta>
{/if}
