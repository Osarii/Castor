<script lang="ts">
  import type { NombreIcono } from '$lib/iconos';
  import { trazosIcono } from '$lib/iconosTrazos';

  let { nombre, clase = '', tamano = 18, trazo = 1.75, color }: { nombre: NombreIcono; clase?: string; tamano?: number; trazo?: number; color?: string } = $props();
  const [forma, detalle] = $derived(trazosIcono[nombre] ?? trazosIcono.alerta);
</script>

<svg class="ic {clase}" width={tamano} height={tamano} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={trazo} stroke-linejoin="miter" style:color={color} aria-hidden="true">
  {#if detalle}<path d={detalle} opacity=".6" />{/if}
  <path d={forma} />
</svg>
