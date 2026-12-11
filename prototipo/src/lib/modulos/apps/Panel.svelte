<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import { menu, relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { chats, proyectos, tareasVisibles } from '$lib/estado';
  import { consultarCarpetasProyectos } from '$lib/servicios/carpetasProyectos';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { armarFilasApps, type AccionPrincipalApp, type FilaApp } from './appsVistaModelo';
  import ListaApps from './ListaApps.svelte';
  import InspectorApp from './InspectorApp.svelte';
  import HerramientasApps from './HerramientasApps.svelte';

  let creando = $state(false);
  let seleccionadaId = $state('');
  let herramientaActiva = $state<'crear' | 'github' | null>(null);
  let solicitudPrueba = $state(0);
  let idsAppsDetectadas = $state<string[]>([]);
  let proyectoPlan = $state<FilaApp | null>(null);

  const reposPorProyecto = $derived(
    Object.fromEntries(Object.entries(chats.contextos).map(([id, ctx]) => [id, ctx?.repo])),
  );
  const tareas = $derived(tareasVisibles());
  const proyectosApp = $derived(proyectos.lista.filter(p => chats.contextos[p.id]?.app || idsAppsDetectadas.includes(p.id)));
  const filas = $derived(armarFilasApps(tareas, reposPorProyecto, proyectosApp));
  const revisionDependencias = $derived(tareas.flatMap(t => t.objetivo.tareas.map(f => f.integrada_en ?? '')).join(','));
  const seleccionada = $derived(filas.find(f => f.id === seleccionadaId) ?? null);
  const principalEnBarra = $derived(herramientaActiva !== null || (filas.length > 0 && !seleccionada));

  $effect(() => {
    const lista = proyectos.lista;
    const rutas = lista.map(p => p.repo || reposPorProyecto[p.id] || '');
    let vigente = true;
    void consultarCarpetasProyectos(rutas).then(carpetas => {
      if (vigente) idsAppsDetectadas = lista.filter((_, i) => carpetas[i]?.esApp).map(p => p.id);
    }).catch(() => { if (vigente) idsAppsDetectadas = []; });
    return () => { vigente = false; };
  });

  $effect(() => {
    if (seleccionadaId && !filas.some(f => f.id === seleccionadaId)) {
      seleccionadaId = '';
    }
  });

  function abrirProyecto(app: FilaApp) {
    navegacionPrincipal.irProyecto(app.id);
  }

  function ejecutarPrincipal(accion: AccionPrincipalApp) {
    if (!seleccionada) return;
    if (accion.id === 'planificar') { proyectoPlan = seleccionada; return; }
    if (accion.id === 'aprobar') {
      navegacionPrincipal.irTarea(seleccionada.id, accion.tareaId, 'fases');
      navegacionPrincipal.nav.fase = accion.faseId ?? null;
      return;
    }
    navegacionPrincipal.irProyecto(seleccionada.id);
  }

  function probarAppDesdeMenu(app: FilaApp) {
    herramientaActiva = null;
    seleccionadaId = app.id;
    solicitudPrueba += 1;
  }

  function abrirHerramienta(id: 'crear' | 'github') {
    herramientaActiva = id;
  }

  function teclaVentana(evento: KeyboardEvent) {
    if (evento.key !== 'Escape' || evento.defaultPrevented || creando || proyectoPlan) return;
    if (evento.target instanceof HTMLInputElement || evento.target instanceof HTMLTextAreaElement || evento.target instanceof HTMLSelectElement) return;
    if (herramientaActiva) {
      evento.preventDefault();
      herramientaActiva = null;
    } else if (seleccionadaId) {
      evento.preventDefault();
      seleccionadaId = '';
    }
  }
</script>

<svelte:window onkeydown={teclaVentana} />

<section class="panel-aplicacion vista-escritorio vista-apps" aria-label="Apps">
  <PaginaHerramienta titulo="Apps" soloBarra>
    {#snippet controles()}
      <details class="popover-vista menu-mas" use:plegable={{ popover: true, efecto: menu }}>
        <summary class="control-vista" aria-label="Más herramientas">Más</summary>
        <div class="contenido-popover-vista">
          <button type="button" class="control-vista" data-cierra-popover onclick={() => abrirHerramienta('crear')}>
            Crear desde plantilla
          </button>
          <button type="button" class="control-vista" data-cierra-popover onclick={() => abrirHerramienta('github')}>
            Explorar GitHub
          </button>
        </div>
      </details>
    {/snippet}
    {#snippet principal()}
      {#if principalEnBarra}
        <button type="button" class="control-vista primaria-vista" use:relleno onclick={() => (creando = true)}>
          <Icono nombre="mas" /><EtiquetaRodante>Nueva app</EtiquetaRodante>
        </button>
      {:else}
        <button type="button" class="control-vista" onclick={() => (creando = true)}>
          <Icono nombre="mas" />Nueva app
        </button>
      {/if}
    {/snippet}
  </PaginaHerramienta>

  {#if herramientaActiva}
    <div class="area-herramienta">
      <div class="barra-volver">
        <button type="button" class="control-vista" onclick={() => (herramientaActiva = null)}>
          <Icono nombre="atras" tamano={14} />Volver a Apps
        </button>
      </div>
      <HerramientasApps herramienta={herramientaActiva} />
    </div>
  {:else}
    <div class="cuerpo-apps">
      <ListaApps
        {filas}
        {seleccionadaId}
        alSeleccionar={id => (seleccionadaId = id)}
        alAbrirProyecto={abrirProyecto}
        alProbarApp={probarAppDesdeMenu}
        alLimpiarSeleccion={() => (seleccionadaId = '')}
        alCrearNueva={() => (creando = true)}
      />
      {#if seleccionada}
        <InspectorApp
          app={seleccionada}
          {solicitudPrueba}
          {revisionDependencias}
          alEjecutarPrincipal={ejecutarPrincipal}
          alCerrar={() => (seleccionadaId = '')}
        />
      {/if}
    </div>
  {/if}
</section>

{#if creando}
  <NuevaTarea abierto appEscritorio alCerrar={() => (creando = false)} />
{/if}
{#if proyectoPlan}
  <NuevaTarea abierto appEscritorio tituloInicial={proyectoPlan.nombre} repoInicial={proyectoPlan.carpeta} alCerrar={() => (proyectoPlan = null)} />
{/if}

<style>
  .vista-apps {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    min-width: 0;
  }

  .cuerpo-apps {
    display: flex;
    flex: 1;
    min-height: 0;
    min-width: 0;
  }

  .area-herramienta {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }

  .barra-volver {
    padding: 10px 20px;
    border-bottom: 1px solid var(--linea);
  }

  .menu-mas .contenido-popover-vista {
    display: grid;
    gap: 4px;
    min-width: 11rem;
    padding: 4px;
  }

  .menu-mas .contenido-popover-vista button {
    justify-content: flex-start;
    width: 100%;
  }
</style>
