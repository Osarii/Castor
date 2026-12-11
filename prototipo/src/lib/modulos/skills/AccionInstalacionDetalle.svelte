<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { DetalleElemento } from './catalogoModelo';
  import { estadoTamanoInstalacion } from './instalacionLimitesModelo';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    esTipoInstalable,
    formatearCommitCorto,
    formatearShaCorto,
    puedeInstalarElemento,
    type ContextoInstalacionUi,
  } from './instalacionModelo';

  let {
    detalle,
    contextoInstalacion,
  }: {
    detalle: DetalleElemento;
    contextoInstalacion?: ContextoInstalacionUi;
  } = $props();

  const elegibilidad = $derived(puedeInstalarElemento(detalle.tipo, detalle.skillspector));
  const tamano = $derived(estadoTamanoInstalacion({ archivosCantidad: detalle.archivos.length, bytesTotales: detalle.bytesTotales }));
  const instalado = $derived(contextoInstalacion?.instaladosPorId[detalle.id] ?? null);
  const proyecto = $derived(contextoInstalacion?.proyecto ?? null);
  const preparandoEste = $derived(contextoInstalacion?.preparandoId === detalle.id);
  const preparandoAlguno = $derived(contextoInstalacion?.preparandoId !== null && contextoInstalacion?.preparandoId !== undefined);
</script>

{#if esTipoInstalable(detalle.tipo)}
  <section class="bloque accion-instalacion" aria-label="Instalación por proyecto">
    {#if elegibilidad.bloqueado}
      <div class="banda" role="status">
        <Icono nombre="candado" />
        <div class="tx">
          <strong>Instalación bloqueada (DO_NOT_INSTALL)</strong>
          <span>Skillspector marcó este elemento como no seguro. Quimera impide instalarlo.</span>
        </div>
      </div>
    {:else if !contextoInstalacion || !proyecto}
      <div class="caja-estado">
        <div class="linea-titulo">
          <Icono nombre="maletin" />
          <strong>Instalación por proyecto</strong>
        </div>
        <p class="nota">
          Crea o selecciona un proyecto para revisar todos los archivos e instalar este elemento.
        </p>
        <p class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</p>
      </div>
    {:else if instalado}
      <div class="caja-estado instalado">
        <div class="linea-titulo">
          <Icono nombre="hecho" />
          <strong>Instalado en {proyecto.nombre}</strong>
          <span class="pil trabajando">Activo</span>
        </div>
        <p class="nota mono">
          Commit {formatearCommitCorto(instalado.commitSha)} · sha256:{formatearShaCorto(instalado.sha256Total)}
        </p>
        <div class="acciones">
          <button
            type="button"
            class="b chico primario"
            disabled={preparandoAlguno || tamano.deshabilitado}
            title={tamano.motivo}
            onclick={() => contextoInstalacion.alSolicitarInstalacion(detalle.id, true)}
          >
            <Icono nombre="girando" clase={preparandoEste ? 'gira' : ''} />
            {preparandoEste ? 'Comprobando…' : 'Buscar actualización'}
          </button>
          <button
            type="button"
            class="b chico"
            onclick={() => contextoInstalacion.alVerInstalado(detalle.id)}
          >
            <Icono nombre="ojo" />
            Ver en Mis instalados
          </button>
        </div>
      </div>
    {:else}
      <div class="caja-estado">
        <div class="linea-titulo">
          <Icono nombre="descargar" />
          <strong>Instalar en {proyecto.nombre}</strong>
          {#if elegibilidad.requierePrecaucion}
            <span class="pil necesita">Precaución</span>
          {/if}
        </div>
        <p class="nota">
          Verás todos los archivos fijados a commit y huella SHA-256 antes de aprobar.
          {NOTA_ALMACENAMIENTO_QUIMERA}
        </p>
        <div class="acciones">
          <button
            type="button"
            class="b chico primario"
            disabled={preparandoAlguno || tamano.deshabilitado}
            title={tamano.motivo}
            onclick={() => contextoInstalacion.alSolicitarInstalacion(detalle.id, false)}
          >
            <Icono nombre={preparandoEste ? 'girando' : 'descargar'} clase={preparandoEste ? 'gira' : ''} />
            {#if preparandoEste}
              Preparando revisión…
            {:else if elegibilidad.requierePrecaucion}
              Revisar e instalar (con aviso)
            {:else}
              Revisar e instalar
            {/if}
          </button>
        </div>
      </div>
    {/if}
    {#if tamano.deshabilitado}
      <p class="nota" role="status">{tamano.etiqueta}</p>
    {/if}
  </section>
{/if}

<style>
  .accion-instalacion {
    display: grid;
    gap: 0.5rem;
    padding-top: 0.75rem;
    border-top: 1px solid var(--linea);
    min-width: 0;
  }
  .caja-estado {
    display: grid;
    gap: 0.5rem;
    padding: 0.75rem 0.85rem;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--campo);
  }
  .caja-estado.instalado {
    border-color: color-mix(in srgb, var(--ok) 45%, var(--linea));
    background: var(--okf);
  }
  .linea-titulo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.45rem;
    font-size: var(--f-base);
    color: var(--txt);
  }
  .linea-titulo :global(.ic) {
    color: var(--pri-t);
    flex: none;
  }
  .caja-estado.instalado .linea-titulo :global(.ic) {
    color: var(--ok);
  }
  .acciones {
    display: flex;
    flex-wrap: wrap;
    gap: 0.45rem;
  }
  p { margin: 0; }
  .nota {
    font-size: var(--f-sec);
    color: var(--txt2);
    line-height: 1.45;
    overflow-wrap: anywhere;
  }
</style>
