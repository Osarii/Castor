<script lang="ts">
  import { contextoNavegacion, type Navegacion, proyectos, tareasUI, tareasVisibles } from '$lib/estado';
  import { untrack } from 'svelte';
  import { cerrarTrabajo } from './escritorio.svelte';
  import VentanaEscritorio from './VentanaEscritorio.svelte';
  import ContenidoVentana from './ContenidoVentana.svelte';
  import type { Limites } from './ventanasModelo';
  let { ventana, area }: { ventana:{ id:string; navegacion:Navegacion; minimizada:boolean }; area:Limites } = $props();
  contextoNavegacion(untrack(() => ventana.navegacion));
  let cargada = $state(false);
  const tarea = $derived(tareasVisibles().find(t => t.id === ventana.navegacion.nav.tarea));
  $effect(() => { if (!ventana.minimizada) cargada = true; });
  const titulo = $derived([
    proyectos.lista.find(p => p.id === ventana.navegacion.nav.proyecto)?.nombre,
    tareasUI.objetivos.find(t => t.id === ventana.navegacion.nav.tarea)?.titulo,
  ].filter(Boolean).join(' · ') || 'Área de trabajo');
</script>
<VentanaEscritorio id={ventana.id} {titulo} estado={tarea?.estado} agente={tarea?.agente} icono="maletin" {area} trabajo minimizada={ventana.minimizada} alCerrar={ventana.id === 'principal' ? undefined : () => cerrarTrabajo(ventana.id)}>
  {#if cargada}<ContenidoVentana principal={ventana.id === 'principal'} />{/if}
</VentanaEscritorio>
