<script lang="ts">
  import NuevaTarea from './NuevaTarea.svelte';
  let { abierto = false, alCerrar = () => {}, origenMovimiento }: {
    abierto: boolean; alCerrar: () => void; origenMovimiento?: { x: number; y: number };
  } = $props();
</script>

{#if abierto}<NuevaTarea abierto nuevoProyecto {alCerrar} {origenMovimiento} />{/if}
