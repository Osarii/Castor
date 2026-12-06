<script lang="ts">
  let { cantidad, activo, alCambiar }: {
    cantidad: number;
    activo: boolean;
    alCambiar: (activo: boolean) => void;
  } = $props();
</script>

{#if cantidad || activo}
  <label>
    <input type="checkbox" role="switch" checked={activo}
      onchange={e => alCambiar(e.currentTarget.checked)} />
    Mostrar bloqueadas ({cantidad.toLocaleString('es-CR')})
  </label>
{/if}

<style>
  label { display: inline-flex; align-items: center; gap: .4rem; min-height: 28px; font-size: var(--f-sec); }
</style>
