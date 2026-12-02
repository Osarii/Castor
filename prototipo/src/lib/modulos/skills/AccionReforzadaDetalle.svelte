<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { DetalleElemento } from './catalogoModelo';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    formatearCommitCorto,
    formatearShaCorto,
  } from './instalacionModelo';
  import {
    NOTA_APROBACION_REFORZADA,
    esTipoReforzado,
    puedePrepararReforzado,
    type ContextoReforzadoUi,
  } from './reforzadoModelo';

  let {
    detalle,
    contextoReforzado,
  }: {
    detalle: DetalleElemento;
    contextoReforzado?: ContextoReforzadoUi;
  } = $props();

  const elegibilidad = $derived(puedePrepararReforzado(detalle.tipo, detalle.skillspector));
  const instalado = $derived(contextoReforzado?.reforzadosPorId[detalle.id] ?? null);
  const proyecto = $derived(contextoReforzado?.proyecto ?? null);
  const preparandoEste = $derived(contextoReforzado?.preparandoId === detalle.id);
  const preparandoAlguno = $derived(
    contextoReforzado?.preparandoId !== null && contextoReforzado?.preparandoId !== undefined,
  );
</script>

{#if esTipoReforzado(detalle.tipo)}
  <section class="bloque accion-reforzada" aria-label="Aprobación reforzada por proyecto">
    {#if elegibilidad.bloqueado}
      <div class="banda" role="status">
        <Icono nombre="candado" />
        <div class="tx">
          <strong>Instalación bloqueada (DO_NOT_INSTALL)</strong>
          <span>Skillspector marcó este elemento como no seguro. Quimera impide instalarlo o activarlo.</span>
        </div>
      </div>
    {:else if !contextoReforzado || !proyecto}
      <div class="caja-estado">
        <div class="linea-titulo">
          <Icono nombre="escudo" />
          <strong>Aprobación reforzada por proyecto</strong>
        </div>
        <p class="nota">
          Crea o selecciona un proyecto para inspeccionar qué ejecuta y a qué se conecta este
          {detalle.tipo === 'mcps' ? 'servidor MCP' : 'plugin'}. {NOTA_APROBACION_REFORZADA}
        </p>
        <p class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</p>
      </div>
    {:else if instalado}
      <div class="caja-estado" class:activo={instalado.activo}>
        <div class="linea-titulo">
          <Icono nombre={instalado.activo ? 'escudo' : 'candado'} />
          <strong>En {proyecto.nombre}</strong>
          <span class={`pil ${instalado.activo ? 'trabajando' : 'necesita'}`}>
            {instalado.activo ? 'Activo (Claude aislado)' : 'Apagado por defecto'}
          </span>
        </div>
        <p class="nota mono">
          Commit {formatearCommitCorto(instalado.commitSha)} · sha256:{formatearShaCorto(instalado.sha256Total)}
        </p>
        {#if !instalado.analisis.tieneContenidoActivable}
          <p class="nota aviso">
            {instalado.analisis.motivoNoActivable ?? 'No contiene servidores MCP ni guías seguras activables.'}
          </p>
        {/if}
        <div class="acciones">
          {#if instalado.activo}
            <button
              type="button"
              class="b chico peligro"
              disabled={preparandoAlguno}
              onclick={() => contextoReforzado.alDesactivar(instalado.id)}
            >
              <Icono nombre="candado" />
              Desactivar
            </button>
          {:else if instalado.analisis.tieneContenidoActivable}
            <button
              type="button"
              class="b chico primario"
              disabled={preparandoAlguno}
              onclick={() => contextoReforzado.alSolicitarActivacion(instalado)}
            >
              <Icono nombre="escudo" />
              Activar (2.ª confirmación)
            </button>
          {/if}
          <button
            type="button"
            class="b chico"
            disabled={preparandoAlguno}
            onclick={() => contextoReforzado.alSolicitarRevision(detalle.id, true)}
          >
            <Icono nombre="girando" clase={preparandoEste ? 'gira' : ''} />
            {preparandoEste ? 'Comprobando…' : 'Buscar actualización'}
          </button>
          <button
            type="button"
            class="b chico"
            onclick={() => contextoReforzado.alVerReforzado(detalle.id)}
          >
            <Icono nombre="ojo" />
            Ver en MCPs y plugins
          </button>
        </div>
      </div>
    {:else}
      <div class="caja-estado">
        <div class="linea-titulo">
          <Icono nombre="escudo" />
          <strong>Aprobación reforzada en {proyecto.nombre}</strong>
          {#if elegibilidad.requierePrecaucion}
            <span class="pil necesita">Precaución</span>
          {/if}
        </div>
        <p class="nota">
          Antes de guardar verás qué ejecuta, a qué se conecta y todos sus archivos fijados por
          commit y SHA-256. {NOTA_APROBACION_REFORZADA}
        </p>
        <div class="acciones">
          <button
            type="button"
            class="b chico primario"
            disabled={preparandoAlguno}
            onclick={() => contextoReforzado.alSolicitarRevision(detalle.id, false)}
          >
            <Icono nombre={preparandoEste ? 'girando' : 'escudo'} clase={preparandoEste ? 'gira' : ''} />
            {#if preparandoEste}
              Analizando archivos…
            {:else if elegibilidad.requierePrecaucion}
              Revisar con aprobación reforzada (aviso)
            {:else}
              Revisar con aprobación reforzada
            {/if}
          </button>
        </div>
      </div>
    {/if}
  </section>
{/if}

<style>
  .accion-reforzada { display: grid; gap: 0.5rem; padding-top: 0.75rem; border-top: 1px solid var(--linea); min-width: 0; }
  .caja-estado { display: grid; gap: 0.5rem; padding: 0.75rem 0.85rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); }
  .caja-estado.activo { border-color: color-mix(in srgb, var(--ok) 45%, var(--linea)); background: var(--okf); }
  .linea-titulo { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; font-size: var(--f-base); color: var(--txt); }
  .linea-titulo :global(.ic) { color: var(--pri-t); flex: none; }
  .caja-estado.activo .linea-titulo :global(.ic) { color: var(--ok); }
  .acciones { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  p { margin: 0; }
  .nota { font-size: var(--f-sec); color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .nota.aviso { color: var(--atn); }
</style>
