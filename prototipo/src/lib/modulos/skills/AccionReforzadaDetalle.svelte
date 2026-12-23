<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
  <section class="accion-reforzada" aria-label="Aprobación reforzada por proyecto">
    {#if elegibilidad.bloqueado}
      <div class="aviso-bloqueado" role="status">
        <Icono nombre="candado" tamano={16} />
        <div class="tx">
          <strong>Instalación bloqueada (DO_NOT_INSTALL)</strong>
          <span>Skillspector marcó este elemento como no seguro. Quimera impide instalarlo o activarlo.</span>
        </div>
      </div>
    {:else if !contextoReforzado || !proyecto}
      <div class="estado-accion">
        <strong>Aprobación reforzada por proyecto</strong>
        <p class="nota">
          Crea o selecciona un proyecto para inspeccionar qué ejecuta y a qué se conecta este
          {detalle.tipo === 'mcps' ? 'servidor MCP' : 'plugin'}. {NOTA_APROBACION_REFORZADA}
        </p>
        <p class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</p>
      </div>
    {:else if instalado}
      <div class="estado-accion">
        <p class="linea-estado">
          <strong>En {proyecto.nombre}</strong>
          <span class:estado-ok={instalado.activo} class:precaucion={!instalado.activo}>
            {instalado.activo ? 'Activo (Claude aislado)' : 'Apagado por defecto'}
          </span>
        </p>
        {#if !instalado.analisis.tieneContenidoActivable}
          <p class="nota precaucion">
            {instalado.analisis.motivoNoActivable ?? 'No contiene servidores MCP ni guías seguras activables.'}
          </p>
        {/if}
        <div class="acciones">
          {#if instalado.activo}
            <BotonPagina variante="suave" tamano="fila" disabled={preparandoAlguno} onclick={() => contextoReforzado.alDesactivar(instalado.id)}>
              Desactivar
            </BotonPagina>
          {:else if instalado.analisis.tieneContenidoActivable}
            <BotonPagina variante="lleno" tamano="fila" disabled={preparandoAlguno} onclick={() => contextoReforzado.alSolicitarActivacion(instalado)}>
              Activar (2.ª confirmación)
            </BotonPagina>
          {/if}
          <BotonPagina variante="suave" tamano="fila" disabled={preparandoAlguno} ocupado={preparandoEste} textoOcupado="Comprobando…" onclick={() => contextoReforzado.alSolicitarRevision(detalle.id, true)}>
            Buscar actualización
          </BotonPagina>
          <BotonPagina variante="discreto" tamano="fila" onclick={() => contextoReforzado.alVerReforzado(detalle.id)}>
            Ver en MCPs y plugins
          </BotonPagina>
        </div>
        <p class="nota mono">
          Commit {formatearCommitCorto(instalado.commitSha)} · sha256:{formatearShaCorto(instalado.sha256Total)}
        </p>
      </div>
    {:else}
      <div class="estado-accion">
        <div class="acciones">
          <BotonPagina variante="lleno" tamano="portada" disabled={preparandoAlguno} ocupado={preparandoEste} textoOcupado="Analizando archivos…" onclick={() => contextoReforzado.alSolicitarRevision(detalle.id, false)}>
            {elegibilidad.requierePrecaucion ? 'Revisar con aprobación reforzada (aviso)' : 'Revisar con aprobación reforzada'}
          </BotonPagina>
        </div>
        <p class="nota">
          {#if elegibilidad.requierePrecaucion}<span class="precaucion">Precaución · </span>{/if}
          Aprobación reforzada en <strong>{proyecto.nombre}</strong>. Antes de guardar verás qué ejecuta, a qué se conecta y todos sus archivos fijados por commit y SHA-256. {NOTA_APROBACION_REFORZADA}
        </p>
      </div>
    {/if}
  </section>
{/if}

<style>
  .accion-reforzada { display: grid; gap: 8px; min-width: 0; }
  .estado-accion { display: grid; gap: 8px; }
  .linea-estado { margin: 0; display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; font-size: 14px; }
  .estado-ok { color: var(--hoy-verde); font-weight: 600; font-size: 13px; }
  .precaucion { color: var(--hoy-rojo-texto); font-weight: 600; }
  .acciones { display: flex; flex-wrap: wrap; gap: 8px; }
  .nota { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .aviso-bloqueado { display: flex; align-items: flex-start; gap: 8px; padding: 10px 12px; border-radius: 10px; background: var(--hoy-fondo); color: var(--hoy-rojo-texto); font-size: 13px; }
  .aviso-bloqueado .tx { display: grid; gap: 2px; }
  .aviso-bloqueado span { color: var(--txt2); }
</style>
