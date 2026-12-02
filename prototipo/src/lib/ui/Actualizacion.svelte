<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import {
    servicioActualizacion,
    type EstadoActualizacion,
    type ServicioActualizacion,
  } from '$lib/servicios/actualizacion';
  import Icono from './Icono.svelte';

  interface Props {
    servicio?: ServicioActualizacion;
    autoConsultar?: boolean;
    mostrarCuandoAlDia?: boolean;
  }

  let {
    servicio = servicioActualizacion,
    // En la copia de desarrollo no se busca solo: su versión no corresponde a ninguna publicación.
    autoConsultar = !import.meta.env.DEV,
    mostrarCuandoAlDia = false,
  }: Props = $props();

  let estado = $state<EstadoActualizacion>({ fase: 'inactivo' });
  let descartadoManualmente = $state(false);

  function formatearMB(bytes?: number): string {
    if (bytes === undefined || bytes <= 0) return '';
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  async function iniciarDescarga(): Promise<void> {
    try {
      await servicio.descargarEInstalar();
    } catch {
      // El error se gestiona internamente y se emite en el estado
    }
  }

  function descartar(): void {
    descartadoManualmente = true;
    servicio.descartarAviso();
  }

  async function reintentar(): Promise<void> {
    descartadoManualmente = false;
    try {
      await servicio.reintentar();
    } catch {
      // El error se gestiona internamente y se emite en el estado
    }
  }

  onMount(() => {
    const desuscribir = servicio.suscribir((nuevo) => {
      estado = nuevo;
      if (nuevo.fase !== 'inactivo') {
        descartadoManualmente = false;
      }
    });

    if (autoConsultar) {
      servicio.buscarActualizacion();
    }

    return desuscribir;
  });
</script>

{#if !descartadoManualmente && estado.fase !== 'inactivo'}
  {#if estado.fase === 'buscando'}
    <aside class="actualizador actualizador-buscando" aria-live="polite">
      <div class="actualizador-fila">
        <Icono nombre="girando" clase="icono-giro" />
        <span class="actualizador-texto">Buscando actualizaciones...</span>
      </div>
    </aside>
  {:else if estado.fase === 'al_dia' && mostrarCuandoAlDia}
    <aside class="actualizador actualizador-al-dia" aria-live="polite">
      <div class="actualizador-fila">
        <Icono nombre="check" clase="icono-exito" />
        <span class="actualizador-texto">Quimera está al día.</span>
        <button type="button" class="btn-cerrar" onclick={descartar} title="Cerrar">✕</button>
      </div>
    </aside>
  {:else if estado.fase === 'disponible'}
    <aside transition:suave|global class="actualizador actualizador-disponible" role="alert">
      <div class="actualizador-fila">
        <div class="actualizador-info">
          <Icono nombre="descargar" clase="icono-destacado" />
          <span class="actualizador-texto">
            Hay una versión nueva ({estado.disponible?.version}) ·
          </span>
          <button type="button" class="btn-accion" onclick={iniciarDescarga}>
            Actualizar
          </button>
        </div>
        <button
          type="button"
          class="btn-cerrar"
          onclick={descartar}
          title="Ahora no (seguir en la app)"
          aria-label="Cerrar aviso"
        >
          ✕
        </button>
      </div>
    </aside>
  {:else if estado.fase === 'descargando'}
    <aside class="actualizador actualizador-descargando" aria-live="polite">
      <div class="actualizador-col">
        <div class="actualizador-fila">
          <div class="actualizador-info">
            <Icono nombre="descargar" clase="icono-destacado icono-pulso" />
            <span class="actualizador-texto">
              Descargando actualización ({estado.progreso?.porcentaje ?? 0}%)...
            </span>
          </div>
          {#if estado.progreso?.bytesTotales}
            <span class="actualizador-metrica">
              {formatearMB(estado.progreso.bytesDescargados)} / {formatearMB(estado.progreso.bytesTotales)}
            </span>
          {/if}
        </div>
        <div class="progreso-barra">
          <div
            class="progreso-relleno"
            style="width: {Math.max(0, Math.min(100, estado.progreso?.porcentaje ?? 0))}%;"
          ></div>
        </div>
      </div>
    </aside>
  {:else if estado.fase === 'instalando'}
    <aside class="actualizador actualizador-instalando" aria-live="assertive">
      <div class="actualizador-fila">
        <Icono nombre="girando" clase="icono-giro" />
        <span class="actualizador-texto">
          Instalando actualización... La aplicación se reiniciará en un momento.
        </span>
      </div>
    </aside>
  {:else if estado.fase === 'error'}
    <aside transition:suave|global class="actualizador actualizador-error" role="alert">
      <div class="actualizador-col">
        <div class="actualizador-fila">
          <div class="actualizador-info">
            <Icono nombre="alerta" clase="icono-alerta" />
            <span class="actualizador-texto error-mensaje">
              No se pudo buscar ni instalar la actualización. Revisa la conexión y vuelve a intentar.
            </span>
          </div>
          <button type="button" class="btn-cerrar" onclick={descartar} title="Descartar y seguir en la app">
            ✕
          </button>
        </div>
        {#if estado.error}
          <details use:plegable class="actualizador-detalle"><summary>Ver detalle</summary><pre>{estado.error}</pre></details>
        {/if}
        <div class="actualizador-acciones">
          <button type="button" class="btn-reintentar" onclick={reintentar}>
            Reintentar
          </button>
          <button type="button" class="btn-descartar" onclick={descartar}>
            Continuar usando la app
          </button>
        </div>
      </div>
    </aside>
  {/if}
{/if}

<style>
  .actualizador-detalle { font: 0.6875rem var(--mono); color: var(--txt3); }
  .actualizador-detalle pre { margin: 4px 0 0; white-space: pre-wrap; user-select: text; }

  .actualizador {
    display: block;
    width: 100%;
    padding: 0.5rem 0.875rem;
    font-size: 0.8125rem;
    line-height: 1.25;
    border-radius: 0.375rem;
    box-sizing: border-box;
    transition: opacity var(--t-medio) var(--e-out);
  }

  .actualizador-buscando {
    background-color: var(--panel-2);
    color: var(--txt2);
    border: 1px solid var(--linea2);
  }

  .actualizador-al-dia {
    background-color: color-mix(in srgb, var(--ok) 8%, transparent);
    color: var(--ok);
    border: 1px solid color-mix(in srgb, var(--ok) 20%, transparent);
  }

  .actualizador-disponible {
    background-color: color-mix(in srgb, var(--txt2) 8%, transparent);
    color: var(--pri-t);
    border: 1px solid color-mix(in srgb, var(--txt2) 25%, transparent);
  }

  .actualizador-descargando {
    background-color: color-mix(in srgb, var(--txt2) 8%, transparent);
    color: var(--pri-t);
    border: 1px solid color-mix(in srgb, var(--txt2) 25%, transparent);
  }

  .actualizador-instalando {
    background-color: color-mix(in srgb, var(--atn) 8%, transparent);
    color: var(--atn);
    border: 1px solid color-mix(in srgb, var(--atn) 25%, transparent);
  }

  .actualizador-error {
    background-color: color-mix(in srgb, var(--rojo) 8%, transparent);
    color: var(--rojo);
    border: 1px solid color-mix(in srgb, var(--rojo) 25%, transparent);
  }

  .actualizador-fila {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.625rem;
  }

  .actualizador-col {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .actualizador-info {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .actualizador-texto {
    font-weight: 500;
  }

  .error-mensaje {
    word-break: break-word;
  }

  .actualizador-metrica {
    font-size: 0.75rem;
    opacity: 0.85;
    font-family: var(--mono);
  }

  .btn-accion {
    appearance: none;
    border: none;
    background-color: var(--pri);
    color: var(--sobre-pri);
    font-size: 0.8125rem;
    font-weight: 600;
    padding: 0.25rem 0.625rem;
    border-radius: 0.25rem;
    cursor: pointer;
    transition:none;
  }

  .btn-accion:hover {
    background-color: var(--pri);
  }

  .btn-cerrar {
    appearance: none;
    background: transparent;
    border: none;
    color: inherit;
    opacity: 0.6;
    font-size: 0.875rem;
    line-height: 1;
    padding: 0.25rem;
    cursor: pointer;
    border-radius: 0.25rem;
  }

  .btn-cerrar:hover {
    opacity: 1;
  }

  .progreso-barra {
    width: 100%;
    height: 0.375rem;
    background-color: rgba(0, 0, 0, 0.08);
    border-radius: 9999px;
    overflow: hidden;
  }

  .progreso-relleno {
    height: 100%;
    background-color: var(--pri);
    border-radius: 9999px;
    /* El progreso conserva el ancho exacto sin provocar cuadros extra de layout. */
  }

  .actualizador-acciones {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.25rem;
  }

  .btn-reintentar {
    appearance: none;
    border: 1px solid var(--rojo);
    background-color: var(--rojof);
    color: var(--rojo);
    font-size: 0.75rem;
    font-weight: 600;
    padding: 0.25rem 0.5rem;
    border-radius: 0.25rem;
    cursor: pointer;
  }

  .btn-reintentar:hover {
    background-color: color-mix(in srgb, var(--rojo) 18%, transparent);
  }

  .btn-descartar {
    appearance: none;
    border: 1px solid rgba(0, 0, 0, 0.15);
    background-color: transparent;
    color: inherit;
    font-size: 0.75rem;
    padding: 0.25rem 0.5rem;
    border-radius: 0.25rem;
    cursor: pointer;
  }

  .btn-descartar:hover {
    background-color: rgba(0, 0, 0, 0.04);
  }

  :global(.icono-giro) {
    animation: giro 1s linear infinite;
    width: 1rem;
    height: 1rem;
  }

  :global(.icono-pulso) {
    animation: pulso 1.5s ease-in-out infinite;
  }

  :global(.icono-destacado) {
    width: 1rem;
    height: 1rem;
  }

  :global(.icono-exito) {
    width: 1rem;
    height: 1rem;
    color: var(--ok);
  }

  :global(.icono-alerta) {
    width: 1rem;
    height: 1rem;
    color: var(--rojo);
  }

  @keyframes giro {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  @keyframes pulso {
    0%, 100% {
      opacity: 1;
    }
    50% {
      opacity: 0.5;
    }
  }
</style>
