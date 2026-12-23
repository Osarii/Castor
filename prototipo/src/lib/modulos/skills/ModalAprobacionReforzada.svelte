<script lang="ts">
  import { untrack } from 'svelte';
  import { alternarMovimiento, caja } from '$lib/ui/movimiento';
  import { modalNativo } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
  class="modal-quimera"
  use:modalNativo transition:alternarMovimiento|global={caja}
  aria-modal="true"
  aria-labelledby="titulo-aprobacion-l5"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape') { e.preventDefault(); void cancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <p class="contexto">
        Aprobación reforzada · {nombreTipoSingular(propuesta.tipo)} · <span class:alerta={seguridad.bloqueado || seguridad.clase === 'necesita'}>{seguridad.etiqueta}</span>
        {#if propuesta.esActualizacion} · Actualización (vuelve a apagado){/if}
      </p>
      <h3 id="titulo-aprobacion-l5">
        {propuesta.esActualizacion ? 'Revisar actualización reforzada' : 'Revisar MCP o plugin'}: {propuesta.name}
      </h3>
      <p class="nota">
        Proyecto: <strong>{propuesta.proyectoNombre ?? propuesta.proyectoId}</strong>.
        Se guarda <strong>apagado por defecto</strong>; para activarlo se exigirá una segunda confirmación.
      </p>
    </div>
    <BotonPagina variante="discreto" tamano="fila" disabled={aprobando} onclick={cancelar} aria-label="Cerrar revisión reforzada">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  <div class="contenido">
    <div class="aviso-estado precaucion" role="status">
      <Icono nombre="candado" tamano={16} />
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
      <section class="aviso-estado precaucion" role="status" aria-label="Aviso de precaución">
        <Icono nombre="alerta" tamano={16} />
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
      <div><dt>Licencia</dt><dd class:alerta={sinLicencia}>{sinLicencia ? 'Sin dato en el catálogo' : textoLicencia(propuesta.license)}</dd></div>
      <div><dt>Autor</dt><dd>{textoAutor(propuesta.author)}</dd></div>
      <div><dt>Commit fijado</dt><dd class="mono" title={propuesta.commitSha}>{formatearCommitCorto(propuesta.commitSha)}</dd></div>
      <div><dt>Huella SHA-256</dt><dd class="mono" title={propuesta.sha256Total}>{formatearShaCorto(propuesta.sha256Total)}</dd></div>
      <div><dt>Archivos</dt><dd class="mono">{propuesta.archivos.length} · {formatearBytes(propuesta.bytesTotales)}</dd></div>
    </dl>

    {#if propuesta.esActualizacion}
      <div class="aviso-estado" role="status">
        <Icono nombre="ordenar" tamano={16} />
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
        <div class="visor-titulo">
          <h4>
            Todos los archivos
            <span class="progreso" class:completo={progreso.completo}>
              {progreso.revisados}/{progreso.total} revisados
            </span>
          </h4>
          <p class="nota">Debes inspeccionar todos los archivos fijados antes de guardar.</p>
        </div>
        {#if !progreso.completo && progreso.siguientePendiente}
          <BotonPagina variante="suave" tamano="fila" onclick={irAlSiguientePendiente}>
            Siguiente pendiente
          </BotonPagina>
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
                <span class="item-top">
                  <span class="mono ruta">{arch.rutaRelativa}</span>
                  <span class="estado-visto" class:visto>{visto ? 'Visto' : 'Pendiente'}</span>
                </span>
                <span class="item-meta mono">
                  <span>{formatearBytes(arch.bytes)}</span>
                  {#if bloqueado}<span class="alerta">Bloqueado</span>{/if}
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

    <label class="casilla caja-confirmacion">
      <input type="checkbox" bind:checked={aceptoRiesgos} disabled={aprobando} />
      <span>
        Revisé qué programas ejecuta, a qué direcciones se conecta y entiendo que quedará
        <strong>apagado por defecto</strong> en este proyecto (nunca se activan hooks, ajustes ni mods).
      </span>
    </label>

    {#if error}
      <div class="aviso-estado error" role="alert">
        <Icono nombre="alerta" tamano={16} />
        <div class="tx"><strong>No se pudo guardar</strong><span>{error}</span></div>
      </div>
    {/if}
  </div>

  <footer class="pie">
    <p class="nota" aria-live="polite">
      {estadoAprobacion.ok ? 'Listo para guardar en estado apagado. Podrás activarlo después con segunda confirmación.' : estadoAprobacion.motivo}
    </p>
    <div class="acciones-pie">
      <BotonPagina variante="discreto" tamano="fila" disabled={aprobando} onclick={cancelar}>Cancelar</BotonPagina>
      <BotonPagina
        variante="lleno"
        tamano="fila"
        disabled={!estadoAprobacion.ok || aprobando}
        ocupado={aprobando}
        textoOcupado="Guardando…"
        onclick={aprobar}
      >
        {propuesta.esActualizacion ? 'Actualizar (queda apagado)' : 'Guardar apagado en proyecto'}
      </BotonPagina>
    </div>
  </footer>
</dialog>

<style>
  .modal-quimera { width: min(68rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0; border: 0; border-radius: 16px; background: var(--hoy-fondo); color: var(--txt); font: 14px/1.4 var(--sans); display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden; box-shadow: 0 20px 60px color-mix(in srgb, var(--bg) 55%, transparent); }
  .modal-quimera::backdrop { background: color-mix(in srgb, var(--bg) 70%, transparent); }
  .cabecera { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 12px 16px; padding: 20px 24px 16px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .titulos { display: grid; gap: 4px; min-width: 0; flex: 1; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); }
  h3 { margin: 0; font: 700 clamp(24px, 3vw, 32px)/1.06 var(--titulo); letter-spacing: -0.02em; color: var(--hoy-titulo); overflow-wrap: anywhere; }
  h4 { margin: 0; display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; font: 600 15px var(--sans); color: var(--txt); }
  .progreso { font-size: 13px; font-variant-numeric: tabular-nums; color: var(--hoy-rojo-texto); }
  .progreso.completo { color: var(--hoy-verde); }
  .contenido { overflow: auto; overscroll-behavior: contain; padding: 18px 24px; display: grid; gap: 16px; align-content: start; }
  .ficha, .marco-codigo { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); }
  .nota, .codigo-meta { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .alerta { color: var(--hoy-rojo-texto); font-weight: 500; }
  .aviso-estado { display: flex; align-items: flex-start; gap: 10px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 13px; }
  .aviso-estado.precaucion > :global(.ic), .aviso-estado.error > :global(.ic), .aviso-estado.precaucion strong, .aviso-estado.error strong { color: var(--hoy-rojo-texto); }
  .aviso-estado .tx { display: grid; gap: 4px; flex: 1; min-width: 0; }
  .aviso-estado span { color: var(--txt2); line-height: 1.45; }
  .ficha { grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr)); gap: 10px 16px; margin: 0; }
  .ficha > div { display: grid; gap: 2px; }
  dt { font-size: 13px; color: var(--txt3); }
  dd { margin: 0; font-size: 14px; font-weight: 600; color: var(--txt); overflow-wrap: anywhere; }
  .visor-seccion { display: grid; gap: 10px; min-width: 0; }
  .visor-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; }
  .visor-titulo { display: grid; gap: 2px; }
  .visor-grid { display: grid; grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr); gap: 12px; min-width: 0; align-items: start; }
  .lista-archivos { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; max-height: 18rem; overflow: auto; }
  .item-archivo { display: grid; gap: 4px; width: 100%; padding: 8px 10px; border: 0; border-radius: 10px; background: transparent; color: var(--txt); text-align: start; }
  .item-archivo:hover, .item-archivo.activo { background: var(--hoy-fila); }
  .item-top, .item-meta { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 4px 8px; }
  .ruta { font-size: 13px; overflow-wrap: anywhere; }
  .item-meta { font-size: 13px; color: var(--txt3); }
  .estado-visto { font-size: 13px; color: var(--hoy-rojo-texto); font-weight: 500; }
  .estado-visto.visto { color: var(--hoy-verde); }
  .codigo { margin: 0; max-height: 18rem; overflow: auto; color: var(--txt); font: 400 13px/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .casilla { display: flex; align-items: flex-start; gap: 8px; color: var(--txt); font-size: 13px; line-height: 1.45; }
  .casilla span { color: var(--txt); }
  .caja-confirmacion { padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-weight: 500; }
  .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 14px 24px; background: var(--hoy-fila); border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .pie .nota { flex: 1 1 18rem; }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 8px; }
  @media (max-width: 820px) { .modal-quimera { width: calc(100vw - 1rem); max-height: calc(100dvh - 1rem); }
  .visor-grid { grid-template-columns: minmax(0, 1fr); }
  .lista-archivos { max-height: 11rem; }
  }
</style>
