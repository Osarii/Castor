<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav } = usarNavegacion();

  import { tareasVisibles } from '$lib/estado';
  import CabeceraPanel from '$lib/ui/CabeceraPanel.svelte';
  import FasesResumen from '$lib/modulos/persistente/FasesResumen.svelte';
  const tarea = $derived(tareasVisibles().find((t) => t.id === nav.tarea));
</script>
<aside class="panel" aria-label="Fases de la tarea">
  {#if tarea}
    <CabeceraPanel titulo="Fases de la tarea" detalle={tarea.titulo} icono="nodo" />
    <div class="contenido"><FasesResumen objetivo={tarea.objetivo} seguirNavegacion /></div>
  {/if}
</aside>
<style>
  .panel { height:100%; overflow:auto; padding:0; min-width:0; }
  .contenido { padding:14px 12px; }
  .panel :global(.fases) { margin:0; padding:0; border:0; background:transparent; }
</style>
