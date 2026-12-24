<script lang="ts">
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';

  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  let { estado, clase = '' }: { estado: EstadoTarjeta; clase?: string } = $props();
  const nombre = $derived(estado === 'necesita' ? 'alerta' : estado === 'trabajando' ? 'girando' : estado === 'hecha' ? 'hecho' : estado === 'error' ? 'fallo' : 'espera');
</script>
{#if estado === 'trabajando'}<PuntoAgente estado="Trabajando" />{/if}
<Icono {nombre} clase="estado {estado} {clase}" color={colorEstado(estado)} tamano={16} />
<style>:global(svg.estado){flex:none}:global(svg.estado.necesita){color:var(--atn)}:global(svg.estado.trabajando){animation:gira 1.1s linear infinite}:global(svg.estado.hecha){color:var(--ok)}:global(svg.estado.error){color:var(--rojo)}:global(svg.estado.dormida){color:var(--txt3)}@media(prefers-reduced-motion:reduce){:global(svg.estado.trabajando){animation:none}}</style>
