<script lang="ts">
  import { getContext } from 'svelte';
  import { REINTENTAR_VISTA } from './cargaVistaModelo';
  import { plegable } from '$lib/ui/transicion';
  const reintentarVista = getContext<() => void>(REINTENTAR_VISTA);
  let { mensaje, error, reintentar = reintentarVista }: { mensaje: string; error: unknown; reintentar?: () => void } = $props();
</script>

<div class="fallo vista-escritorio" role="alert">
  <p>{mensaje}</p>
  <details use:plegable>
    <summary>Ver detalle técnico</summary>
    <pre class="seleccionable">{error instanceof Error ? error.stack ?? error.message : String(error)}</pre>
  </details>
  <button class="control-vista" onclick={reintentar}>Reintentar</button>
</div>

<style>
  .fallo { padding:12px; }
  p { margin:0; }
  details { margin-block:8px; }
  pre { max-height:40vh; overflow:auto; white-space:pre-wrap; overflow-wrap:anywhere; }
</style>
