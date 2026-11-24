<script lang="ts">
  import { nav, tareasVisibles } from '$lib/estado';
  import FasesResumen from '$lib/modulos/persistente/FasesResumen.svelte';
  const tarea = $derived(tareasVisibles().find((t) => t.id === nav.tarea));
</script>
<aside class="panel" aria-label="Fases de la tarea">{#if tarea}<FasesResumen objetivo={tarea.objetivo} />{/if}</aside>
<style>.panel{height:100%;overflow:auto;padding:12px;min-width:0}.panel :global(.fases){margin:0;padding:0;border:0;background:transparent}</style>
