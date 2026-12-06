<script lang="ts">
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { tareasVisibles } from '$lib/estado';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { esPedidoAppEscritorio } from './appsVistaModelo';
  import HerramientasApps from './HerramientasApps.svelte';

  const herramientas = [
    { id: 'crear', nombre: 'Crear proyecto' }, { id: 'probar', nombre: 'Probar y preparar' },
    { id: 'doctor', nombre: 'Revisar dependencias' }, { id: 'cambios', nombre: 'Explicar cambios' },
    { id: 'github', nombre: 'Explorar GitHub' },
  ];
  let seleccionado = $state('portada');
  let creando = $state(false);
  const tareasApp = $derived(tareasVisibles().filter(tarea => tarea.objetivo.tareas.some(fase => esPedidoAppEscritorio(fase.criterio))));
  const proyectosApp = $derived([...new Map(tareasApp.map(tarea => [tarea.proyecto.id, tarea.proyecto])).values()]);
  const herramienta = $derived(herramientas.find(item => item.id === seleccionado));

  function abrirProyecto(id: string) {
    navegacionPrincipal.irProyecto(id);
  }

</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Apps">
  <BarraHerramientas titulo="Apps">
    <button class="control-vista primaria-vista" use:relleno onclick={() => creando = true}>
      <Icono nombre="mas" /><EtiquetaRodante>Nueva app</EtiquetaRodante>
    </button>
  </BarraHerramientas>
  <PestanasSeccion etiqueta="Apps y herramientas" activa={seleccionado}
    seleccionar={id => seleccionado = id}
    secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] },
      { filas: herramientas.map(h => ({ id: h.id, titulo: h.nombre, icono: 'herramienta' })) }]}>
    {#if seleccionado === 'portada'}
      <PortadaApp titulo="Portada de apps" icono="ventanas" vacio="Crea una app de escritorio"
        metricas={proyectosApp.length ? [
          { etiqueta: 'Apps en proyectos', valor: proyectosApp.length },
          { etiqueta: 'Tareas de apps', valor: tareasApp.length },
        ] : []}
        tituloFilas="Apps de escritorio"
        filas={proyectosApp.slice(0, 6).map(p => ({
          id: p.id, titulo: p.nombre, detalle: p.estadoTexto, icono: 'maletin', abrir: () => abrirProyecto(p.id),
        }))}>
        {#snippet accionVacia()}<button class="control-vista" onclick={() => creando = true}>Nueva app</button>{/snippet}
      </PortadaApp>
    {:else}
    <div class="inspector-escritorio">
      <div hidden={!herramienta}><HerramientasApps herramienta={herramienta?.id ?? ''} /></div>
    </div>
    {/if}
  </PestanasSeccion>
</section>

{#if creando}<NuevaTarea abierto appEscritorio alCerrar={() => creando = false} />{/if}
