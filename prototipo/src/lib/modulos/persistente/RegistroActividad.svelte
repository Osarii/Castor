<script lang="ts">
  import type { RegistroActividad } from './actividadVisibleModelo';
  let { modelo, revision }: { modelo: RegistroActividad; revision: number } = $props();
  const resumen = $derived.by(() => { void revision; return modelo.resumen(); });
</script>

<section aria-label="Resumen de actividad">
  {#if resumen.hechos.length}
    <ul>{#each resumen.hechos as hecho (hecho)}<li class="seleccionable">{hecho}</li>{/each}</ul>
    {#if resumen.restantes}<p>Y {resumen.restantes} hechos más sobre los archivos y las comprobaciones.</p>{/if}
  {:else}<p>Todavía no hay resultados para resumir.</p>{/if}
</section>

<style>
  ul { list-style:none; margin:12px 0 0; padding:0; contain:layout style; }
  li { padding-block:4px; overflow-wrap:anywhere; color:var(--txt2); font-size:14px; content-visibility:auto; contain-intrinsic-size:auto 30px; }
  p { color:var(--txt2); font-size:14px; }
</style>
