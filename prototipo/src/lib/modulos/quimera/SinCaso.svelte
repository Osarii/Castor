<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';

  let { consulta }: { consulta: string } = $props();
</script>

<div class="vacio">
  <span class="circ"><Icono nombre="buscar" /></span>
  <h2>No encontramos un caso parecido</h2>
  <p>Ningún caso coincide lo suficiente con <q>{consulta}</q>. Los casos se guardan aquí al cerrar un trabajo con un cliente.</p>
</div>

<style>
  h2 { margin:0; color:var(--txt); font-size:var(--f-base); }
  p { overflow-wrap:anywhere; }
</style>
