<script lang="ts">
  let { cantidad, activo, alCambiar }: {
    cantidad: number;
    activo: boolean;
    alCambiar: (activo: boolean) => void;
  } = $props();
</script>

{#if cantidad || activo}
  <label class="mostrar-bloqueadas">
    <input type="checkbox" role="switch" checked={activo}
      onchange={e => alCambiar(e.currentTarget.checked)} />
    <span>Mostrar bloqueadas ({cantidad.toLocaleString('es-CR')})</span>
  </label>
{/if}

<style>
  .mostrar-bloqueadas { display: inline-flex; align-items: center; gap: 8px; min-height: 32px; font-size: 13px; color: var(--txt2); white-space: nowrap; }
  .mostrar-bloqueadas input:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
</style>
