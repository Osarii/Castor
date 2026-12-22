<script lang="ts">
  import { onDestroy, tick, untrack, type Snippet } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';
  import type { MensajeBot } from '../conversacionModelo';
  import type { Accion, Contexto } from '../modelo';
  import type { OpcionCuenta } from '../cuentasConversar';
  import BajarAlFinal from './BajarAlFinal.svelte';
  import ErrorMensaje from './ErrorMensaje.svelte';
  import IndicadorPensando from './IndicadorPensando.svelte';
  import MensajeHilo from './MensajeHilo.svelte';
  import {
    calcularEstadoScroll,
    construirPartesMensaje,
    debeMostrarBajar,
    requiereAprobacion,
    type EstadoEjecucionPropuesta,
  } from './partesModelo';

  let {
    seleccion,
    mensajes,
    nuevoId = '',
    portada = false,
    ocupado = false,
    validandoSesion = false,
    orbe,
    accionesPropuesta = [],
    contexto,
    estadoPropuesta,
    error = '',
    hayProveedor = false,
    puedeReintentar = false,
    deshabilitarAcciones = false,
    alAplicar,
    alDescartar,
    alReintentar,
    alComprobarSesion,
    cuentas = [],
    alElegirCuenta,
    encabezado,
    vacio,
    complemento,
  }: {
    seleccion: string;
    mensajes: readonly MensajeBot[];
    nuevoId?: string;
    portada?: boolean;
    ocupado?: boolean;
    validandoSesion?: boolean;
    orbe: EstadoOrbe;
    accionesPropuesta?: readonly Accion[];
    contexto: Contexto;
    estadoPropuesta: EstadoEjecucionPropuesta;
    error?: string;
    hayProveedor?: boolean;
    puedeReintentar?: boolean;
    deshabilitarAcciones?: boolean;
    alAplicar?: () => void;
    alDescartar?: () => void;
    alReintentar?: () => void;
    alComprobarSesion?: () => void;
    cuentas?: readonly OpcionCuenta[];
    alElegirCuenta?: (id: string) => void;
    encabezado?: Snippet;
    vacio?: Snippet;
    complemento?: Snippet;
  } = $props();

  let zona = $state<HTMLDivElement>();
  let enFondo = $state(true);
  let lejos = $state(false);
  let pegado = $state(true);
  let sinLeer = $state(0);
  let alturaEspaciador = $state(0);
  let anuncio = $state('');

  const nodosMensaje = new Map<string, HTMLElement>();
  let prevSeleccion = untrack(() => seleccion);
  let prevCantidad = untrack(() => mensajes.length);
  let prevError = untrack(() => error);
  let desplazamientoPropio = false;
  let temporizadorScroll: number | undefined;

  const indiceUltimoAsistente = $derived.by(() => {
    for (let i = mensajes.length - 1; i >= 0; i--) {
      if (mensajes[i].rol === 'asistente') return i;
    }
    return -1;
  });

  const mostrarAprobacion = $derived(requiereAprobacion(accionesPropuesta, estadoPropuesta));
  const mostrarBajar = $derived(!portada && debeMostrarBajar({ enFondo, lejos }, sinLeer));

  function registrarNodo(id: string, nodo: HTMLElement | null) {
    if (nodo) nodosMensaje.set(id, nodo);
    else nodosMensaje.delete(id);
  }

  function actualizarEstadoScroll() {
    if (!zona) return;
    const estado = calcularEstadoScroll(zona.scrollTop, zona.clientHeight, zona.scrollHeight);
    enFondo = estado.enFondo;
    lejos = estado.lejos;
    if (estado.enFondo) {
      pegado = true;
      sinLeer = 0;
    } else if (!desplazamientoPropio) {
      pegado = false;
    }
  }

  function desplazarA(top: number, suave: boolean) {
    if (!zona) return;
    desplazamientoPropio = true;
    window.clearTimeout(temporizadorScroll);
    const behavior: ScrollBehavior = suave && !movimientoReducido() ? 'smooth' : 'auto';
    if (typeof zona.scrollTo === 'function') zona.scrollTo({ top, behavior });
    else zona.scrollTop = top;
    temporizadorScroll = window.setTimeout(() => {
      desplazamientoPropio = false;
      actualizarEstadoScroll();
    }, behavior === 'smooth' ? 120 : 0);
  }

  onDestroy(() => {
    window.clearTimeout(temporizadorScroll);
  });

  function bajarAlFinal(suave = true) {
    if (!zona) return;
    pegado = true;
    sinLeer = 0;
    alturaEspaciador = 0;
    void tick().then(() => {
      if (zona) desplazarA(zona.scrollHeight, suave);
    });
  }

  function subirTurnoAlTope(idMensaje: string) {
    if (!zona) return;
    const nodo = nodosMensaje.get(idMensaje);
    if (!nodo) {
      bajarAlFinal(false);
      return;
    }
    alturaEspaciador = Math.max(0, zona.clientHeight - nodo.offsetHeight - 64);
    void tick().then(() => {
      if (!zona) return;
      const objetivo = nodosMensaje.get(idMensaje);
      if (!objetivo) return;
      desplazarA(Math.max(0, objetivo.offsetTop - 16), true);
    });
  }

  $effect(() => {
    const sel = seleccion;
    const cantidad = mensajes.length;
    const ultimo = mensajes.at(-1);
    const err = error;

    if (sel !== prevSeleccion) {
      prevSeleccion = sel;
      prevCantidad = cantidad;
      prevError = err;
      pegado = true;
      sinLeer = 0;
      alturaEspaciador = 0;
      void tick().then(() => {
        if (zona) desplazarA(zona.scrollHeight, false);
      });
      return;
    }

    if (cantidad > prevCantidad && ultimo) {
      const diferencia = cantidad - prevCantidad;
      prevCantidad = cantidad;
      if (ultimo.rol === 'usuario') {
        pegado = true;
        sinLeer = 0;
        void tick().then(() => subirTurnoAlTope(ultimo.id));
      } else {
        alturaEspaciador = 0;
        anuncio = ultimo.texto;
        if (pegado) {
          void tick().then(() => {
            if (zona) desplazarA(zona.scrollHeight, false);
          });
        } else {
          sinLeer += diferencia;
        }
      }
    } else if (cantidad !== prevCantidad) {
      prevCantidad = cantidad;
      alturaEspaciador = 0;
    }

    if (err && err !== prevError) {
      alturaEspaciador = 0;
      if (pegado) {
        void tick().then(() => {
          if (zona) desplazarA(zona.scrollHeight, false);
        });
      } else {
        sinLeer += 1;
      }
    }
    prevError = err;
  });
</script>

<div class="hilo" class:portada>
  <div
    class="zona-hilo"
    bind:this={zona}
    onscroll={actualizarEstadoScroll}
  >
    {@render encabezado?.()}
    {#key seleccion}
      <div class="transcripcion" role="log" aria-label="Mensajes" aria-live="off">
        {#each mensajes as m, indice (m.id)}
          {@const esUltimoAsistente = indice === indiceUltimoAsistente}
          {@const partes = m.rol === 'asistente'
            ? construirPartesMensaje(
                m.texto,
                esUltimoAsistente ? accionesPropuesta : [],
                contexto,
                estadoPropuesta,
              )
            : []}
          <MensajeHilo
            mensaje={m}
            {esUltimoAsistente}
            esNuevo={m.id === nuevoId}
            {partes}
            mostrarAprobacion={esUltimoAsistente && mostrarAprobacion}
            aplicando={estadoPropuesta.aplicando}
            mostrarOrbe={esUltimoAsistente && !ocupado}
            {orbe}
            {alAplicar}
            {alDescartar}
            {alReintentar}
            deshabilitarReintentar={deshabilitarAcciones || !hayProveedor}
            alRegistrarNodo={nodo => registrarNodo(m.id, nodo)}
          />
        {:else}
          {@render vacio?.()}
        {/each}

        <IndicadorPensando activo={ocupado} {validandoSesion} {orbe} />

        {#if error}
          <ErrorMensaje
            {error}
            {hayProveedor}
            {puedeReintentar}
            deshabilitado={deshabilitarAcciones}
            {alReintentar}
            {alComprobarSesion}
            {cuentas}
            {alElegirCuenta}
          />
        {/if}
      </div>
    {/key}

    {@render complemento?.()}

    {#if alturaEspaciador > 0}
      <div class="espaciador" aria-hidden="true" style:height="{alturaEspaciador}px"></div>
    {/if}
  </div>

  <BajarAlFinal visible={mostrarBajar} {sinLeer} alBajar={() => bajarAlFinal(true)} />

  <div class="sr-only" aria-live="polite" aria-atomic="true">{anuncio}</div>
</div>

<style>
  .hilo {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .hilo.portada {
    flex: none;
  }

  .zona-hilo {
    flex: 1;
    min-height: 0;
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
    padding: 24px 24px 28px;
  }

  .hilo.portada .zona-hilo {
    flex: none;
    overflow: visible;
    padding-block: 0 12px;
    scrollbar-gutter: auto;
  }

  .transcripcion {
    display: flex;
    flex-direction: column;
    gap: 28px;
    width: 100%;
    max-width: 72ch;
    margin-inline: auto;
  }

  .espaciador {
    flex: none;
    pointer-events: none;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
