<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { fundirSeleccion, relleno } from '$lib/ui/movimiento';
  import { abrirRuta, copiar, menuEntidad } from '$lib/shell/menuEntidad';
  import type { FilaApp } from './appsVistaModelo';

  let {
    filas,
    seleccionadaId,
    alSeleccionar,
    alAbrirProyecto,
    alProbarApp,
    alLimpiarSeleccion,
    alCrearNueva,
  }: {
    filas: FilaApp[];
    seleccionadaId: string;
    alSeleccionar: (id: string) => void;
    alAbrirProyecto: (app: FilaApp) => void;
    alProbarApp: (app: FilaApp) => void;
    alLimpiarSeleccion: () => void;
    alCrearNueva: () => void;
  } = $props();

  function teclaFila(evento: KeyboardEvent, app: FilaApp) {
    if (evento.key === 'Enter') {
      evento.preventDefault();
      alAbrirProyecto(app);
    } else if (evento.key === 'Escape') {
      evento.preventDefault();
      alLimpiarSeleccion();
    }
  }

  function menuContextual(evento: MouseEvent, app: FilaApp) {
    const acciones: { id: string; text: string; action: () => void }[] = [
      { id: 'abrir-proyecto', text: 'Abrir proyecto', action: () => alAbrirProyecto(app) },
    ];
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
    {#each filas as app (app.id)}
      <button
        type="button"
        class="fila-app"
        class:activa={seleccionadaId === app.id}
        data-fila
        data-app-id={app.id}
        aria-current={seleccionadaId === app.id ? 'true' : undefined}
        use:fundirSeleccion={seleccionadaId === app.id}
        onclick={() => alSeleccionar(app.id)}
        onfocus={() => alSeleccionar(app.id)}
        ondblclick={() => alAbrirProyecto(app)}
        onkeydown={e => teclaFila(e, app)}
        oncontextmenu={e => menuContextual(e, app)}
      >
        <span class="icono-app" aria-hidden="true"><Icono nombre="ventanas" tamano={15} /></span>
        <span class="identidad">
          <span class="nombre">{app.nombre}</span>
          {#if app.tipoOStack}
            <span class="meta">{app.tipoOStack}</span>
          {/if}
        </span>
        <span
          class="estado"
          class:atencion={app.claveEstado === 'espera_aprobacion'}
          class:detenida={app.claveEstado === 'detenida'}
          class:verificada={app.claveEstado === 'verificada'}
        >
          {app.estadoTexto}
        </span>
      </button>
    {/each}
  </nav>
{:else}
  <div class="vacio" role="status">
    <h2>Todavía no hay apps</h2>
    <p>Describe qué quieres construir y Quimera crea la carpeta, organiza las fases y te deja probarla aquí.</p>
    <button type="button" class="control-vista primaria-vista" use:relleno onclick={alCrearNueva}>
      <Icono nombre="mas" tamano={14} />Nueva app
    </button>
  </div>
{/if}

<style>
  .lista-apps {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
    overflow: auto;
  }

  .fila-app {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 44px;
    padding: 8px 16px;
    border: 0;
    border-bottom: 1px solid var(--linea);
    border-radius: 0;
    background: transparent;
    color: var(--txt);
    font-size: 13px;
    text-align: start;
    cursor: default;
  }

  @media (hover: hover) {
    .fila-app:hover:not(.activa) {
      background: var(--hover);
    }
  }

  .fila-app.activa {
    background: var(--sel);
  }

  .icono-app {
    display: grid;
    place-items: center;
    color: var(--txt2);
    flex: none;
  }

  .fila-app.activa .icono-app {
    color: var(--pri-t);
  }

  .identidad {
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }

  .nombre {
    font-weight: 500;
    color: var(--txt);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    font-size: 11px;
    color: var(--txt3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .estado {
    margin-inline-start: auto;
    flex: none;
    font-size: 12px;
    color: var(--txt2);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .estado.atencion {
    color: var(--atn);
  }

  .estado.detenida {
    color: var(--rojo);
  }

  .estado.verificada {
    color: var(--ok);
  }

  .vacio {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    margin-inline: auto;
    padding: 32px 24px;
    max-width: 420px;
    text-align: center;
  }

  .vacio h2 {
    margin: 0;
    font-family: var(--sans);
    font-size: 15px;
    font-weight: 600;
    color: var(--txt);
  }

  .vacio p {
    margin: 0 0 4px;
    max-width: 42ch;
    font-size: 13px;
    line-height: 1.45;
    color: var(--txt2);
  }
</style>
