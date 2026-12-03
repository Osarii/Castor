<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav } = usarNavegacion();

  import { tareasVisibles } from '$lib/estado';
  import FasesResumen from '$lib/modulos/persistente/FasesResumen.svelte';
  import PermisosTarea from '$lib/modulos/permisos/PermisosTarea.svelte';
  const tarea = $derived(tareasVisibles().find((t) => t.id === nav.tarea));
</script>
<aside class="panel" aria-label="Fases de la tarea">
  {#if tarea}
    <div class="contenido">
      <PermisosTarea objetivo={tarea.objetivo} ocupado={false} ejecutarAccion={(fn) => void fn()} />
      {#key tarea.id}<FasesResumen objetivo={tarea.objetivo} />{/key}
    </div>
  {/if}
</aside>
<style>
  .panel { height:100%; overflow:auto; padding:0; min-width:0; }
  .contenido { display:grid; gap:12px; padding:14px 12px; }
  .panel :global(.fases) { margin:0; padding:0; border:0; background:transparent; }
</style>
