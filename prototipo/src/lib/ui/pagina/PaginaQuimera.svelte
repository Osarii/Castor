<script lang="ts">
  import type { Snippet } from 'svelte';
  let { foco, children, etiqueta }: { foco?: Snippet; children: Snippet; etiqueta?: string } = $props();
</script>
<main class="pagina-quimera" aria-label={etiqueta}>
  <div class="ancho">
    {#if foco}<div class="foco">{@render foco()}</div>{/if}
    <div class="contenido">{@render children()}</div>
  </div>
</main>
<style>
  .pagina-quimera { flex:1; min-width:0; min-height:0; overflow:auto; container-type:inline-size; background:var(--hoy-fondo); color:var(--txt); }
  .ancho { max-width:1240px; margin-inline:auto; }
  .foco { padding:20px clamp(24px,5cqi,64px) 20px clamp(20px,3cqi,40px); }
  .contenido { display:grid; gap:32px; padding:26px clamp(20px,5cqi,64px) 32px clamp(20px,3.6cqi,48px); }
</style>
