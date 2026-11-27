<script lang="ts">
  import { contextoNavegacion, type Navegacion, proyectos, tareasUI } from '$lib/estado';
  import { untrack } from 'svelte';
  import { cerrarTrabajo } from './escritorio.svelte';
  import VentanaEscritorio from './VentanaEscritorio.svelte';
  import ContenidoVentana from './ContenidoVentana.svelte';
  import type { Limites } from './ventanasModelo';
  let { ventana, area, indice }: { ventana:{ id:string; navegacion:Navegacion; minimizada:boolean }; area:Limites; indice:number } = $props();
  contextoNavegacion(untrack(() => ventana.navegacion));
  let cargada = $state(false);
  $effect(() => { if (!ventana.minimizada) cargada = true; });
  const titulo = $derived([
    proyectos.lista.find(p => p.id === ventana.navegacion.nav.proyecto)?.nombre,
    tareasUI.objetivos.find(t => t.id === ventana.navegacion.nav.tarea)?.titulo,
  ].filter(Boolean).join(' · ') || 'Área de trabajo');
</script>
<VentanaEscritorio id={ventana.id} {titulo} icono="maletin" {area} {indice} principal={ventana.id === 'principal'} trabajo minimizada={ventana.minimizada} alCerrar={ventana.id === 'principal' ? undefined : () => cerrarTrabajo(ventana.id)}>
  {#if cargada}<ContenidoVentana />{/if}
</VentanaEscritorio>
