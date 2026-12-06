<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { previewApp } from './preview.svelte';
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
  <PaginaHerramienta titulo="Apps" soloBarra>
    {#snippet principal()}
      <button class="control-vista primaria-vista" use:relleno onclick={() => creando = true}>
        <Icono nombre="mas" /><EtiquetaRodante>Nueva app</EtiquetaRodante>
      </button>
    {/snippet}
  </PaginaHerramienta>
  <PestanasSeccion etiqueta="Apps y herramientas" activa={seleccionado}
    seleccionar={id => seleccionado = id}
    secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] },
      { filas: herramientas.map(h => ({ id: h.id, titulo: h.nombre, icono: 'herramienta' })) }]}>
    {#if seleccionado === 'portada'}
      <PaginaHerramienta expandir>
        {#snippet metricas()}
          <TarjetaMetrica etiqueta="Proyectos de apps" valor={proyectosApp.length} />
          <TarjetaMetrica etiqueta="Tareas de apps" valor={tareasApp.length} />
          <TarjetaMetrica etiqueta="Vistas previas activas" valor={previewApp.activa ? 1 : 0} />
        {/snippet}
        <Tarjeta titulo="Apps de escritorio">
          {#if proyectosApp.length}
            <nav aria-label="Proyectos de apps de escritorio" use:navegarFilas>
              {#each proyectosApp as p (p.id)}
                <button class="fila-escritorio" data-fila onclick={() => abrirProyecto(p.id)}>
                  <Icono nombre="maletin" />
                  <span class="fila-principal">{p.nombre}</span><small>{p.estadoTexto}</small>
                </button>
              {/each}
            </nav>
          {:else}
            <EstadoVacio icono="ventanas" titulo="Todavía no hay proyectos de apps">
              <button class="control-vista" onclick={() => creando = true}>Nueva app</button>
            </EstadoVacio>
          {/if}
        </Tarjeta>
        <ComoFunciona>
          <p>La lista se arma con las tareas visibles que piden una app de escritorio. Una prueba web iniciada desde Probar y preparar puede anunciar una vista previa local al Navegador.</p>
        </ComoFunciona>
      </PaginaHerramienta>
    {:else}
      <PaginaHerramienta expandir>
        <Tarjeta><HerramientasApps herramienta={herramienta?.id ?? ''} /></Tarjeta>
      </PaginaHerramienta>
    {/if}
  </PestanasSeccion>
</section>

{#if creando}<NuevaTarea abierto appEscritorio alCerrar={() => creando = false} />{/if}
