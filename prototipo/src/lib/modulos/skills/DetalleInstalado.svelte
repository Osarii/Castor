<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import {
    formatearBytes,
    formatearFechaUnix,
    insigniaSeguridad,
    nombreTipoSingular,
    textoAutor,
    textoLicencia,
  } from './catalogoModelo';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    formatearCommitCorto,
    formatearShaCorto,
    type DetalleInstalado,
  } from './instalacionModelo';

  let {
    detalle,
    cargando = false,
    error = '',
    preparandoActualizacion = false,
    quitando = false,
    alCerrar,
    alReintentar,
    alActualizar,
    alQuitar,
  }: {
    detalle: DetalleInstalado | null;
    cargando?: boolean;
    error?: string;
    preparandoActualizacion?: boolean;
    quitando?: boolean;
    alCerrar: () => void;
    alReintentar: () => void;
    alActualizar: (id: string) => void;
    alQuitar: (id: string) => void;
  } = $props();

  let rutaActiva = $state('');
  let confirmandoQuitar = $state(false);
  let tecnicoAbierto = $state(true);
  let archivosAbiertos = $state(true);

  $effect(() => {
    const id = detalle?.elemento.id ?? '';
    const primera = detalle?.archivos[0]?.rutaRelativa ?? '';
    untrack(() => {
      rutaActiva = primera;
      confirmandoQuitar = false;
      if (!id) rutaActiva = '';
    });
  });

  const elemento = $derived(detalle?.elemento ?? null);
  const seguridad = $derived(insigniaSeguridad(elemento?.skillspector));
  const todosIntegros = $derived(
    detalle ? detalle.archivos.length > 0 && detalle.archivos.every(a => a.integro) : true,
  );
  const archivoActual = $derived(
    detalle?.archivos.find(a => a.rutaRelativa === rutaActiva) ?? detalle?.archivos[0] ?? null,
  );
</script>

<aside class="detalle-instalado" aria-label="Detalle del elemento instalado">
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if elemento}
        <p class="contexto">
          {nombreTipoSingular(elemento.tipo)} · {elemento.category} · <span class:alerta={seguridad.bloqueado || seguridad.clase === 'necesita'}>{seguridad.etiqueta}</span>
        </p>
        <h3>{elemento.name}</h3>
      {:else}
        <h3>Elemento instalado</h3>
      {/if}
    </div>
    <BotonPagina variante="discreto" tamano="fila" onclick={alCerrar} aria-label="Cerrar detalle instalado">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  {#if cargando && !detalle}
    <div class="silueta" role="status" aria-label="Leyendo archivos instalados">
      <i></i><i></i><i></i>
    </div>
  {:else if error}
    <div class="aviso-error" role="alert">
      <strong><Icono nombre="alerta" tamano={15} /> No se pudo leer la instalación local</strong>
      <span>{error}</span>
      <div><BotonPagina variante="suave" tamano="fila" onclick={alReintentar}>Reintentar</BotonPagina></div>
    </div>
  {:else if detalle && elemento}
    <p class="descripcion">{elemento.description || 'Sin descripción indicada.'}</p>

    <section class="acciones" aria-label="Acciones del elemento instalado">
      <BotonPagina
        variante="lleno"
        tamano="portada"
        disabled={preparandoActualizacion || quitando}
        ocupado={preparandoActualizacion}
        textoOcupado="Buscando cambios…"
        onclick={() => alActualizar(elemento.id)}
      >
        Buscar actualización
      </BotonPagina>

      {#if confirmandoQuitar}
        <div class="grupo-confirmar">
          <BotonPagina variante="suave" tamano="fila" disabled={quitando} ocupado={quitando} textoOcupado="Quitando…" onclick={() => alQuitar(elemento.id)}>
            Confirmar quitar
          </BotonPagina>
          <BotonPagina variante="discreto" tamano="fila" disabled={quitando} onclick={() => { confirmandoQuitar = false; }}>
            Cancelar
          </BotonPagina>
        </div>
      {:else}
        <BotonPagina variante="suave" tamano="portada" disabled={preparandoActualizacion || quitando} onclick={() => { confirmandoQuitar = true; }}>
          Quitar del proyecto
        </BotonPagina>
      {/if}
    </section>
    <p class="nota">Actualizar descarga el commit más reciente y te pide aprobar de nuevo todos los archivos.</p>

    <section class="integridad" class:alerta-bloque={!todosIntegros} aria-label="Integridad y fijación">
      <div class="linea-integridad">
        <Icono nombre={todosIntegros ? 'escudo' : 'alerta'} tamano={16} />
        <strong>Integridad local · {todosIntegros ? 'SHA-256 verificado' : 'Archivo alterado'}</strong>
      </div>
      <p class="nota">Se aprobó la copia de los archivos de este elemento al proyecto.</p>
    </section>

    <details use:plegable class="plegable" bind:open={archivosAbiertos} aria-label="Archivos locales instalados">
      <summary>
        <span>Archivos locales ({detalle.archivos.length} · {formatearBytes(elemento.bytesTotales)})</span>
        <IndicadorDespliegue abierto={archivosAbiertos} />
      </summary>
      <div class="plegable-cuerpo">
        {#if detalle.archivos.length > 1}
          <nav class="selector-archivos" aria-label="Seleccionar archivo instalado">
            {#each detalle.archivos as arch (arch.rutaRelativa)}
              <button
                type="button"
                class="archivo-btn"
                aria-pressed={archivoActual?.rutaRelativa === arch.rutaRelativa}
                onclick={() => { rutaActiva = arch.rutaRelativa; }}
              >
                {arch.rutaRelativa}
              </button>
            {/each}
          </nav>
        {/if}

        {#if archivoActual}
          <div class="marco-codigo">
            <p class="codigo-meta mono">
              {archivoActual.rutaRelativa} · {formatearBytes(archivoActual.bytes)} · <span title={archivoActual.sha256}>sha256:{formatearShaCorto(archivoActual.sha256)}</span> ·
              <span class:alerta={!archivoActual.integro} class:ok={archivoActual.integro}>
                {archivoActual.integro ? 'Íntegro' : 'Modificado localmente'}
              </span>
            </p>
            <pre class="codigo"><code>{archivoActual.contenido}</code></pre>
          </div>
        {/if}
      </div>
    </details>

    <details use:plegable class="plegable" bind:open={tecnicoAbierto} aria-label="Descripción, origen y versión">
      <summary>
        <span>Datos técnicos y fijación</span>
        <IndicadorDespliegue abierto={tecnicoAbierto} />
      </summary>
      <div class="plegable-cuerpo">
        <p class="nota">Ubicación: <span class="mono">{detalle.ubicacion}</span>. {NOTA_ALMACENAMIENTO_QUIMERA}</p>
        <p class="nota mono">{elemento.path}</p>
        <dl class="metadatos">
          <div><dt>Origen aprobado</dt><dd>{elemento.fuenteRepo}</dd></div>
          <div><dt>Versión declarada</dt><dd>{elemento.version || 'Sin dato'}</dd></div>
          <div><dt>Commit fijado</dt><dd class="mono" title={elemento.commitSha}>{formatearCommitCorto(elemento.commitSha)}{elemento.commitFecha ? ` · ${elemento.commitFecha.slice(0, 10)}` : ''}</dd></div>
          <div><dt>Huella SHA-256</dt><dd class="mono" title={elemento.sha256Total}>{formatearShaCorto(elemento.sha256Total)}</dd></div>
          <div><dt>Licencia</dt><dd>{textoLicencia(elemento.license)}</dd></div>
          <div><dt>Autor</dt><dd>{textoAutor(elemento.author)}</dd></div>
          <div><dt>Instalado</dt><dd>{formatearFechaUnix(elemento.instaladoEn)}</dd></div>
          <div><dt>Última actualización</dt><dd>{formatearFechaUnix(elemento.actualizadoEn)}</dd></div>
        </dl>
      </div>
    </details>
  {/if}
</aside>

<style>
  .detalle-instalado { display: grid; gap: 18px; padding: 22px 20px; align-content: start; min-width: 0; color: var(--txt); }
  .cabecera { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .titulo-grupo { display: grid; gap: 4px; min-width: 0; flex: 1; }
  .cabecera > :global(button) { flex: none; white-space: nowrap; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); }
  .alerta { color: var(--hoy-rojo-texto); font-weight: 500; }
  .ok { color: var(--hoy-verde); font-weight: 500; }
  h3 { margin: 0; font: 700 30px/1.05 var(--titulo); letter-spacing: -0.02em; color: var(--hoy-titulo); overflow-wrap: anywhere; }
  .descripcion { margin: 0; font-size: 15px; line-height: 1.5; color: var(--txt); overflow-wrap: anywhere; }
  .acciones { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .grupo-confirmar { display: inline-flex; flex-wrap: wrap; gap: 6px; }
  .nota { margin: 0; font-size: 13px; line-height: 1.45; color: var(--txt2); overflow-wrap: anywhere; }
  .integridad { display: grid; gap: 6px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); }
  .linea-integridad { display: flex; align-items: center; gap: 8px; font-size: 14px; }
  .integridad.alerta-bloque .linea-integridad { color: var(--hoy-rojo-texto); }
  .plegable { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .plegable summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-size: 14px; font-weight: 600; color: var(--txt); cursor: default; }
  .plegable summary::-webkit-details-marker { display: none; }
  .plegable-cuerpo { display: grid; gap: 12px; margin-top: 12px; }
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
  .silueta { display: grid; gap: 10px; }
  .silueta i { display: block; height: 18px; border-radius: 8px; background: var(--hoy-suave); }
  .aviso-error { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); font-size: 13px; }
  .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); }
</style>
