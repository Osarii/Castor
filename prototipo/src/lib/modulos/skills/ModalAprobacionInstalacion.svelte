<script lang="ts">
  import { untrack } from 'svelte';
  import { modalNativo, suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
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
  }: {
    propuesta: PropuestaInstalacion;
    alAprobar: (instalado: ElementoInstalado) => void;
    alCancelar: () => void;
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
  class="modal-aprobacion tarjeta"
  use:modalNativo
  transition:suave|global
  aria-modal="true"
  aria-labelledby="titulo-aprobacion-l3"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape') { e.preventDefault(); void cancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <div class="etiquetas">
        <span class="pil hecha">{nombreTipoSingular(propuesta.tipo)}</span>
        <span class="pil hecha">{propuesta.category}</span>
        <span class={`pil ${seguridad.clase}`}>{seguridad.etiqueta}</span>
        {#if propuesta.esActualizacion}
          <span class="pil necesita">Actualización</span>
        {/if}
      </div>
      <h3 id="titulo-aprobacion-l3">
        {propuesta.esActualizacion ? 'Revisar actualización' : 'Revisar antes de instalar'}: {propuesta.name}
      </h3>
      <p class="nota">
        Proyecto destino: <strong>{propuesta.proyectoNombre ?? propuesta.proyectoId}</strong>.
        {NOTA_ALMACENAMIENTO_QUIMERA}
      </p>
    </div>
    <button
      type="button"
      class="b chico fantasma"
      disabled={aprobando}
      onclick={cancelar}
      aria-label="Cancelar y cerrar revisión"
    >
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  <div class="contenido">
    {#if propuesta.esActualizacion && !propuesta.hayCambios}
      <div class="banda aviso" role="status" transition:suave|global>
        <Icono nombre="hecho" />
        <div class="tx">
          <strong>Ya tienes esta versión instalada</strong>
          <span>El commit y la huella SHA-256 coinciden con tu copia local. Puedes cerrar sin hacer cambios.</span>
        </div>
      </div>
    {:else if propuesta.esActualizacion}
      <section class="bloque-cambios" aria-label="Resumen de actualización">
        <strong>Actualizar requiere aprobar de nuevo todos los archivos</strong>
        <div class="comparacion mono">
          <span>Commit: {formatearCommitCorto(propuesta.commitAnterior)} → {formatearCommitCorto(propuesta.commitSha)}</span>
          <span>SHA-256: {formatearShaCorto(propuesta.sha256Anterior)} → {formatearShaCorto(propuesta.sha256Total)}</span>
        </div>
        {#if propuesta.archivosEliminados.length > 0}
          <p class="nota aviso-texto">
            Se eliminarán {propuesta.archivosEliminados.length} archivos anteriores:
            <span class="mono">{propuesta.archivosEliminados.join(', ')}</span>
          </p>
        {/if}
      </section>
    {/if}

    {#if propuesta.requiereConfirmarPrecaucion}
      <section class="banda aviso bloque-caution" role="status" aria-label="Aviso de precaución">
        <Icono nombre="alerta" />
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
      <div>
        <dt>Licencia</dt>
        <dd class:aviso-texto={sinLicencia}>
          {sinLicencia ? 'Sin dato en el catálogo' : textoLicencia(propuesta.license)}
        </dd>
      </div>
      <div>
        <dt>Autor</dt>
        <dd>{textoAutor(propuesta.author)}</dd>
      </div>
      <div>
        <dt>Repositorio fuente</dt>
        <dd class="mono">{propuesta.fuenteRepo} (MIT)</dd>
      </div>
      <div>
        <dt>Commit fijado</dt>
        <dd class="mono" title={propuesta.commitSha}>
          {formatearCommitCorto(propuesta.commitSha)}{propuesta.commitFecha ? ` · ${propuesta.commitFecha.slice(0, 10)}` : ''}
        </dd>
      </div>
      <div>
        <dt>Huella SHA-256</dt>
        <dd class="mono" title={propuesta.sha256Total}>{formatearShaCorto(propuesta.sha256Total)}</dd>
      </div>
      <div>
        <dt>Tamaño (solo texto)</dt>
        <dd class="mono">{propuesta.archivos.length} {propuesta.archivos.length === 1 ? 'archivo' : 'archivos'} · {formatearBytes(propuesta.bytesTotales)}</dd>
      </div>
    </dl>

    <section class="visor-seccion" aria-label="Revisión obligatoria de archivos">
      <div class="visor-cabecera">
        <div>
          <h4>Archivos a instalar ({progreso.revisados}/{progreso.total} revisados)</h4>
          <p class="nota">Debes revisar todos los archivos de texto antes de poder aprobar.</p>
        </div>
        {#if !progreso.completo && progreso.siguientePendiente}
          <button type="button" class="b chico" onclick={irAlSiguientePendiente}>
            <Icono nombre="sig" />
            Siguiente pendiente
          </button>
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
                <div class="item-archivo-top">
                  <span class="mono ruta">{arch.rutaRelativa}</span>
                  <span class={`pil ${visto ? 'trabajando' : 'necesita'}`}>
                    {visto ? 'Visto' : 'Pendiente'}
                  </span>
                </div>
                <div class="item-archivo-meta mono">
                  <span>{formatearBytes(arch.bytes)}</span>
                  <span title={arch.sha256}>{formatearShaCorto(arch.sha256)}</span>
                  {#if propuesta.esActualizacion}
                    <span class={`pil ${claseEstadoCambio(arch.estadoCambio)}`}>
                      {etiquetaEstadoCambio(arch.estadoCambio)}
                    </span>
                  {/if}
                </div>
              </button>
            </li>
          {/each}
        </ul>

        {#if archivoActual}
          <div class="panel-codigo">
            <div class="codigo-meta mono">
              <span>{archivoActual.rutaRelativa}</span>
              <span>{formatearBytes(archivoActual.bytes)}</span>
              <span title={archivoActual.sha256}>sha256:{formatearShaCorto(archivoActual.sha256)}</span>
            </div>
            <pre class="codigo"><code>{archivoActual.contenido}</code></pre>
          </div>
        {/if}
      </div>
    </section>

    {#if error}
      <div class="banda" role="alert" transition:suave|global>
        <Icono nombre="alerta" />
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
        Todos los archivos revisados. Al aprobar se copiarán solo estos archivos de texto al proyecto.
      {/if}
    </p>
    <div class="acciones-pie">
      <button type="button" class="b" disabled={aprobando} onclick={cancelar}>
        {propuesta.esActualizacion && !propuesta.hayCambios ? 'Cerrar' : 'Cancelar'}
      </button>
      <button
        type="button"
        class="b primario"
        disabled={!estadoAprobacion.ok || aprobando}
        onclick={aprobar}
      >
        <Icono nombre={aprobando ? 'girando' : 'check'} clase={aprobando ? 'gira' : ''} />
        {#if aprobando}
          Guardando…
        {:else if propuesta.esActualizacion && !propuesta.hayCambios}
          Reconfirmar copia
        {:else if propuesta.esActualizacion}
          Aprobar actualización
        {:else}
          Aprobar e instalar
        {/if}
      </button>
    </div>
  </footer>
</dialog>

<style>
  .modal-aprobacion {
    width: min(64rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0;
    color: var(--txt); background: var(--panel); border: 1px solid var(--linea);
    border-radius: var(--r-dialogo); box-shadow: var(--sombra-panel);
    display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden;
  }
  .modal-aprobacion::backdrop { background: color-mix(in srgb, var(--bg) 72%, transparent); }
  .cabecera, .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem; padding: 1rem 1.25rem; background: var(--panel); }
  .cabecera { border-bottom: 1px solid var(--linea); align-items: start; }
  .pie { border-top: 1px solid var(--linea); }
  .titulos { display: grid; gap: 0.35rem; min-width: 0; flex: 1; }
  .etiquetas { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  h3, h4, p, dl, dd, ul { margin: 0; }
  h3 { font-size: var(--f-dialogo); overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .contenido { overflow: auto; padding: 1rem 1.25rem; display: grid; gap: 0.875rem; align-content: start; }
  .bloque-cambios { display: grid; gap: 0.4rem; padding: 0.75rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); }
  .comparacion { display: flex; flex-wrap: wrap; gap: 0.35rem 1rem; color: var(--txt2); }
  .bloque-caution { align-items: start; }
  .casilla-caution { display: flex; align-items: start; gap: 0.5rem; margin-top: 0.45rem; color: var(--txt); font-weight: 600; cursor: pointer; }
  .ficha { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr)); gap: 0.6rem 1rem; padding: 0.75rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); font-size: var(--f-sec); }
  dt { color: var(--txt3); }
  dd { color: var(--txt); font-weight: 600; overflow-wrap: anywhere; }
  .visor-seccion { display: grid; gap: 0.6rem; min-width: 0; }
  .visor-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; }
  .visor-grid { display: grid; grid-template-columns: minmax(13rem, 18rem) minmax(0, 1fr); gap: 0.75rem; min-width: 0; align-items: start; }
  .lista-archivos { display: grid; gap: 0.4rem; list-style: none; padding: 0; max-height: 22rem; overflow: auto; }
  .item-archivo { display: grid; gap: 0.3rem; width: 100%; padding: 0.6rem 0.7rem; text-align: left; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); color: var(--txt); }
  .item-archivo:hover { background: var(--hover); border-color: var(--linea2); }
  .item-archivo.activo { background: var(--sel); border-color: var(--pri); box-shadow: inset 3px 0 0 var(--pri); }
  .item-archivo-top, .item-archivo-meta { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
  .item-archivo-meta { font-size: var(--f-etiqueta); color: var(--txt3); }
  .ruta { overflow-wrap: anywhere; font-size: var(--f-sec); }
  .panel-codigo { display: grid; gap: 0.4rem; min-width: 0; }
  .codigo-meta { display: flex; flex-wrap: wrap; gap: 0.35rem 0.75rem; font-size: var(--f-etiqueta); color: var(--txt3); }
  .codigo { margin: 0; padding: 0.75rem; max-height: 22rem; overflow: auto; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); color: var(--txt); font: 400 0.75rem/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .nota { font-size: var(--f-sec); color: var(--txt3); line-height: 1.45; }
  .nota strong { color: var(--txt2); }
  .aviso-texto { color: var(--atn); }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  @media (max-width: 820px) { .visor-grid { grid-template-columns: minmax(0, 1fr); } }
</style>
