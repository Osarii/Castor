<script lang="ts">
  import { CircleCheck, CircleDashed, CircleHelp, LoaderCircle, OctagonAlert } from 'lucide-svelte';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  let { estado, clase = '' }: { estado: EstadoTarjeta; clase?: string } = $props();
  const IconoEstadoIcon = $derived(estado === 'necesita' ? CircleHelp : estado === 'trabajando' ? LoaderCircle : estado === 'hecha' ? CircleCheck : estado === 'error' ? OctagonAlert : CircleDashed);
</script>
<IconoEstadoIcon class="estado {estado} {clase}" size={16} strokeWidth={1.75} aria-hidden="true" />
<style>:global(.estado){flex:none}:global(.necesita){color:var(--atn)}:global(.trabajando){color:var(--pri-t)}:global(.hecha){color:var(--ok)}:global(.error){color:var(--rojo)}:global(.dormida){color:var(--txt3)}:global(.trabajando){animation:gira 1.1s linear infinite}@keyframes gira{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){:global(.trabajando){animation:none}}</style>
