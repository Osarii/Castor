<script lang="ts">
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';

  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import { CircleCheck, CircleDashed, CircleHelp, LoaderCircle, OctagonAlert } from 'lucide-svelte';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  let { estado, clase = '' }: { estado: EstadoTarjeta; clase?: string } = $props();
  const IconoEstadoIcon = $derived(estado === 'necesita' ? CircleHelp : estado === 'trabajando' ? LoaderCircle : estado === 'hecha' ? CircleCheck : estado === 'error' ? OctagonAlert : CircleDashed);
</script>
{#if estado === 'trabajando'}<PuntoAgente estado="Trabajando" />{/if}
<IconoEstadoIcon class="estado {estado} {clase}" style={`color: ${colorEstado(estado)}`} size={16} strokeWidth={1.75} aria-hidden="true" />
<style>:global(svg.estado){flex:none}:global(svg.estado.necesita){color:var(--atn)}:global(svg.estado.trabajando){animation:gira 1.1s linear infinite}:global(svg.estado.hecha){color:var(--ok)}:global(svg.estado.error){color:var(--rojo)}:global(svg.estado.dormida){color:var(--txt3)}@media(prefers-reduced-motion:reduce){:global(svg.estado.trabajando){animation:none}}</style>
