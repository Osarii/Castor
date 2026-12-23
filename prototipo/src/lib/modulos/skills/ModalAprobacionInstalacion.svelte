<script lang="ts">
  import { untrack } from 'svelte';
  import { alternarMovimiento, caja } from '$lib/ui/movimiento';
  import { modalNativo } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import {
    formatearBytes,
    insigniaSeguridad,
    nombreTipoSingular,
    textoAutor,
    textoLicencia,
  } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    claseEstadoCambio,
    etiquetaEstadoCambio,
    formatearCommitCorto,
    formatearShaCorto,
    progresoRevisionArchivos,
    puedeAprobarPropuesta,
    type ElementoInstalado,
    type PropuestaInstalacion,
  } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';

  let {
    propuesta,
    alAprobar,
    alCancelar,
    alError,
  }: {
    propuesta: PropuestaInstalacion;
    alAprobar: (instalado: ElementoInstalado) => void;
    alCancelar: () => void;
    alError?: (id: string, mensaje: string) => void;
  } = $props();

  let rutaActiva = $state('');
  let revisados = $state<string[]>([]);
  let aceptoPrecaucion = $state(false);
  let aprobando = $state(false);
  let error = $state('');

  $effect(() => {
    const idPropuesta = propuesta.propuestaId;
    const primera = propuesta.archivos[0]?.rutaRelativa ?? '';
    untrack(() => {
      if (!idPropuesta) return;
      rutaActiva = primera;
      revisados = primera ? [primera] : [];
      aceptoPrecaucion = false;
      aprobando = false;
      error = '';
    });
  });

  function seleccionarArchivo(rutaRelativa: string) {
    rutaActiva = rutaRelativa;
    if (!revisados.includes(rutaRelativa)) {
      revisados = [...revisados, rutaRelativa];
    }
  }

  function irAlSiguientePendiente() {
    if (progreso.siguientePendiente) {
      seleccionarArchivo(progreso.siguientePendiente);
    }
  }

  async function cancelar() {
    if (aprobando) return;
    try {
      await servicioInstalacion().descartarPropuesta(propuesta.propuestaId);
    } catch {
      /* Descartar en disco es mejor esfuerzo; la propuesta también expira sola. */
    }
    alCancelar();
  }

  function alCancelarDialogo(evento: Event) {
    evento.preventDefault();
    void cancelar();
  }

  async function aprobar() {
    if (aprobando || !estadoAprobacion.ok) return;
    aprobando = true;
    error = '';
    try {
      const instalado = await servicioInstalacion().aprobarInstalacion({
        proyectoId: propuesta.proyectoId,
        propuestaId: propuesta.propuestaId,
        commitSha: propuesta.commitSha,
        sha256Total: propuesta.sha256Total,
        archivosRevisados: revisados,
        aceptoPrecaucion,
        aprobado: true,
      });
      alAprobar(instalado);
    } catch (e) {
      error = limpiarErrorBiblioteca(e, 'No se pudo completar la instalación.');
      aprobando = false;
      if (alError) {
        alError(propuesta.elementoId, error);
        await cancelar();
      }
    }
  }

  const seguridad = $derived(insigniaSeguridad(propuesta.skillspector));
  const progreso = $derived(progresoRevisionArchivos(propuesta, revisados));
  const estadoAprobacion = $derived(puedeAprobarPropuesta(propuesta, revisados, aceptoPrecaucion));
  const archivoActual = $derived(
    propuesta.archivos.find(a => a.rutaRelativa === rutaActiva) ?? propuesta.archivos[0] ?? null,
  );
  const sinLicencia = $derived(!(propuesta.license?.trim()));
</script>

<dialog
  class="modal-quimera"
  use:modalNativo transition:alternarMovimiento|global={caja}
  aria-modal="true"
  aria-labelledby="titulo-aprobacion-l3"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape') { e.preventDefault(); void cancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <p class="contexto">
        {nombreTipoSingular(propuesta.tipo)} · {propuesta.category}
        · <span class:alerta={seguridad.bloqueado || seguridad.clase === 'necesita'}>{seguridad.etiqueta}</span>
        {#if propuesta.esActualizacion} · Actualización{/if}
      </p>
      <h3 id="titulo-aprobacion-l3">
        {propuesta.esActualizacion ? 'Revisar actualización' : 'Revisar antes de instalar'}: {propuesta.name}
      </h3>
      <p class="nota">
        Destino: <strong>{propuesta.proyectoNombre ?? propuesta.proyectoId}</strong>.
        {NOTA_ALMACENAMIENTO_QUIMERA}
      </p>
    </div>
    <BotonPagina variante="discreto" tamano="fila" disabled={aprobando} onclick={cancelar} aria-label="Cancelar y cerrar revisión">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  <div class="contenido">
    {#if propuesta.esActualizacion && !propuesta.hayCambios}
      <div class="aviso-estado exito" role="status">
        <Icono nombre="hecho" tamano={16} />
        <div class="tx">
          <strong>Ya tienes esta versión instalada</strong>
          <span>El commit y la huella SHA-256 coinciden con tu copia local. Puedes cerrar sin hacer cambios.</span>
        </div>
      </div>
    {:else if propuesta.esActualizacion}
      <section class="bloque-dato" aria-label="Resumen de actualización">
        <strong>Actualizar requiere aprobar de nuevo todos los archivos</strong>
        <p class="comparacion mono">
          Commit: {formatearCommitCorto(propuesta.commitAnterior)} → {formatearCommitCorto(propuesta.commitSha)} ·
          SHA-256: {formatearShaCorto(propuesta.sha256Anterior)} → {formatearShaCorto(propuesta.sha256Total)}
        </p>
        {#if propuesta.archivosEliminados.length > 0}
          <p class="nota alerta">
            Se eliminarán {propuesta.archivosEliminados.length} archivos anteriores:
            <span class="mono">{propuesta.archivosEliminados.join(', ')}</span>
          </p>
        {/if}
      </section>
    {/if}

    {#if propuesta.requiereConfirmarPrecaucion}
      <section class="aviso-estado precaucion" role="status" aria-label="Aviso de precaución">
        <Icono nombre="alerta" tamano={16} />
        <div class="tx">
          <strong>Aviso de precaución (CAUTION · Skillspector)</strong>
          <span>
            Revisión de terceros ({propuesta.skillspector?.issueCount ?? 0} hallazgos{propuesta.skillspector?.score !== null && propuesta.skillspector?.score !== undefined ? `, puntuación ${propuesta.skillspector.score}/100` : ''}).
            Lee todos los archivos con cuidado antes de aprobar.
          </span>
          <label class="casilla-caution">
            <input type="checkbox" bind:checked={aceptoPrecaucion} disabled={aprobando} />
            <span>Entiendo el aviso CAUTION y revisé el contenido completo de los archivos.</span>
          </label>
        </div>
      </section>
    {/if}

    <dl class="ficha" aria-label="Metadatos e integridad">
      <div><dt>Licencia</dt><dd class:alerta={sinLicencia}>{sinLicencia ? 'Sin dato en el catálogo' : textoLicencia(propuesta.license)}</dd></div>
      <div><dt>Autor</dt><dd>{textoAutor(propuesta.author)}</dd></div>
      <div><dt>Repositorio fuente</dt><dd class="mono">{propuesta.fuenteRepo} (MIT)</dd></div>
      <div><dt>Commit fijado</dt><dd class="mono" title={propuesta.commitSha}>{formatearCommitCorto(propuesta.commitSha)}{propuesta.commitFecha ? ` · ${propuesta.commitFecha.slice(0, 10)}` : ''}</dd></div>
      <div><dt>Huella SHA-256</dt><dd class="mono" title={propuesta.sha256Total}>{formatearShaCorto(propuesta.sha256Total)}</dd></div>
      <div><dt>Tamaño (solo texto)</dt><dd class="mono">{propuesta.archivos.length} {propuesta.archivos.length === 1 ? 'archivo' : 'archivos'} · {formatearBytes(propuesta.bytesTotales)}</dd></div>
    </dl>

    <section class="visor-seccion" aria-label="Revisión obligatoria de archivos">
      <div class="visor-cabecera">
        <div class="visor-titulo">
          <h4>
            Archivos a instalar
            <span class="progreso" class:completo={progreso.completo}>
              {progreso.revisados}/{progreso.total} revisados
            </span>
          </h4>
          <p class="nota">Debes revisar todos los archivos de texto antes de poder aprobar.</p>
        </div>
        {#if !progreso.completo && progreso.siguientePendiente}
          <BotonPagina variante="suave" tamano="fila" onclick={irAlSiguientePendiente}>
            Siguiente pendiente
          </BotonPagina>
        {/if}
      </div>

      <div class="visor-grid">
        <ul class="lista-archivos" aria-label="Lista de archivos de la propuesta">
          {#each propuesta.archivos as arch (arch.rutaRelativa)}
            {@const visto = revisados.includes(arch.rutaRelativa)}
            <li>
              <button
                type="button"
                class="item-archivo"
                class:activo={archivoActual?.rutaRelativa === arch.rutaRelativa}
                aria-current={archivoActual?.rutaRelativa === arch.rutaRelativa ? 'true' : undefined}
                onclick={() => seleccionarArchivo(arch.rutaRelativa)}
              >
                <span class="item-top">
                  <span class="mono ruta">{arch.rutaRelativa}</span>
                  <span class="estado-visto" class:visto>{visto ? 'Visto' : 'Pendiente'}</span>
                </span>
                <span class="item-meta mono">
                  <span>{formatearBytes(arch.bytes)}</span>
                  <span title={arch.sha256}>{formatearShaCorto(arch.sha256)}</span>
                  {#if propuesta.esActualizacion}
                    <span class={claseEstadoCambio(arch.estadoCambio)}>{etiquetaEstadoCambio(arch.estadoCambio)}</span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>

        {#if archivoActual}
          <div class="marco-codigo">
            <p class="codigo-meta mono">
              {archivoActual.rutaRelativa} · {formatearBytes(archivoActual.bytes)} · <span title={archivoActual.sha256}>sha256:{formatearShaCorto(archivoActual.sha256)}</span>
            </p>
            <pre class="codigo"><code>{archivoActual.contenido}</code></pre>
          </div>
        {/if}
      </div>
    </section>

    {#if error}
      <div class="aviso-estado error" role="alert">
        <Icono nombre="alerta" tamano={16} />
        <div class="tx">
          <strong>No se pudo aprobar</strong>
          <span>{error}</span>
        </div>
      </div>
    {/if}
  </div>

  <footer class="pie">
    <p class="nota" aria-live="polite">
      {#if !estadoAprobacion.ok}
        {estadoAprobacion.motivo}
      {:else}
        Todos los archivos revisados. Al aprobar se copiarán solo estos archivos de texto a Quimera.
      {/if}
    </p>
    <div class="acciones-pie">
      <BotonPagina variante="discreto" tamano="fila" disabled={aprobando} onclick={cancelar}>
        {propuesta.esActualizacion && !propuesta.hayCambios ? 'Cerrar' : 'Cancelar'}
      </BotonPagina>
      <BotonPagina
        variante="lleno"
        tamano="fila"
        disabled={!estadoAprobacion.ok || aprobando}
        ocupado={aprobando}
        textoOcupado="Guardando…"
        onclick={aprobar}
      >
        {#if propuesta.esActualizacion && !propuesta.hayCambios}
          Reconfirmar copia
        {:else if propuesta.esActualizacion}
          Aprobar actualización
        {:else}
          Aprobar e instalar
        {/if}
      </BotonPagina>
    </div>
  </footer>
</dialog>

<style>
  .modal-quimera { width: min(64rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0; border: 0; border-radius: 16px; background: var(--hoy-fondo); color: var(--txt); font: 14px/1.4 var(--sans); display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden; box-shadow: 0 20px 60px color-mix(in srgb, var(--bg) 55%, transparent); }
  .modal-quimera::backdrop { background: color-mix(in srgb, var(--bg) 70%, transparent); }
  .cabecera { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 12px 16px; padding: 20px 24px 16px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .titulos { display: grid; gap: 4px; min-width: 0; flex: 1; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); }
  h3 { margin: 0; font: 700 clamp(24px, 3vw, 32px)/1.06 var(--titulo); letter-spacing: -0.02em; color: var(--hoy-titulo); overflow-wrap: anywhere; }
  h4 { margin: 0; display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; font: 600 15px var(--sans); color: var(--txt); }
  .progreso { font-size: 13px; font-variant-numeric: tabular-nums; color: var(--hoy-rojo-texto); }
  .progreso.completo { color: var(--hoy-verde); }
  .contenido { overflow: auto; overscroll-behavior: contain; padding: 18px 24px; display: grid; gap: 16px; align-content: start; }
  .bloque-dato, .ficha, .marco-codigo { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); }
  .comparacion, .nota, .codigo-meta { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .alerta { color: var(--hoy-rojo-texto); font-weight: 500; }
  .aviso-estado { display: flex; align-items: flex-start; gap: 10px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 13px; }
  .aviso-estado.precaucion > :global(.ic), .aviso-estado.error > :global(.ic), .aviso-estado.precaucion strong, .aviso-estado.error strong { color: var(--hoy-rojo-texto); }
  .aviso-estado.exito :global(.ic) { color: var(--hoy-verde); }
  .aviso-estado .tx { display: grid; gap: 4px; flex: 1; min-width: 0; }
  .aviso-estado span { color: var(--txt2); line-height: 1.45; }
  .casilla-caution { display: flex; align-items: flex-start; gap: 8px; margin-top: 6px; color: var(--txt); font-weight: 600; }
  .casilla-caution span { color: var(--txt); }
  .ficha { grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr)); gap: 10px 16px; margin: 0; }
  .ficha > div { display: grid; gap: 2px; }
  dt { font-size: 13px; color: var(--txt3); }
  dd { margin: 0; font-size: 14px; font-weight: 600; color: var(--txt); overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .visor-seccion { display: grid; gap: 10px; min-width: 0; }
  .visor-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; }
  .visor-titulo { display: grid; gap: 2px; }
  .visor-grid { display: grid; grid-template-columns: minmax(13rem, 18rem) minmax(0, 1fr); gap: 12px; min-width: 0; align-items: start; }
  .lista-archivos { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; max-height: 22rem; overflow: auto; }
  .item-archivo { display: grid; gap: 4px; width: 100%; padding: 8px 10px; border: 0; border-radius: 10px; background: transparent; color: var(--txt); text-align: start; }
  .item-archivo:hover, .item-archivo.activo { background: var(--hoy-fila); }
  .item-archivo:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .item-top, .item-meta { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 4px 8px; }
  .ruta { font-size: 13px; overflow-wrap: anywhere; }
  .item-meta { font-size: 13px; color: var(--txt3); }
  .estado-visto { font-size: 13px; color: var(--hoy-rojo-texto); font-weight: 500; }
  .estado-visto.visto { color: var(--hoy-verde); }
  .codigo { margin: 0; max-height: 22rem; overflow: auto; color: var(--txt); font: 400 13px/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 14px 24px; background: var(--hoy-fila); border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .pie .nota { flex: 1 1 18rem; }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 8px; }
  @media (max-width: 820px) { .modal-quimera { width: calc(100vw - 1rem); max-height: calc(100dvh - 1rem); }
  .visor-grid { grid-template-columns: minmax(0, 1fr); }
  .lista-archivos { max-height: 11rem; }
  }
</style>
