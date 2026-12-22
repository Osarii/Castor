<script lang="ts">
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { abrirRuta, copiar, menuEntidad } from '$lib/shell/menuEntidad';
  import { estadoVisibleApp, tonoApp, type FilaApp } from './appsVistaModelo';

  let {
    filas, seleccionadaId, alSeleccionar, alAbrirProyecto, alProbarApp, alLimpiarSeleccion,
  }: {
    filas: FilaApp[];
    seleccionadaId: string;
    alSeleccionar: (id: string) => void;
    alAbrirProyecto: (app: FilaApp) => void;
    alProbarApp: (app: FilaApp) => void;
    alLimpiarSeleccion: () => void;
  } = $props();

  const grupos = $derived([
    { titulo: 'En marcha', filas: filas.filter(f => f.claveEstado !== 'verificada') },
    { titulo: 'Terminadas', filas: filas.filter(f => f.claveEstado === 'verificada') },
  ]);

  // FilaPagina expone el clic y el menú. La selección y los atajos viven en Apps.
  function interaccion(nodo: HTMLElement, actual: { app: FilaApp; activa: boolean }) {
    const boton = nodo.querySelector<HTMLButtonElement>('button[data-fila]');
    if (!boton) return;
    const fila = boton;
    function actualizar(valor: typeof actual) {
      actual = valor;
      fila.dataset.appId = valor.app.id;
      if (valor.activa) fila.setAttribute('aria-current', 'true');
      else fila.removeAttribute('aria-current');
    }
    function enfocar() {
      if (fila.matches(':focus-visible')) alSeleccionar(actual.app.id);
    }
    function tecla(evento: KeyboardEvent) {
      if (evento.key === 'Enter') {
        evento.preventDefault();
        alAbrirProyecto(actual.app);
      } else if (evento.key === 'Escape') {
        evento.preventDefault();
        alLimpiarSeleccion();
      }
    }
    actualizar(actual);
    fila.addEventListener('focus', enfocar);
    fila.addEventListener('keydown', tecla);
    return {
      update: actualizar,
      destroy() {
        fila.removeEventListener('focus', enfocar);
        fila.removeEventListener('keydown', tecla);
      },
    };
  }

  function menuContextual(evento: MouseEvent, app: FilaApp) {
    const acciones = [{ id: 'abrir-proyecto', text: 'Abrir proyecto', action: () => alAbrirProyecto(app) }];
    if (app.carpeta) {
      acciones.push(
        { id: 'probar-app', text: 'Probar', action: () => alProbarApp(app) },
        { id: 'mostrar-finder', text: 'Mostrar en Finder', action: () => void abrirRuta(app.carpeta, true) },
        { id: 'copiar-ruta', text: 'Copiar ruta', action: () => void copiar(app.carpeta) },
      );
    }
    void menuEntidad(evento, { tipo: 'proyecto', acciones });
  }
</script>

{#if filas.length}
  <nav class="lista-apps" aria-label="Apps" use:navegarFilas>
    {#each grupos as grupo (grupo.titulo)}
      {#if grupo.filas.length}
        <SeccionPagina titulo={grupo.titulo}>
          {#each grupo.filas as app (app.id)}
            {@const estado = estadoVisibleApp(app)}
            {@const activa = seleccionadaId === app.id}
            <div class="fila-app" class:activa use:interaccion={{ app, activa }}>
              <FilaPagina nombre={app.nombre} {estado} tono={tonoApp[app.claveEstado]}
                dato={app.tipoOStack} lectura={[app.nombre, estado, app.faseVisibleDato, app.tipoOStack].filter(Boolean).join(' · ')}
                onclick={() => alSeleccionar(app.id)} oncontextmenu={evento => menuContextual(evento, app)}>
                {#snippet marca()}<FiguraProyecto lados={app.lados} tamano={42} />{/snippet}
                {#snippet acciones()}
                  {#if app.carpeta}
                    <BotonPagina variante="discreto" tamano="fila" aria-label={`Probar ${app.nombre}`} onclick={() => alProbarApp(app)}>Probar</BotonPagina>
                  {/if}
                  <BotonPagina variante="discreto" tamano="fila" aria-label={`Abrir ${app.nombre}`} onclick={() => alAbrirProyecto(app)}>Abrir</BotonPagina>
                {/snippet}
              </FilaPagina>
            </div>
          {/each}
        </SeccionPagina>
      {/if}
    {/each}
  </nav>
{/if}

<style>
  .lista-apps { display:grid; gap:26px; min-width:0; max-inline-size:760px; }
  .fila-app.activa :global(.fila-pagina) { background:var(--hoy-fila); }
  .fila-app :global(.fila-pagina .dato) {
    order:1;
    flex:0 1 110px;
    text-align:start;
    color:var(--txt2);
    font-size:13px;
    font-weight:400;
  }
  .fila-app :global(.fila-pagina .acciones) { order:2; min-inline-size:142px; }
  @container (max-width:520px) {
    .fila-app :global(.fila-pagina) { display:grid; grid-template-columns:minmax(0,1fr) auto; gap:0 4px; padding-block:4px; }
    .fila-app :global(.fila-pagina .abrir) { grid-column:1; padding-block:4px; }
    .fila-app :global(.fila-pagina .dato) { grid-column:1; padding:0 0 4px 70px; }
    .fila-app :global(.fila-pagina .acciones) { grid-area:1 / 2 / span 2; margin:0; min-inline-size:0; }
    .fila-app :global(.fila-pagina .acciones button) { padding-inline:9px; }
  }
  @container (max-width:340px) {
    .fila-app :global(.fila-pagina .acciones) { flex-direction:column; align-items:flex-end; gap:0; }
  }
</style>
