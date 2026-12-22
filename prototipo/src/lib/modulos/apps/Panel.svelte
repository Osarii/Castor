<script module lang="ts">
  let ultimaAppUsada = '';
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import { apps } from '$lib/servicios/apps';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import { menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { chats, proyectos, tareasVisibles } from '$lib/estado';
  import { consultarCarpetasProyectos } from '$lib/servicios/carpetasProyectos';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { accionPrincipalConManifiesto, armarFilasApps, focoDeApps, type AccionPrincipalApp, type FilaApp } from './appsVistaModelo';
  import FocoApps from './FocoApps.svelte';
  import ListaApps from './ListaApps.svelte';
  import InspectorApp from './InspectorApp.svelte';
  import HerramientasApps from './HerramientasApps.svelte';

  let creando = $state(false);
  let seleccionadaId = $state('');
  let herramientaActiva = $state<'crear' | 'github' | null>(null);
  let solicitudPrueba = $state(0);
  let appSolicitada = $state('');
  let ultimaUsada = $state(ultimaAppUsada);
  let cuerpo = $state<HTMLElement>();
  let pruebaDisponible = $state<{ ruta: string; disponible: boolean } | null>(null);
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
  const actividad = $derived(Object.fromEntries(Object.entries(chats.porProyecto).map(([id, chat]) => [id, chat.actualizadoEn])));
  const foco = $derived(focoDeApps(filas, ultimaUsada, actividad));
  const otras = $derived(filas.filter(f => f.id !== foco?.id));
  const accionFoco = $derived(foco && accionPrincipalConManifiesto(
    foco, !!foco.carpeta && (pruebaDisponible?.ruta !== foco.carpeta || pruebaDisponible.disponible),
  ));

  $effect(() => {
    const ruta = foco?.accionPrincipal.id === 'probar' ? foco.carpeta : '';
    void revisionDependencias;
    if (!ruta) return;
    let vigente = true;
    void apps('manifiesto', { repo: ruta }).then(() => {
      if (vigente) pruebaDisponible = { ruta, disponible: true };
    }).catch(() => {
      if (vigente) pruebaDisponible = { ruta, disponible: false };
    });
    return () => { vigente = false; };
  });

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

  function recordarApp(app: FilaApp) {
    ultimaAppUsada = ultimaUsada = app.id;
  }

  function abrirProyecto(app: FilaApp) {
    recordarApp(app);
    navegacionPrincipal.irProyecto(app.id);
  }

  function seleccionar(id: string) {
    if (seleccionadaId !== id) appSolicitada = '';
    seleccionadaId = id;
  }

  function cerrarInspector() {
    const devolverFoco = cuerpo?.querySelector('.inspector-app')?.contains(document.activeElement);
    const id = seleccionadaId;
    seleccionar('');
    if (devolverFoco) {
      void tick().then(() => {
        const fila = cuerpo?.querySelector<HTMLButtonElement>(`[data-app-id="${CSS.escape(id)}"]`);
        const detalle = cuerpo?.querySelector<HTMLButtonElement>('.foco-app button:last-child');
        // Enfocar la fila cerrada no debe volver a abrirla.
        (fila ?? detalle)?.focus({ preventScroll: true });
        seleccionar('');
      });
    }
  }

  function ejecutarPrincipal(app: FilaApp, accion: AccionPrincipalApp) {
    recordarApp(app);
    if (accion.id === 'planificar') { proyectoPlan = app; return; }
    if (accion.id === 'probar') { probarApp(app); return; }
    if (accion.tareaId) {
      navegacionPrincipal.irTarea(app.id, accion.tareaId, 'fases');
      navegacionPrincipal.nav.fase = (accion.id === 'aprobar' ? accion.faseId : app.faseVisibleId) ?? null;
      return;
    }
    abrirProyecto(app);
  }

  async function verDetalle(app: FilaApp) {
    seleccionar(app.id);
    await tick();
    cuerpo?.querySelector<HTMLButtonElement>('.inspector-app button')?.focus();
  }

  function probarApp(app: FilaApp) {
    recordarApp(app);
    herramientaActiva = null;
    seleccionar(app.id);
    appSolicitada = app.id;
    solicitudPrueba += 1;
    void tick().then(() => {
      const inspector = cuerpo?.querySelector('.inspector-app');
      if (!inspector?.contains(document.activeElement)) inspector?.querySelector('button')?.focus();
    });
  }

  function abrirConDobleClic(nodo: HTMLElement) {
    let primeraFila: string | undefined;
    function clic(evento: MouseEvent) {
      // El primer clic abre el inspector y puede mover la fila entre ambos clics.
      if (evento.detail === 2 && primeraFila) {
        const app = filas.find(f => f.id === primeraFila);
        primeraFila = undefined;
        if (app) {
          evento.preventDefault();
          evento.stopPropagation();
          abrirProyecto(app);
        }
      } else {
        primeraFila = evento.detail === 1 && evento.target instanceof Element
          ? evento.target.closest<HTMLButtonElement>('[data-app-id]')?.dataset.appId : undefined;
      }
    }
    nodo.addEventListener('click', clic, true);
    return { destroy: () => nodo.removeEventListener('click', clic, true) };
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
      cerrarInspector();
    }
  }
</script>

<svelte:window onkeydown={teclaVentana} />

<section class="panel-aplicacion vista-escritorio vista-apps" aria-label="Apps">
  <PaginaHerramienta titulo="Apps" soloBarra>
    {#snippet controles()}
      <details class="menu-mas-apps" use:plegable={{ popover: true, efecto: menu }}>
        <summary class="control-vista" aria-label="Más herramientas">Más</summary>
        <div class="opciones-apps">
          <BotonPagina variante="discreto" tamano="fila" data-cierra-popover onclick={() => abrirHerramienta('crear')}>
            Crear desde plantilla
          </BotonPagina>
          <BotonPagina variante="discreto" tamano="fila" data-cierra-popover onclick={() => abrirHerramienta('github')}>
            Explorar GitHub
          </BotonPagina>
        </div>
      </details>
    {/snippet}
    {#snippet principal()}
      {#if filas.length || herramientaActiva}
        <BotonPagina variante="suave" tamano="fila" onclick={() => (creando = true)}>
          <Icono nombre="mas" />Nueva app
        </BotonPagina>
      {/if}
    {/snippet}
  </PaginaHerramienta>

  {#if herramientaActiva}
    <PaginaQuimera etiqueta="Herramientas de Apps">
      <div>
        <BotonPagina variante="discreto" tamano="fila" onclick={() => (herramientaActiva = null)}>
          <Icono nombre="atras" tamano={14} />Volver a Apps
        </BotonPagina>
      </div>
      <HerramientasApps herramienta={herramientaActiva} />
    </PaginaQuimera>
  {:else}
    <div class="cuerpo-apps" class:con-detalle={!!seleccionada} bind:this={cuerpo} use:abrirConDobleClic>
      <PaginaQuimera etiqueta="Tus apps" foco={foco && foco.id !== seleccionadaId ? portada : undefined}>
        {#if foco}
          <ListaApps
            filas={otras}
            {seleccionadaId}
            alSeleccionar={seleccionar}
            alAbrirProyecto={abrirProyecto}
            alProbarApp={probarApp}
            alLimpiarSeleccion={cerrarInspector}
          />
        {:else}
          <div class="vacio-apps">
            <VacioPagina frase="Todavía no tenés apps.">
              {#snippet accion()}<BotonPagina onclick={() => (creando = true)}>Nueva app</BotonPagina>{/snippet}
            </VacioPagina>
          </div>
        {/if}
      </PaginaQuimera>
      {#if seleccionada}
        {@const app = seleccionada}
        <InspectorApp
          {app}
          solicitudPrueba={appSolicitada === app.id ? solicitudPrueba : 0}
          {revisionDependencias}
          alEjecutarPrincipal={accion => ejecutarPrincipal(app, accion)}
          alCerrar={cerrarInspector}
        />
      {/if}
    </div>
  {/if}
</section>

{#snippet portada()}
  {#if foco && accionFoco}
    {@const app = foco}
    {@const accion = accionFoco}
    <FocoApps {app} {accion} compacto={!!seleccionada}
      alEjecutar={() => ejecutarPrincipal(app, accion)} alVerDetalle={() => verDetalle(app)} />
  {/if}
{/snippet}

{#if creando}
  <NuevaTarea abierto appEscritorio alCerrar={() => (creando = false)} />
{/if}
{#if proyectoPlan}
  <NuevaTarea abierto appEscritorio tituloInicial={proyectoPlan.nombre} repoInicial={proyectoPlan.carpeta} alCerrar={() => (proyectoPlan = null)} />
{/if}

<style>
  .vista-apps {
    display:flex;
    flex-direction:column;
    height:100%;
    min-height:0;
    min-width:0;
    background:var(--hoy-fondo) !important;
    container-type:inline-size;
    container-name:apps;
  }

  .cuerpo-apps { display:flex; flex:1; min-height:0; min-width:0; }
  .cuerpo-apps.con-detalle :global(.pagina-quimera .contenido) { padding-block-start:12px; }
  .vacio-apps { padding-block:clamp(36px,14vh,140px); }

  :global(.barra:has(.menu-mas-apps[open])) { position:relative; z-index:20; }
  .menu-mas-apps { position:relative; z-index:2; }
  .menu-mas-apps .opciones-apps {
    position:absolute;
    inset-block-start:calc(100% + 6px);
    inset-inline-end:0;
    background:var(--hoy-fila);
    border-radius:12px;
    display:grid;
    gap:4px;
    min-width:13rem;
    padding:4px;
  }

  .menu-mas-apps summary { border:0; background:transparent; color:var(--txt); }
  .menu-mas-apps summary:hover, .menu-mas-apps[open] summary { background:var(--hoy-suave); }
  .menu-mas-apps .opciones-apps :global(button) { justify-content:flex-start; text-align:start; width:100%; }

  @container apps (max-width:470px) {
    .cuerpo-apps.con-detalle :global(.pagina-quimera) { display:none; }
  }
</style>
