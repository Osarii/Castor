<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    descripcionPolitica,
    formatearBytes,
    formatearFechaUnix,
    insigniaSeguridad,
    nombreTipoSingular,
    textoAutor,
    textoLicencia,
    type DetalleElemento,
    type RespuestaArchivo,
  } from './catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import AccionInstalacionDetalle from './AccionInstalacionDetalle.svelte';
  import AccionReforzadaDetalle from './AccionReforzadaDetalle.svelte';
  import { plegable } from '$lib/ui/transicion';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { hallazgosDe } from './seguridadBibliotecaModelo';
  import { esClaveGrupo, infoGrupo } from './gruposModelo';
  import type { ContextoInstalacionUi } from './instalacionModelo';
  import { abrirRepositorio } from './servicio';

  let {
    detalle,
    cargandoDetalle = false,
    errorDetalle = '',
    contextoInstalacion,
    alCerrar,
    alReintentarDetalle,
  }: {
    detalle: DetalleElemento | null;
    cargandoDetalle?: boolean;
    errorDetalle?: string;
    contextoInstalacion?: ContextoInstalacionUi;
    alCerrar: () => void;
    alReintentarDetalle: () => void;
  } = $props();

  let archivoActivo = $state('');
  let archivoCargado = $state<RespuestaArchivo | null>(null);
  let cargandoArchivo = $state(false);
  let errorArchivo = $state('');
  let errorEnlace = $state('');
  let turnoArchivo = 0;

  async function cargarArchivo(id: string, rutaRepo: string, forzar = false) {
    const actual = ++turnoArchivo;
    cargandoArchivo = true;
    errorArchivo = '';
    if (!forzar && archivoCargado?.rutaRepo !== rutaRepo) {
      archivoCargado = null;
    }
    try {
      const datos = await servicioCatalogo().obtenerArchivo(id, rutaRepo, forzar);
      if (actual === turnoArchivo) archivoCargado = datos;
    } catch (e) {
      if (actual === turnoArchivo) {
        errorArchivo = limpiarErrorBiblioteca(e, 'No se pudo leer el archivo del repositorio.');
      }
    } finally {
      if (actual === turnoArchivo) cargandoArchivo = false;
    }
  }

  $effect(() => {
    const id = detalle?.id;
    const primero = detalle?.archivos[0]?.rutaRepo ?? '';
    untrack(() => {
      errorEnlace = '';
      if (!id || !primero) {
        ++turnoArchivo;
        archivoActivo = '';
        archivoCargado = null;
        errorArchivo = '';
        cargandoArchivo = false;
        return;
      }
      archivoActivo = primero;
      void cargarArchivo(id, primero, false);
    });
  });

  function seleccionarArchivo(rutaRepo: string) {
    if (!detalle) return;
    archivoActivo = rutaRepo;
    void cargarArchivo(detalle.id, rutaRepo, false);
  }

  async function abrirGithub(autor: string, nombre: string) {
    errorEnlace = '';
    try {
      await abrirRepositorio({
        autor,
        nombre,
        descripcion: '',
        estrellas: 0,
        licencia: '',
        creado: '',
        actualizado: '',
      });
    } catch {
      errorEnlace = 'No se pudo abrir el navegador del sistema. Revisa el navegador predeterminado.';
    }
  }

  const hallazgos = $derived(hallazgosDe(detalle?.skillspector));
  const seguridad = $derived(insigniaSeguridad(detalle?.skillspector));
  const grupoInfo = $derived(esClaveGrupo(detalle?.grupo) ? infoGrupo(detalle.grupo) : null);
  const resumenEs = $derived(detalle?.resumenEs ?? '');
  const resumenPlugin = $derived(
    detalle?.contains ? Object.entries(detalle.contains.resumen) : [],
  );
</script>

<aside class="detalle tarjeta" aria-label="Detalle del elemento">
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if detalle}
        <div class="etiquetas">
          <PastillaCategoria texto={nombreTipoSingular(detalle.tipo)} />
          {#if grupoInfo}<PastillaCategoria texto={grupoInfo.nombre} />{/if}
          <span class={`pil ${seguridad.clase}`}>{seguridad.etiqueta}</span>
        </div>
        <h3>{detalle.name}</h3>
        <p class="ruta mono">{detalle.path}</p>
      {:else}
        <h3>Detalle</h3>
      {/if}
    </div>
    <button type="button" class="b chico fantasma" onclick={alCerrar} aria-label="Cerrar detalle">
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  {#if cargandoDetalle}
    <div class="esqueleto" role="status" aria-label="Cargando detalle">
      <i></i><i></i><i></i>
    </div>
  {:else if errorDetalle}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo cargar el detalle</strong>
        <span>{errorDetalle}</span>
      </div>
      <button type="button" class="b chico" onclick={alReintentarDetalle}>Reintentar</button>
    </div>
  {:else if detalle}
    {@const idDetalle = detalle.id}
    <section
      class="seguridad"
      class:bloqueado={seguridad.bloqueado}
      class:precaucion={seguridad.clase === 'necesita'}
      aria-label="Revisión de seguridad"
    >
      <div class="seg-linea">
        <Icono nombre="escudo" />
        <strong>Revisión de seguridad</strong>
        <span class={`pil ${seguridad.clase}`}>{seguridad.etiqueta}</span>
      </div>
      <p>{seguridad.detalle}</p>
      {#if detalle.skillspector}
        <dl class="metricas">
          {#if detalle.skillspector.score !== null}
            <div><dt>Puntuación</dt><dd class="mono">{detalle.skillspector.score}/100</dd></div>
          {/if}
          {#if detalle.skillspector.severity}
            <div><dt>Severidad</dt><dd>{detalle.skillspector.severity}</dd></div>
          {/if}
          <div><dt>Hallazgos</dt><dd class="mono">{detalle.skillspector.issueCount}</dd></div>
        </dl>
      {/if}
      {#if detalle.skillspector?.autorVerificado || hallazgos.length}
        <Tarjeta>
          {#if detalle.skillspector?.autorVerificado}
            <p>Autor verificado: el detector lo marcó como no instalar; revisa los hallazgos</p>
          {/if}
          {#if hallazgos.length}
            <details use:plegable>
              <summary>Hallazgos publicados ({hallazgos.length})</summary>
              <ol>
                {#each hallazgos as hallazgo}
                  <li><strong>{hallazgo.titulo}</strong>
                    {#if hallazgo.detalle}<p class="texto-hallazgo">{hallazgo.detalle}</p>{/if}
                  </li>
                {/each}
              </ol>
            </details>
          {/if}
          {#if (detalle.skillspector?.issueCount ?? 0) > hallazgos.length}
            <p class="nota">aitmpl publica el detalle de {hallazgos.length} de {detalle.skillspector?.issueCount} hallazgos.</p>
          {/if}
        </Tarjeta>
      {/if}

      <p class="nota">Revisión automática de terceros (Skillspector); no constituye una garantía de seguridad.</p>
    </section>

    <p class="politica">{descripcionPolitica(detalle.politica, seguridad.bloqueado)}</p>

    <AccionInstalacionDetalle {detalle} {contextoInstalacion} />
    <AccionReforzadaDetalle {detalle} contextoReforzado={contextoInstalacion?.reforzado} />

    <section class="bloque" aria-label="Descripción y metadatos">
      {#if resumenEs && resumenEs !== detalle.description}
        <p class="descripcion">{resumenEs}</p>
        {#if detalle.description}
          <p class="nota">{detalle.description}</p>
        {/if}
      {:else}
        <p class="descripcion">{detalle.description || 'Sin descripción indicada en el catálogo.'}</p>
      {/if}
      <dl class="metadatos">
        <div><dt>Autor</dt><dd>{textoAutor(detalle.author)}</dd></div>
        <div><dt>Licencia</dt><dd>{textoLicencia(detalle.license)}</dd></div>
        <div><dt>Categoría técnica</dt><dd class="mono">{detalle.category || 'Sin dato'}</dd></div>
        <div><dt>Origen</dt><dd>{detalle.repo || detalle.source || 'Catálogo de aitmpl.com'}</dd></div>
        <div><dt>Versión</dt><dd class="mono">{detalle.version || 'Sin dato'}</dd></div>
        <div><dt>Descargas en el catálogo</dt><dd class="mono">{detalle.downloads.toLocaleString('es-CR')}</dd></div>
      </dl>
      {#if detalle.keywords.length}
        <ul class="palabras" aria-label="Etiquetas">
          {#each detalle.keywords as clave (clave)}
            <li>{clave}</li>
          {/each}
        </ul>
      {/if}
    </section>

    {#if detalle.tipo === 'plugins' && (detalle.source || detalle.installCommand || detalle.contains)}
      <section class="bloque" aria-label="Detalles del plugin">
        <h4>Información del plugin</h4>
        {#if detalle.source}
          <p class="nota">Origen declarado: <span class="mono">{detalle.source}</span></p>
        {/if}
        {#if resumenPlugin.length}
          <dl class="metricas">
            {#each resumenPlugin as [clave, cantidad] (clave)}
              <div><dt>{clave}</dt><dd class="mono">{cantidad}</dd></div>
            {/each}
          </dl>
        {/if}
        {#if detalle.contains?.elementos.length}
          <ul class="lista-contiene">
            {#each detalle.contains.elementos as item (item)}
              <li class="mono">{item}</li>
            {/each}
          </ul>
        {/if}
        {#if detalle.installCommand}
          <div class="comando-info">
            <span class="lbl">Comando publicado en el catálogo (solo lectura)</span>
            <pre class="codigo"><code>{detalle.installCommand}</code></pre>
            <p class="nota">Quimera no ejecuta instaladores externos del catálogo.</p>
          </div>
        {/if}
      </section>
    {/if}

    <section class="bloque archivos" aria-label="Contenido de los archivos">
      <div class="archivos-cabecera">
        <div>
          <h4>Archivos ({detalle.archivos.length})</h4>
          <p class="nota">Consultados bajo demanda desde davila7/claude-code-templates (MIT).</p>
        </div>
        {#if archivoActivo}
          <button
            type="button"
            class="b chico"
            disabled={cargandoArchivo}
            onclick={() => cargarArchivo(idDetalle, archivoActivo, true)}
          >
            <Icono nombre="girando" clase={cargandoArchivo ? 'gira' : ''} />
            Actualizar
          </button>
        {/if}
      </div>

      {#if detalle.archivos.length > 1}
        <nav class="selector-archivos" aria-label="Seleccionar archivo">
          {#each detalle.archivos as archivo (archivo.rutaRepo)}
            <button
              type="button"
              class="b chico"
              aria-pressed={archivoActivo === archivo.rutaRepo}
              onclick={() => seleccionarArchivo(archivo.rutaRepo)}
            >
              <Icono nombre="codigo" />
              {archivo.nombre}
            </button>
          {/each}
        </nav>
      {/if}

      {#if cargandoArchivo && !archivoCargado}
        <p class="nota" role="status">Cargando archivo…</p>
        <div class="esqueleto"><i></i><i></i><i></i></div>
      {:else if errorArchivo}
        <div class="banda" role="alert">
          <Icono nombre="alerta" />
          <div class="tx">
            <strong>No se pudo leer el archivo</strong>
            <span>{errorArchivo}</span>
          </div>
          <button type="button" class="b chico" onclick={() => cargarArchivo(idDetalle, archivoActivo, true)}>
            Reintentar
          </button>
        </div>
      {:else if archivoCargado}
        {#if archivoCargado.aviso}
          <p class="nota aviso-texto">{archivoCargado.aviso}</p>
        {/if}
        <div class="marco-codigo">
          <div class="archivo-meta">
            <span class="mono">{archivoCargado.rutaRepo}</span>
            <span class="mono">{formatearBytes(archivoCargado.bytes)}</span>
            <span class="mono" title={archivoCargado.sha256}>sha256:{archivoCargado.sha256.slice(0, 12)}</span>
            <span>{archivoCargado.desdeCache ? 'Caché local' : 'Descargado'} · {formatearFechaUnix(archivoCargado.actualizadoEn)}</span>
          </div>
          <pre class="codigo visor"><code>{archivoCargado.contenido}</code></pre>
        </div>
      {/if}
    </section>

    <footer class="acciones-pie">
      {#if detalle.repoGithub}
        {@const [autorRepo, nombreRepo] = detalle.repoGithub}
        <button type="button" class="b chico" onclick={() => abrirGithub(autorRepo, nombreRepo)}>
          <Icono nombre="globo" />
          Abrir {autorRepo}/{nombreRepo}
        </button>
      {/if}
      <button type="button" class="b chico" onclick={() => abrirGithub('davila7', 'claude-code-templates')}>
        <Icono nombre="libro" />
        Ver repositorio fuente
      </button>
    </footer>
    {#if errorEnlace}
      <p class="ayuda mal" role="alert">{errorEnlace}</p>
    {/if}
  {/if}
</aside>

<style>
  .texto-hallazgo { white-space: pre-wrap; overflow-wrap: anywhere; }
  .detalle { display: grid; gap: 0.875rem; padding: 1rem; align-content: start; min-width: 0; }
  .cabecera { display: flex; align-items: start; justify-content: space-between; gap: 0.75rem; }
  .titulo-grupo { display: grid; gap: 0.35rem; min-width: 0; }
  .etiquetas { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  h3, h4, p, dl, dd, ul { margin: 0; }
  h3 { font-size: 1.0625rem; font-weight: 650; overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .ruta { font-size: var(--f-etiqueta); color: var(--txt3); overflow-wrap: anywhere; }
  .bloque { display: grid; gap: 0.6rem; padding-top: 0.75rem; border-top: 1px solid var(--linea); min-width: 0; }
  .seguridad { display: grid; gap: 0.55rem; padding: 0.75rem 0.85rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); min-width: 0; }
  .seguridad.bloqueado { border-color: color-mix(in srgb, var(--rojo) 45%, var(--linea)); background: var(--rojof); }
  .seguridad.precaucion { border-color: color-mix(in srgb, var(--atn) 40%, var(--linea)); background: var(--atnf); }
  .seg-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; }
  .seg-linea :global(.ic) { color: var(--pri-t); flex: none; }
  .seguridad.bloqueado .seg-linea :global(.ic) { color: var(--rojo); }
  .seguridad.precaucion .seg-linea :global(.ic) { color: var(--atn); }
  .politica { font-size: var(--f-sec); color: var(--txt2); padding: 0.55rem 0.75rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); line-height: 1.45; }
  .descripcion { color: var(--txt); line-height: 1.55; overflow-wrap: anywhere; user-select: text; }
  .metadatos, .metricas { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 8.5rem), 1fr)); gap: 0.5rem 0.75rem; font-size: var(--f-sec); }
  .metadatos > div, .metricas > div { display: grid; gap: 0.15rem; min-width: 0; }
  dt { font-size: var(--f-etiqueta); color: var(--txt3); }
  dd { color: var(--txt); font-weight: 550; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .palabras { display: flex; flex-wrap: wrap; gap: 0.35rem; list-style: none; padding: 0; }
  .palabras li { font-size: var(--f-etiqueta); color: var(--txt2); background: var(--campo); border: 1px solid var(--linea); border-radius: var(--r-boton); padding: 0.15rem 0.55rem; }
  .lista-contiene { padding-left: 1.1rem; display: grid; gap: 0.2rem; max-height: 8rem; overflow: auto; color: var(--txt2); }
  .comando-info { display: grid; gap: 0.35rem; }
  .archivos-cabecera { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.5rem; }
  .selector-archivos { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .selector-archivos .b { max-width: 100%; overflow: hidden; text-overflow: ellipsis; }
  .codigo {
    margin: 0; padding: 0.75rem; border-radius: var(--r-sm); border: 1px solid var(--linea);
    background: var(--campo); color: var(--txt); font: 400 0.75rem/1.5 var(--mono);
    white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; overflow: auto;
  }
  .visor { max-height: 24rem; }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 0.5rem; padding-top: 0.65rem; border-top: 1px solid var(--linea); }
  @container biblioteca (max-width: 520px) { .detalle { padding: 0.85rem; } }
</style>
