<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { copiar } from '$lib/shell/menuEntidad';
  let { texto, etiqueta = 'Ver detalle técnico', abierto = false }: { texto: string; etiqueta?: string; abierto?: boolean } = $props();
</script>

<details open={abierto} use:plegable class="tecnico">
  <summary>{etiqueta}</summary>
  <pre class="seleccionable">{texto}</pre>
  <button class="control-vista" onclick={e => void copiar(texto, e.currentTarget)}>Copiar detalle</button>
</details>

<style>
  .tecnico { margin-block:6px; font-size:12px; color:var(--txt2); }
  pre { max-height:16rem; overflow:auto; white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; }
</style>
