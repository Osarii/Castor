<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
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
  let tecnicoAbierto = $state(true);
  let archivosAbiertos = $state(true);
  let hallazgosAbiertos = $state(true);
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
      errorEnlace = 'No se pudo abrir el navegador del sistema. Revisá el navegador predeterminado.';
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

<aside class="detalle" aria-label="Detalle del elemento">
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if detalle}
        <p class="contexto">
          {nombreTipoSingular(detalle.tipo)}{grupoInfo ? ` · ${grupoInfo.nombre}` : ''} · <span class:alerta={seguridad.bloqueado || seguridad.clase === 'necesita'}>{seguridad.etiqueta}</span>
        </p>
        <h3>{detalle.name}</h3>
      {:else}
        <h3>Detalle</h3>
      {/if}
    </div>
    <BotonPagina variante="discreto" tamano="fila" onclick={alCerrar} aria-label="Cerrar detalle">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  {#if cargandoDetalle}
    <div class="silueta" role="status" aria-label="Cargando detalle">
      <i></i><i></i><i></i>
    </div>
  {:else if errorDetalle}
    <div class="aviso-error" role="alert">
      <strong><Icono nombre="alerta" tamano={15} /> No se pudo cargar el detalle</strong>
      <span>{errorDetalle}</span>
      <div><BotonPagina variante="suave" tamano="fila" onclick={alReintentarDetalle}>Reintentar</BotonPagina></div>
    </div>
  {:else if detalle}
    {@const idDetalle = detalle.id}
    <div class="proposito">
      {#if resumenEs && resumenEs !== detalle.description}
        <p class="descripcion">{resumenEs}</p>
        {#if detalle.description}<p class="nota">{detalle.description}</p>{/if}
      {:else}
        <p class="descripcion">{detalle.description || 'Sin descripción indicada en el catálogo.'}</p>
      {/if}
    </div>

    <AccionInstalacionDetalle {detalle} {contextoInstalacion} />
    <AccionReforzadaDetalle {detalle} contextoReforzado={contextoInstalacion?.reforzado} />

    <section
      class="seguridad"
      class:bloqueado={seguridad.bloqueado}
      class:precaucion={seguridad.clase === 'necesita'}
      aria-label="Revisión de seguridad"
    >
      <div class="seg-linea">
        <Icono nombre="escudo" tamano={16} />
        <strong>Revisión de seguridad · {seguridad.etiqueta}</strong>
      </div>
      <p class="seg-texto">{seguridad.detalle}</p>
      {#if detalle.skillspector}
        <p class="nota mono">
          {#if detalle.skillspector.score !== null}Puntuación {detalle.skillspector.score}/100 · {/if}
          {#if detalle.skillspector.severity}Severidad {detalle.skillspector.severity} · {/if}
          {detalle.skillspector.issueCount} hallazgos
        </p>
      {/if}
      {#if detalle.skillspector?.autorVerificado}
        <p class="seg-alerta">Autor verificado: el detector lo marcó como no instalar; revisa los hallazgos</p>
      {/if}
      {#if hallazgos.length}
        <details use:plegable class="sub-plegable" bind:open={hallazgosAbiertos}>
          <summary>
            <span>Hallazgos publicados ({hallazgos.length})</span>
            <IndicadorDespliegue abierto={hallazgosAbiertos} />
          </summary>
          <ol class="lista-hallazgos">
            {#each hallazgos as hallazgo}
              <li>
                <strong>{hallazgo.titulo}</strong>
                {#if hallazgo.detalle}<p class="texto-hallazgo">{hallazgo.detalle}</p>{/if}
              </li>
            {/each}
          </ol>
        </details>
      {/if}
      {#if (detalle.skillspector?.issueCount ?? 0) > hallazgos.length}
        <p class="nota">aitmpl publica el detalle de {hallazgos.length} de {detalle.skillspector?.issueCount} hallazgos.</p>
      {/if}
      <p class="nota">Revisión automática de terceros (Skillspector); no constituye una garantía de seguridad.</p>
      <p class="nota">{descripcionPolitica(detalle.politica, seguridad.bloqueado)}</p>
    </section>

    <details use:plegable class="plegable" bind:open={archivosAbiertos} aria-label="Contenido de los archivos">
      <summary>
        <span>Archivos ({detalle.archivos.length})</span>
        <IndicadorDespliegue abierto={archivosAbiertos} />
      </summary>
      <div class="plegable-cuerpo">
        <div class="archivos-cabecera">
          <p class="nota">Consultados bajo demanda desde davila7/claude-code-templates (MIT).</p>
          {#if archivoActivo}
            <BotonPagina variante="discreto" tamano="fila" disabled={cargandoArchivo} ocupado={cargandoArchivo} textoOcupado="Actualizando…" onclick={() => cargarArchivo(idDetalle, archivoActivo, true)}>
              Actualizar
            </BotonPagina>
          {/if}
        </div>

        {#if detalle.archivos.length > 1}
          <nav class="selector-archivos" aria-label="Seleccionar archivo">
            {#each detalle.archivos as archivo (archivo.rutaRepo)}
              <button
                type="button"
                class="archivo-btn"
                aria-pressed={archivoActivo === archivo.rutaRepo}
                onclick={() => seleccionarArchivo(archivo.rutaRepo)}
              >
                {archivo.nombre}
              </button>
            {/each}
          </nav>
        {/if}

        {#if cargandoArchivo && !archivoCargado}
          <p class="nota" role="status">Cargando archivo…</p>
        {:else if errorArchivo}
          <div class="aviso-error" role="alert">
            <strong><Icono nombre="alerta" tamano={15} /> No se pudo leer el archivo</strong>
            <span>{errorArchivo}</span>
            <div><BotonPagina variante="suave" tamano="fila" onclick={() => cargarArchivo(idDetalle, archivoActivo, true)}>Reintentar</BotonPagina></div>
          </div>
        {:else if archivoCargado}
          {#if archivoCargado.aviso}<p class="nota alerta">{archivoCargado.aviso}</p>{/if}
          <div class="marco-codigo">
            <p class="codigo-meta mono">
              {archivoCargado.rutaRepo} · {formatearBytes(archivoCargado.bytes)} · <span title={archivoCargado.sha256}>sha256:{archivoCargado.sha256.slice(0, 12)}</span> · {archivoCargado.desdeCache ? 'Caché local' : 'Descargado'} · {formatearFechaUnix(archivoCargado.actualizadoEn)}
            </p>
            <pre class="codigo"><code>{archivoCargado.contenido}</code></pre>
          </div>
        {/if}
      </div>
    </details>

    <details use:plegable class="plegable" bind:open={tecnicoAbierto} aria-label="Descripción y metadatos">
      <summary>
        <span>Datos técnicos y origen</span>
        <IndicadorDespliegue abierto={tecnicoAbierto} />
      </summary>
      <div class="plegable-cuerpo">
        <p class="nota mono">{detalle.path}</p>
        <dl class="metadatos">
          <div><dt>Autor</dt><dd>{textoAutor(detalle.author)}</dd></div>
          <div><dt>Licencia</dt><dd>{textoLicencia(detalle.license)}</dd></div>
          <div><dt>Categoría técnica</dt><dd class="mono">{detalle.category || 'Sin dato'}</dd></div>
          <div><dt>Origen</dt><dd>{detalle.repo || detalle.source || 'Catálogo de aitmpl.com'}</dd></div>
          <div><dt>Versión</dt><dd class="mono">{detalle.version || 'Sin dato'}</dd></div>
          <div><dt>Descargas en el catálogo</dt><dd>{detalle.downloads.toLocaleString('es-CR')}</dd></div>
        </dl>

        {#if detalle.keywords.length}
          <ul class="palabras nota" role="list" aria-label="Etiquetas">
            {#each detalle.keywords as clave (clave)}
              <li>{clave}</li>
            {/each}
          </ul>
        {/if}

        {#if detalle.tipo === 'plugins' && (detalle.source || detalle.installCommand || detalle.contains)}
          <section class="bloque-plugin" aria-label="Detalles del plugin">
            <h4>Información del plugin</h4>
            {#if detalle.source}<p class="nota">Origen declarado: <span class="mono">{detalle.source}</span></p>{/if}
            {#if resumenPlugin.length}
              <dl class="metadatos">
                {#each resumenPlugin as [clave, cantidad] (clave)}
                  <div><dt>{clave}</dt><dd>{cantidad}</dd></div>
                {/each}
              </dl>
            {/if}
            {#if detalle.contains?.elementos.length}
              <ul class="lista-contiene">
                {#each detalle.contains.elementos as item (item)}<li class="mono">{item}</li>{/each}
              </ul>
            {/if}
            {#if detalle.installCommand}
              <p class="nota">Comando publicado en el catálogo (solo lectura)</p>
              <pre class="codigo"><code>{detalle.installCommand}</code></pre>
              <p class="nota">Quimera no ejecuta instaladores externos del catálogo.</p>
            {/if}
          </section>
        {/if}

        <div class="acciones-pie">
          {#if detalle.repoGithub}
            {@const [autorRepo, nombreRepo] = detalle.repoGithub}
            <BotonPagina variante="suave" tamano="fila" onclick={() => abrirGithub(autorRepo, nombreRepo)}>
              <Icono nombre="globo" tamano={15} />
              Abrir {autorRepo}/{nombreRepo}
            </BotonPagina>
          {/if}
          <BotonPagina variante="discreto" tamano="fila" onclick={() => abrirGithub('davila7', 'claude-code-templates')}>
            <Icono nombre="libro" tamano={15} />
            Ver repositorio fuente
          </BotonPagina>
        </div>
        {#if errorEnlace}<p class="nota alerta" role="alert">{errorEnlace}</p>{/if}
      </div>
    </details>
  {/if}
</aside>

<style>
  .detalle { display: grid; gap: 18px; padding: 22px 20px; align-content: start; min-width: 0; color: var(--txt); }
  .cabecera { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .titulo-grupo { display: grid; gap: 4px; min-width: 0; flex: 1; }
  .cabecera > :global(button) { flex: none; white-space: nowrap; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); }
  .alerta { color: var(--hoy-rojo-texto); font-weight: 500; }
  h3 { margin: 0; font: 700 30px/1.05 var(--titulo); letter-spacing: -0.02em; color: var(--hoy-titulo); overflow-wrap: anywhere; }
  h4 { margin: 0; font: 600 14px var(--sans); color: var(--txt); }
  .proposito { display: grid; gap: 6px; }
  .descripcion { margin: 0; font-size: 15px; line-height: 1.5; color: var(--txt); overflow-wrap: anywhere; user-select: text; }
  .nota { margin: 0; font-size: 13px; line-height: 1.45; color: var(--txt2); overflow-wrap: anywhere; }
  .seguridad { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); }
  .seg-linea { display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--txt); }
  .seguridad.bloqueado .seg-linea, .seguridad.precaucion .seg-linea, .seg-alerta { color: var(--hoy-rojo-texto); }
  .seg-texto, .seg-alerta { margin: 0; font-size: 13px; line-height: 1.45; }
  .sub-plegable summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-size: 13px; font-weight: 600; color: var(--txt); cursor: default; }
  .sub-plegable summary::-webkit-details-marker { display: none; }
  .lista-hallazgos { margin: 8px 0 0; padding-inline-start: 18px; display: grid; gap: 6px; font-size: 13px; }
  .texto-hallazgo { margin: 2px 0 0; color: var(--txt2); white-space: pre-wrap; overflow-wrap: anywhere; }
  .plegable { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .plegable summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-size: 14px; font-weight: 600; color: var(--txt); cursor: default; }
  .plegable summary::-webkit-details-marker { display: none; }
  .plegable-cuerpo { display: grid; gap: 12px; margin-top: 12px; }
  .archivos-cabecera { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px; }
  .selector-archivos { display: flex; flex-wrap: wrap; gap: 6px; }
  .archivo-btn { padding: 4px 10px; border: 0; border-radius: 14px; background: var(--hoy-suave); color: var(--txt2); font: 500 13px var(--sans); }
  .archivo-btn[aria-pressed='true'] { background: var(--hoy-suave-hover); color: var(--hoy-titulo); font-weight: 600; }
  .marco-codigo { display: grid; gap: 6px; padding: 10px 12px; border-radius: 10px; background: var(--hoy-fondo); }
  .codigo-meta { margin: 0; font-size: 13px; color: var(--txt3); overflow-wrap: anywhere; }
  .codigo { margin: 0; max-height: 22rem; overflow: auto; color: var(--txt); font: 400 13px/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .metadatos { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr)); gap: 10px 14px; margin: 0; }
  .metadatos > div { display: grid; gap: 2px; }
  dt { font-size: 13px; color: var(--txt3); }
  dd { margin: 0; font-size: 14px; font-weight: 600; color: var(--txt); overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .bloque-plugin { display: grid; gap: 8px; }
  .lista-contiene { margin: 0; padding-inline-start: 18px; font-size: 13px; color: var(--txt2); max-height: 8rem; overflow: auto; }
  .palabras { display: flex; flex-wrap: wrap; gap: 4px 12px; padding: 0; list-style: none; }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 8px; }
  .silueta { display: grid; gap: 10px; }
  .silueta i { display: block; height: 18px; border-radius: 8px; background: var(--hoy-suave); }
  .aviso-error { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); font-size: 13px; }
  .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); }
</style>
