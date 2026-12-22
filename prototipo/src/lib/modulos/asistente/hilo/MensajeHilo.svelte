<script lang="ts">
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';
  import { aparecer } from '$lib/ui/movimiento';
  import type { MensajeBot } from '../conversacionModelo';
  import AccionesMensaje from './AccionesMensaje.svelte';
  import PartesMensaje from './PartesMensaje.svelte';
  import type { ParteMensaje } from './partesModelo';

  let {
    mensaje,
    esUltimoAsistente = false,
    esNuevo = false,
    partes = [],
    mostrarAprobacion = false,
    aplicando = false,
    mostrarOrbe = false,
    orbe = 'listo',
    alAplicar,
    alDescartar,
    alReintentar,
    deshabilitarReintentar = false,
    alRegistrarNodo,
  }: {
    mensaje: MensajeBot;
    esUltimoAsistente?: boolean;
    esNuevo?: boolean;
    partes?: readonly ParteMensaje[];
    mostrarAprobacion?: boolean;
    aplicando?: boolean;
    mostrarOrbe?: boolean;
    orbe?: EstadoOrbe;
    alAplicar?: () => void;
    alDescartar?: () => void;
    alReintentar?: () => void;
    deshabilitarReintentar?: boolean;
    alRegistrarNodo?: (nodo: HTMLElement | null) => void;
  } = $props();

  const formatoHora = new Intl.DateTimeFormat('es-CR', { timeStyle: 'short' });
  const formatoCompleto = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });

  const horaCorta = $derived(formatoHora.format(mensaje.fecha));
  const fechaCompleta = $derived(formatoCompleto.format(mensaje.fecha));
  const iso = $derived(new Date(mensaje.fecha).toISOString());

  function animarEntrada(nodo: HTMLElement) {
    alRegistrarNodo?.(nodo);
    const animacion = esNuevo
      ? aparecer(nodo, { vars: { opacidad: 0, y: 4 }, dur: 0.14, fundirReducido: true })
      : undefined;
    return {
      destroy() {
        animacion?.destroy();
        alRegistrarNodo?.(null);
      },
    };
  }
</script>

<article
  class="mensaje-hilo"
  class:usuario={mensaje.rol === 'usuario'}
  class:asistente={mensaje.rol === 'asistente'}
  data-rol={mensaje.rol}
  title={fechaCompleta}
  use:animarEntrada
>
  {#if mensaje.rol === 'usuario'}
    <div class="pildora-usuario">
      <p class="texto-usuario">{mensaje.texto}</p>
    </div>
    <time class="marca-hora" datetime={iso} title={fechaCompleta}>{horaCorta}</time>
  {:else}
    <div class="fila-asistente">
      {#if mostrarOrbe}
        <span class="orbe-asistente" aria-hidden="true">
          <Orbe estado={orbe} tamano={22} decorativo fijo={!aplicando} />
        </span>
      {/if}
      <div class="cuerpo-asistente">
        <PartesMensaje
          {partes}
          {mostrarAprobacion}
          {aplicando}
          {alAplicar}
          {alDescartar}
        />
        <div class="pie-asistente">
          <AccionesMensaje
            texto={mensaje.texto}
            fija={esUltimoAsistente}
            alReintentar={esUltimoAsistente ? alReintentar : undefined}
            {deshabilitarReintentar}
          />
          <time class="marca-hora" datetime={iso} title={fechaCompleta}>{horaCorta}</time>
        </div>
      </div>
    </div>
  {/if}
</article>

<style>
  .mensaje-hilo {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .mensaje-hilo.usuario {
    align-items: flex-end;
    align-self: flex-end;
    max-width: 78%;
  }

  .mensaje-hilo.asistente {
    align-items: flex-start;
    align-self: flex-start;
    width: 100%;
    max-width: min(100%, 72ch);
  }

  .pildora-usuario {
    padding: 10px 16px;
    border-radius: 16px 16px 4px 16px;
    background: var(--hoy-fila);
    color: var(--hoy-titulo);
    min-width: 0;
  }

  .texto-usuario {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 15.5px;
    line-height: 1.55;
    -webkit-user-select: text;
    user-select: text;
  }

  .fila-asistente {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    width: 100%;
    min-width: 0;
  }

  .orbe-asistente {
    flex: none;
    margin-top: 3px;
    display: inline-flex;
  }

  .cuerpo-asistente {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1;
    min-width: 0;
    font-size: 15.5px;
  }

  .pie-asistente {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 28px;
  }

  .marca-hora {
    font-size: var(--f-etiqueta);
    font-variant-numeric: tabular-nums;
    color: var(--txt3);
    opacity: 0;
    -webkit-user-select: none;
    user-select: none;
  }

  .mensaje-hilo:hover .marca-hora,
  .mensaje-hilo:focus-within .marca-hora {
    opacity: 1;
  }
</style>
