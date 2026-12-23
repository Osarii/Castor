<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
  <section class="accion-instalacion" aria-label="Instalación">
    {#if elegibilidad.bloqueado}
      <div class="aviso-bloqueado" role="status">
        <Icono nombre="candado" tamano={16} />
        <div class="tx">
          <strong>Instalación bloqueada (DO_NOT_INSTALL)</strong>
          <span>Skillspector marcó este elemento como no seguro. Quimera impide instalarlo.</span>
        </div>
      </div>
    {:else if !contextoInstalacion || !proyecto}
      <div class="estado-accion">
        <strong>Instalación por proyecto</strong>
        <p class="nota">Crea o selecciona un proyecto para revisar todos los archivos e instalar este elemento.</p>
        <p class="nota">{NOTA_ALMACENAMIENTO_QUIMERA}</p>
      </div>
    {:else if instalado}
      <div class="estado-accion">
        <p class="linea-estado">
          <strong>Instalado en {proyecto.nombre}</strong>
          <span class="estado-ok">Activo</span>
        </p>
        <div class="acciones">
          <BotonPagina
            variante="lleno"
            tamano="fila"
            disabled={preparandoAlguno || tamano.deshabilitado}
            ocupado={preparandoEste}
            textoOcupado="Comprobando…"
            title={tamano.motivo}
            onclick={() => contextoInstalacion.alSolicitarInstalacion(detalle.id, true)}
          >
            Buscar actualización
          </BotonPagina>
          <BotonPagina variante="suave" tamano="fila" onclick={() => contextoInstalacion.alVerInstalado(detalle.id)}>
            Ver en Mis instalados
          </BotonPagina>
        </div>
        <p class="nota mono">
          Commit {formatearCommitCorto(instalado.commitSha)} · sha256:{formatearShaCorto(instalado.sha256Total)}
        </p>
      </div>
    {:else}
      <div class="estado-accion">
        <div class="acciones">
          <BotonPagina
            variante="lleno"
            tamano="portada"
            disabled={preparandoAlguno || tamano.deshabilitado}
            ocupado={preparandoEste}
            textoOcupado="Preparando revisión…"
            title={tamano.motivo}
            onclick={() => contextoInstalacion.alSolicitarInstalacion(detalle.id, false)}
          >
            {elegibilidad.requierePrecaucion ? 'Revisar e instalar (con aviso)' : 'Revisar e instalar'}
          </BotonPagina>
        </div>
        <p class="nota">
          {#if elegibilidad.requierePrecaucion}<span class="precaucion">Precaución · </span>{/if}
          Instalar en <strong>{proyecto.nombre}</strong>. Verás todos los archivos fijados a commit y huella SHA-256 antes de aprobar.
          {NOTA_ALMACENAMIENTO_QUIMERA}
        </p>
      </div>
    {/if}
    {#if tamano.deshabilitado}
      <p class="nota" role="status">{tamano.etiqueta}</p>
    {/if}
  </section>
{/if}

<style>
  .accion-instalacion { display: grid; gap: 8px; min-width: 0; }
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
