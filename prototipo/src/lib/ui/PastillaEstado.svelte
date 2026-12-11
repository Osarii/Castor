<script lang="ts">
  import { colorEstado, familiaDeEstado } from './estadoColorModelo';
  import PuntoAgente from './PuntoAgente.svelte';
  let { estado, texto = estado }: { estado: string; texto?: string } = $props();
  const familia = $derived(familiaDeEstado(estado));
</script>

<span class="pastilla-semantica" data-familia={familia} style:--tinta-estado={colorEstado(estado)}>
  {#if familia === 'activo'}<PuntoAgente estado="Trabajando" />{/if}{texto}
</span>
