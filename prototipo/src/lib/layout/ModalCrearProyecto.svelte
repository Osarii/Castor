<script lang="ts">
  import NuevaTarea from './NuevaTarea.svelte';
  let { abierto = false, alCerrar = () => {} }: { abierto: boolean; alCerrar: () => void } = $props();
</script>

{#if abierto}<NuevaTarea abierto nuevoProyecto {alCerrar} />{/if}
