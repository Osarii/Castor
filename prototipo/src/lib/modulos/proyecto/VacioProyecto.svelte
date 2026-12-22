<script lang="ts">
  import type { Snippet } from 'svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ladosTarea } from '$lib/modulos/tablero/fasesModelo';

  /** Lo que se ve en una pestaña que todavía no tiene nada. */
  let { titulo, detalle, children }: { titulo: string; detalle: string; children?: Snippet } = $props();
</script>

<section class="vacio-proyecto">
  <FiguraProyecto lados={ladosTarea([])} tamano={200} />
  <h2>{titulo}</h2>
  <p>{detalle}</p>
  {#if children}<div>{@render children()}</div>{/if}
</section>

<style>
  .vacio-proyecto { display:grid; justify-items:center; align-content:center; min-block-size:clamp(320px, 60vh, 560px); padding:24px; text-align:center; }
  h2 { margin:22px 0 0; color:var(--hoy-titulo); font-size:clamp(34px, 5vw, 56px); font-weight:700; line-height:1.04; text-wrap:balance; }
  p { max-width:34em; margin:10px 0 0; color:var(--txt2); font-size:17px; }
  div { display:flex; flex-wrap:wrap; justify-content:center; gap:10px; margin-top:22px; }
</style>
