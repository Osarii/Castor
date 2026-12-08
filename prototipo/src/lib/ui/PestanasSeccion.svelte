<script lang="ts">
  import type { Snippet } from 'svelte';
  import BarraPestanas from './BarraPestanas.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { usarCambioVista } from './movimiento/vista.svelte';

  let { etiqueta, secciones, activa, seleccionar, children }: {
    etiqueta: string; secciones: readonly { titulo?: string; filas: readonly { id: string; titulo: string; icono?: NombreIcono; cantidad?: number }[] }[];
    activa: string; seleccionar: (id: string, evento: MouseEvent) => void; children: Snippet;
  } = $props();
  const panel = $props.id();
  let contenido = $state<HTMLElement>();
  usarCambioVista(() => contenido, () => activa, 'Pestañas internas');
</script>

<BarraPestanas {etiqueta} filas={secciones.flatMap(seccion => seccion.filas)} {activa} {seleccionar} {panel} />
<div class="contenido-seccion" bind:this={contenido} id={panel} role="tabpanel" aria-labelledby={`${panel}-${activa}`}>{@render children()}</div>

<style>
  .contenido-seccion { display:flex; flex:1; flex-direction:column; min-height:0; min-width:0; overflow:hidden; }
</style>
