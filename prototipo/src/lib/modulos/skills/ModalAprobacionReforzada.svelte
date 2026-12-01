<script lang="ts">
  import { untrack } from 'svelte';
  import { modalNativo, suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import ResumenAnalisisReforzado from './ResumenAnalisisReforzado.svelte';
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
  } from './instalacionModelo';
  import {
    progresoArchivosReforzado,
    puedeAprobarInstalacionReforzada,
    type ElementoReforzado,
    type PropuestaReforzada,
  } from './reforzadoModelo';
  import { servicioReforzado } from './reforzadoServicio';

  let {
    propuesta,
    alAprobar,
    alCancelar,
  }: {
    propuesta: PropuestaReforzada;
    alAprobar: (instalado: ElementoReforzado) => void;
    alCancelar: () => void;
  } = $props();

  let rutaActiva = $state('');
  let revisados = $state<string[]>([]);
  let aceptoPrecaucion = $state(false);
  let aceptoRiesgos = $state(false);
  let aprobando = $state(false);
  let error = $state('');

  $effect(() => {
    const idProp = propuesta.propuestaId;
    const primera = propuesta.archivos[0]?.rutaRelativa ?? '';
    untrack(() => {
      if (!idProp) return;
      rutaActiva = primera;
      revisados = primera ? [primera] : [];
      aceptoPrecaucion = false;
      aceptoRiesgos = false;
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
    if (progreso.siguientePendiente) seleccionarArchivo(progreso.siguientePendiente);
  }

  async function cancelar() {
    if (aprobando) return;
    try {
      await servicioReforzado().descartarPropuestaReforzada(propuesta.propuestaId);
    } catch {
      /* La propuesta temporal también expira automáticamente. */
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
      const instalado = await servicioReforzado().aprobarReforzado({
        proyectoId: propuesta.proyectoId,
        propuestaId: propuesta.propuestaId,
        commitSha: propuesta.commitSha,
        sha256Total: propuesta.sha256Total,
        archivosRevisados: revisados,
        aceptoPrecaucion,
        aceptoRiesgosEjecucionRed: aceptoRiesgos,
        aprobado: true,
      });
      alAprobar(instalado);
    } catch (e) {
      error = limpiarErrorBiblioteca(e, 'No se pudo guardar el MCP o plugin.');
      aprobando = false;
    }
  }

  const seguridad = $derived(insigniaSeguridad(propuesta.skillspector));
  const progreso = $derived(progresoArchivosReforzado(propuesta, revisados));
  const estadoAprobacion = $derived(
    puedeAprobarInstalacionReforzada(propuesta, revisados, aceptoPrecaucion, aceptoRiesgos),
  );
  const archivoActual = $derived(
    propuesta.archivos.find(a => a.rutaRelativa === rutaActiva) ?? propuesta.archivos[0] ?? null,
  );
  const sinLicencia = $derived(!(propuesta.license?.trim()));
</script>

<dialog
  class="modal-reforzado tarjeta"
  use:modalNativo
  transition:suave|global
  aria-modal="true"
  aria-labelledby="titulo-aprobacion-l5"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape') { e.preventDefault(); void cancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <div class="etiquetas">
        <span class="pil necesita">Aprobación reforzada</span>
        <span class="pil hecha">{nombreTipoSingular(propuesta.tipo)}</span>
        <span class={`pil ${seguridad.clase}`}>{seguridad.etiqueta}</span>
        {#if propuesta.esActualizacion}
          <span class="pil necesita">Actualización (vuelve a apagado)</span>
        {/if}
      </div>
      <h3 id="titulo-aprobacion-l5">
        {propuesta.esActualizacion ? 'Revisar actualización reforzada' : 'Revisar MCP o plugin'}: {propuesta.name}
      </h3>
      <p class="nota">
        Proyecto: <strong>{propuesta.proyectoNombre ?? propuesta.proyectoId}</strong>.
        Se guarda <strong>apagado por defecto</strong>; para activarlo se exigirá una segunda confirmación.
      </p>
    </div>
    <button type="button" class="b chico fantasma" disabled={aprobando} onclick={cancelar} aria-label="Cerrar revisión reforzada">
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  <div class="contenido">
    <div class="banda aviso" role="status">
      <Icono nombre="candado" />
      <div class="tx">
        <strong>Apagado por defecto y dentro del aislamiento</strong>
        <span>
          Guardar aquí no activa nada todavía. {NOTA_ALMACENAMIENTO_QUIMERA}
          {#if propuesta.esActualizacion}
            Al actualizar, el elemento volverá a quedar apagado hasta pasar de nuevo la segunda confirmación.
          {/if}
        </span>
      </div>
    </div>

    <ResumenAnalisisReforzado analisis={propuesta.analisis} />

    {#if propuesta.requiereConfirmarPrecaucion}
      <section class="banda aviso" role="status" aria-label="Aviso de precaución">
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>Aviso de precaución (CAUTION · Skillspector)</strong>
          <span>Revisión de terceros ({propuesta.skillspector?.issueCount ?? 0} hallazgos). Lee todos los archivos con cuidado.</span>
          <label class="casilla">
            <input type="checkbox" bind:checked={aceptoPrecaucion} disabled={aprobando} />
            <span>Entiendo el aviso CAUTION y revisé el contenido completo.</span>
          </label>
        </div>
      </section>
    {/if}

    <dl class="ficha" aria-label="Integridad y metadatos">
      <div><dt>Licencia</dt><dd class:aviso-texto={sinLicencia}>{sinLicencia ? 'Sin dato en el catálogo' : textoLicencia(propuesta.license)}</dd></div>
      <div><dt>Autor</dt><dd>{textoAutor(propuesta.author)}</dd></div>
      <div><dt>Commit fijado</dt><dd class="mono" title={propuesta.commitSha}>{formatearCommitCorto(propuesta.commitSha)}</dd></div>
      <div><dt>Huella SHA-256</dt><dd class="mono" title={propuesta.sha256Total}>{formatearShaCorto(propuesta.sha256Total)}</dd></div>
      <div><dt>Archivos</dt><dd class="mono">{propuesta.archivos.length} · {formatearBytes(propuesta.bytesTotales)}</dd></div>
    </dl>

    {#if propuesta.esActualizacion}
      <div class="banda aviso" role="status">
        <Icono nombre="ordenar" />
        <div class="tx">
          <strong>{propuesta.hayCambios ? 'Comparación con la versión instalada' : 'Ya tienes esta misma versión'}</strong>
          <span class="mono">
            Commit: {formatearCommitCorto(propuesta.commitAnterior)} → {formatearCommitCorto(propuesta.commitSha)} ·
            Huella: {formatearShaCorto(propuesta.sha256Anterior)} → {formatearShaCorto(propuesta.sha256Total)}
            {#if propuesta.archivosEliminados.length > 0}
              · Eliminados: {propuesta.archivosEliminados.join(', ')}
            {/if}
          </span>
        </div>
      </div>
    {/if}

    <section class="visor-seccion" aria-label="Revisión obligatoria de archivos">
      <div class="visor-cabecera">
        <div>
          <h4>Todos los archivos ({progreso.revisados}/{progreso.total} revisados)</h4>
          <p class="nota">Debes inspeccionar todos los archivos fijados antes de guardar.</p>
        </div>
        {#if !progreso.completo && progreso.siguientePendiente}
          <button type="button" class="b chico" onclick={irAlSiguientePendiente}>
            <Icono nombre="sig" />
            Siguiente pendiente
          </button>
        {/if}
      </div>

      <div class="visor-grid">
        <ul class="lista-archivos">
          {#each propuesta.archivos as arch (arch.rutaRelativa)}
            {@const visto = revisados.includes(arch.rutaRelativa)}
            {@const bloqueado = propuesta.analisis.archivosBloqueados.includes(arch.rutaRelativa)}
            <li>
              <button
                type="button"
                class="item-archivo"
                class:activo={archivoActual?.rutaRelativa === arch.rutaRelativa}
                aria-current={archivoActual?.rutaRelativa === arch.rutaRelativa ? 'true' : undefined}
                onclick={() => seleccionarArchivo(arch.rutaRelativa)}
              >
                <div class="item-top">
                  <span class="mono ruta">{arch.rutaRelativa}</span>
                  <span class={`pil ${visto ? 'trabajando' : 'necesita'}`}>{visto ? 'Visto' : 'Pendiente'}</span>
                </div>
                <div class="item-meta mono">
                  <span>{formatearBytes(arch.bytes)}</span>
                  {#if bloqueado}
                    <span class="pil error">Bloqueado</span>
                  {/if}
                  {#if propuesta.esActualizacion}
                    <span class={`pil ${claseEstadoCambio(arch.estadoCambio)}`}>{etiquetaEstadoCambio(arch.estadoCambio)}</span>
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

    <label class="casilla caja-confirmacion">
      <input type="checkbox" bind:checked={aceptoRiesgos} disabled={aprobando} />
      <span>
        Revisé qué programas ejecuta, a qué direcciones se conecta y entiendo que quedará
        <strong>apagado por defecto</strong> en este proyecto (nunca se activan hooks, ajustes ni mods).
      </span>
    </label>

    {#if error}
      <div class="banda" role="alert" transition:suave|global>
        <Icono nombre="alerta" />
        <div class="tx"><strong>No se pudo guardar</strong><span>{error}</span></div>
      </div>
    {/if}
  </div>

  <footer class="pie">
    <p class="nota" aria-live="polite">
      {estadoAprobacion.ok ? 'Listo para guardar en estado apagado. Podrás activarlo después con segunda confirmación.' : estadoAprobacion.motivo}
    </p>
    <div class="acciones-pie">
      <button type="button" class="b" disabled={aprobando} onclick={cancelar}>Cancelar</button>
      <button type="button" class="b primario" disabled={!estadoAprobacion.ok || aprobando} onclick={aprobar}>
        <Icono nombre={aprobando ? 'girando' : 'check'} clase={aprobando ? 'gira' : ''} />
        {aprobando ? 'Guardando…' : propuesta.esActualizacion ? 'Actualizar (queda apagado)' : 'Guardar apagado en proyecto'}
      </button>
    </div>
  </footer>
</dialog>

<style>
  .modal-reforzado {
    width: min(68rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0;
    color: var(--txt); background: var(--panel); border: 1px solid var(--linea);
    border-radius: var(--r-dialogo); box-shadow: var(--sombra-panel);
    display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden;
  }
  .modal-reforzado::backdrop { background: color-mix(in srgb, var(--bg) 72%, transparent); }
  .cabecera, .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem; padding: 1rem 1.25rem; background: var(--panel); }
  .cabecera { border-bottom: 1px solid var(--linea); align-items: start; }
  .pie { border-top: 1px solid var(--linea); }
  .titulos { display: grid; gap: 0.35rem; min-width: 0; flex: 1; }
  .etiquetas { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  h3, h4, p, dl, dd, ul { margin: 0; }
  h3 { font-size: var(--f-dialogo); overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .contenido { overflow: auto; padding: 1rem 1.25rem; display: grid; gap: 0.85rem; align-content: start; }
  .ficha { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr)); gap: 0.5rem 0.9rem; padding: 0.7rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); font-size: var(--f-sec); }
  dt { color: var(--txt3); }
  dd { color: var(--txt); font-weight: 600; overflow-wrap: anywhere; }
  .visor-seccion { display: grid; gap: 0.55rem; min-width: 0; }
  .visor-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; }
  .visor-grid { display: grid; grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr); gap: 0.75rem; min-width: 0; align-items: start; }
  .lista-archivos { display: grid; gap: 0.4rem; list-style: none; padding: 0; max-height: 18rem; overflow: auto; }
  .item-archivo { display: grid; gap: 0.25rem; width: 100%; padding: 0.55rem 0.65rem; text-align: left; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); color: var(--txt); }
  .item-archivo:hover { background: var(--hover); border-color: var(--linea2); }
  .item-archivo.activo { background: var(--sel); border-color: var(--pri); box-shadow: inset 3px 0 0 var(--pri); }
  .item-top, .item-meta { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
  .item-meta { font-size: var(--f-etiqueta); color: var(--txt3); }
  .ruta { overflow-wrap: anywhere; font-size: var(--f-sec); }
  .panel-codigo { display: grid; gap: 0.35rem; min-width: 0; }
  .codigo-meta { display: flex; flex-wrap: wrap; gap: 0.35rem 0.75rem; font-size: var(--f-etiqueta); color: var(--txt3); }
  .codigo { margin: 0; padding: 0.7rem; max-height: 18rem; overflow: auto; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); color: var(--txt); font: 400 0.75rem/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .casilla { display: flex; align-items: start; gap: 0.5rem; color: var(--txt); font-size: var(--f-sec); line-height: 1.45; cursor: pointer; }
  .caja-confirmacion { padding: 0.75rem; border: 1px solid var(--linea2); border-radius: var(--r-sm); background: var(--campo); font-weight: 550; }
  .nota { font-size: var(--f-sec); color: var(--txt3); line-height: 1.45; }
  .nota strong { color: var(--txt2); }
  .aviso-texto { color: var(--atn); }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  @media (max-width: 820px) { .visor-grid { grid-template-columns: minmax(0, 1fr); } }
</style>
