<script lang="ts">
  import { tick } from 'svelte';

  let { mensaje, error }: { mensaje: string; error: string } = $props();
  let aviso = $state<HTMLElement>();

  $effect(() => {
    if (mensaje) void tick().then(() => {
      if (document.activeElement === document.body) aviso?.focus();
    });
  });
</script>

{#if mensaje || error}
  <p class="estado-papelera" class:error tabindex="-1" bind:this={aviso} role={error ? 'alert' : 'status'}>
    {error || mensaje}
  </p>
{/if}

<style>
  .estado-papelera { margin: 0; padding: 10px 14px; border-radius: 12px; background: var(--hoy-fila); color: var(--txt); font-size: 14px; overflow-wrap: anywhere; }
  .estado-papelera.error { color: var(--hoy-rojo-texto); }
  .estado-papelera:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
</style>
