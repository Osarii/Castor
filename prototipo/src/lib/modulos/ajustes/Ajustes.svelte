<script lang="ts">
  import CuentasCodex from '$lib/modulos/persistente/CuentasCodex.svelte';
</script>

<div class="ajustes">
  <header><h1>Ajustes</h1><p>Agentes</p></header>
  <CuentasCodex />
</div>

<style>
  .ajustes { display: grid; gap: 24px; }
  h1 { margin: 0 0 8px; font-size: 28px; }
  p { margin: 0; color: var(--txt2); font-size: 16px; }
</style>
