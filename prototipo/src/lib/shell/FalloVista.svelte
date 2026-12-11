<script lang="ts">
  import { getContext } from 'svelte';
  import { REINTENTAR_VISTA } from './cargaVistaModelo';
  import { falloTrazaLegible } from '$lib/modulos/persistente/textoHumanoModelo';
  const reintentarVista = getContext<() => void>(REINTENTAR_VISTA);
  let { mensaje, error, reintentar = reintentarVista }: { mensaje: string; error: unknown; reintentar?: () => void } = $props();
</script>

<div class="fallo vista-escritorio" role="alert">
  <p>{mensaje}</p>
  <p>{falloTrazaLegible(error instanceof Error ? error.message : String(error))}</p>
  <button class="control-vista" onclick={reintentar}>Reintentar</button>
</div>

<style>
  .fallo { padding:12px; }
  p { margin:0; }
</style>
