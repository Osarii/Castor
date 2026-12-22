<script lang="ts">
  import type { Snippet } from 'svelte';
  import BarraPestanas from './BarraPestanas.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { sentidoPestana } from './movimiento/movimientoModelo';
  import { usarCambioVista } from './movimiento/vista.svelte';

  let { etiqueta, secciones, activa, seleccionar, children }: {
    etiqueta: string; secciones: readonly { titulo?: string; filas: readonly { id: string; titulo: string; icono?: NombreIcono; cantidad?: number; ayuda?: string }[] }[];
    activa: string; seleccionar: (id: string, evento: MouseEvent) => void; children: Snippet;
  } = $props();
  const panel = $props.id();
  let contenido = $state<HTMLElement>();
  const filas = $derived(secciones.flatMap(seccion => seccion.filas));
  const ids = $derived(filas.map(fila => fila.id));
  usarCambioVista(() => contenido, () => activa, 'Pestañas internas', {
    direccion: (ant, sig) => sentidoPestana(ids, ant as string, sig as string),
  });
</script>

<BarraPestanas {etiqueta} {filas} {activa} {seleccionar} {panel} />
<div class="contenido-seccion" bind:this={contenido} id={panel} role="tabpanel" aria-labelledby={`${panel}-${activa}`}>{@render children()}</div>

<style>
  .contenido-seccion { display:flex; flex:1; flex-direction:column; min-height:0; min-width:0; overflow:hidden; }
</style>
