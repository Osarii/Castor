<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import ResumenAnalisisReforzado from './ResumenAnalisisReforzado.svelte';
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
  } from './instalacionModelo';
  import type { DetalleReforzado, ElementoReforzado } from './reforzadoModelo';

  let {
    detalle,
    cargando = false,
    error = '',
    preparandoActualizacion = false,
    operando = false,
    alCerrar,
    alReintentar,
    alSolicitarActivacion,
    alDesactivar,
    alActualizar,
    alQuitar,
  }: {
    detalle: DetalleReforzado | null;
    cargando?: boolean;
    error?: string;
    preparandoActualizacion?: boolean;
    operando?: boolean;
    alCerrar: () => void;
    alReintentar: () => void;
    alSolicitarActivacion: (elemento: ElementoReforzado) => void;
    alDesactivar: (id: string) => void;
    alActualizar: (id: string) => void;
    alQuitar: (id: string) => void;
  } = $props();

  let rutaActiva = $state('');
  let confirmandoQuitar = $state(false);

  $effect(() => {
    const id = detalle?.elemento.id ?? '';
    const primera = detalle?.archivos[0]?.rutaRelativa ?? '';
    untrack(() => {
      rutaActiva = id ? primera : '';
      confirmandoQuitar = false;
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

<aside class="detalle-reforzado tarjeta" aria-label="Detalle del MCP o plugin instalado">
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if elemento}
        <div class="etiquetas">
          <PastillaCategoria texto={nombreTipoSingular(elemento.tipo)} />
          <span class={`pil ${elemento.activo ? 'trabajando' : 'necesita'}`}>
            {elemento.activo ? 'Activo (Claude aislado)' : 'Apagado'}
          </span>
          <span class={`pil ${seguridad.clase}`}>{seguridad.etiqueta}</span>
        </div>
        <h3>{elemento.name}</h3>
        <p class="ruta mono">{elemento.path}</p>
      {:else}
        <h3>MCP / Plugin instalado</h3>
      {/if}
    </div>
    <button type="button" class="b chico fantasma" onclick={alCerrar} aria-label="Cerrar detalle">
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  {#if cargando && !detalle}
    <div class="esqueleto" role="status" aria-label="Leyendo archivos instalados">
      <i></i><i></i><i></i>
    </div>
  {:else if error}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo leer el elemento local</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={alReintentar}>Reintentar</button>
    </div>
  {:else if detalle && elemento}
    <section class="bloque" aria-label="Descripción, origen y versión">
      <p>{elemento.description || 'Sin descripción indicada.'}</p>
      <dl class="metadatos">
        <div><dt>Origen aprobado</dt><dd>{elemento.fuenteRepo}</dd></div>
        <div><dt>Versión declarada</dt><dd>{elemento.version || 'Sin dato'}</dd></div>
      </dl>
    </section>
    <section class="integridad" class:alerta={!todosIntegros} aria-label="Integridad y estado">
      <div class="linea-integridad">
        <Icono nombre={todosIntegros ? 'escudo' : 'alerta'} />
        <strong>Integridad local</strong>
        <span class={`pil ${todosIntegros ? 'trabajando' : 'error'}`}>
          {todosIntegros ? 'SHA-256 verificado' : 'Archivo alterado'}
        </span>
      </div>
      <p class="nota">
        Ubicación: <span class="mono">{detalle.ubicacion}</span>. {NOTA_ALMACENAMIENTO_QUIMERA}
      </p>
      <dl class="metadatos">
        <div><dt>Commit fijado</dt><dd class="mono" title={elemento.commitSha}>{formatearCommitCorto(elemento.commitSha)}</dd></div>
        <div><dt>Huella SHA-256</dt><dd class="mono" title={elemento.sha256Total}>{formatearShaCorto(elemento.sha256Total)}</dd></div>
        <div><dt>Licencia</dt><dd>{textoLicencia(elemento.license)}</dd></div>
        <div><dt>Autor</dt><dd>{textoAutor(elemento.author)}</dd></div>
        <div><dt>Actualizado</dt><dd>{formatearFechaUnix(elemento.actualizadoEn)}</dd></div>
        <div><dt>Activado</dt><dd>{elemento.activadoEn ? formatearFechaUnix(elemento.activadoEn) : 'Apagado'}</dd></div>
      </dl>
    </section>

    <section class="bloque" aria-label="Acciones">
      <div class="acciones">
        {#if elemento.activo}
          <button type="button" class="b chico peligro" disabled={operando || preparandoActualizacion} onclick={() => alDesactivar(elemento.id)}>
            <Icono nombre="candado" />
            Desactivar
          </button>
        {:else if elemento.analisis.tieneContenidoActivable && todosIntegros}
          <button type="button" class="b chico primario" disabled={operando || preparandoActualizacion} onclick={() => alSolicitarActivacion(elemento)}>
            <Icono nombre="escudo" />
            Activar (2.ª confirmación)
          </button>
        {/if}

        <button type="button" class="b chico" disabled={operando || preparandoActualizacion} onclick={() => alActualizar(elemento.id)}>
          <Icono nombre="girando" clase={preparandoActualizacion ? 'gira' : ''} />
          {preparandoActualizacion ? 'Comprobando…' : 'Actualizar'}
        </button>

        {#if confirmandoQuitar}
          <span class="grupo-confirmar">
            <button type="button" class="b chico peligro" disabled={operando} onclick={() => alQuitar(elemento.id)}>
              Confirmar quitar
            </button>
            <button type="button" class="b chico fantasma" disabled={operando} onclick={() => { confirmandoQuitar = false; }}>
              Cancelar
            </button>
          </span>
        {:else}
          <button type="button" class="b chico peligro" disabled={operando || preparandoActualizacion} onclick={() => { confirmandoQuitar = true; }}>
            <Icono nombre="cerrar" />
            Quitar
          </button>
        {/if}
      </div>
      <p class="nota">Actualizar descarga el commit más reciente, reinicia a apagado y exige aprobar de nuevo.</p>
    </section>

    <section class="bloque" aria-label="Análisis de ejecución, red y bloqueo">
      <ResumenAnalisisReforzado analisis={elemento.analisis} compacto />
    </section>

    <section class="bloque" aria-label="Archivos locales">
      <h4>Archivos locales ({detalle.archivos.length} · {formatearBytes(elemento.bytesTotales)})</h4>
      {#if detalle.archivos.length > 1}
        <nav class="selector-archivos" aria-label="Seleccionar archivo">
          {#each detalle.archivos as arch (arch.rutaRelativa)}
            <button
              type="button"
              class="b chico"
              aria-pressed={archivoActual?.rutaRelativa === arch.rutaRelativa}
              onclick={() => { rutaActiva = arch.rutaRelativa; }}
            >
              <Icono nombre="codigo" />
              {arch.rutaRelativa}
            </button>
          {/each}
        </nav>
      {/if}
      {#if archivoActual}
        <div class="marco-codigo">
          <div class="archivo-meta mono">
            <span>{archivoActual.rutaRelativa}</span>
            <span>{formatearBytes(archivoActual.bytes)}</span>
            <span class={`pil ${archivoActual.integro ? 'trabajando' : 'error'}`}>
              {archivoActual.integro ? 'Íntegro' : 'Modificado localmente'}
            </span>
          </div>
          <pre class="codigo"><code>{archivoActual.contenido}</code></pre>
        </div>
      {/if}
    </section>
  {/if}
</aside>

<style>
  .detalle-reforzado { display: grid; gap: 0.85rem; padding: 1rem; align-content: start; min-width: 0; }
  .cabecera { display: flex; align-items: start; justify-content: space-between; gap: 0.75rem; }
  .titulo-grupo { display: grid; gap: 0.3rem; min-width: 0; }
  .etiquetas { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  h3, h4, p, dl, dd { margin: 0; }
  h3 { font-size: 1.0625rem; font-weight: 650; overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .ruta { font-size: var(--f-etiqueta); color: var(--txt3); overflow-wrap: anywhere; }
  .bloque { display: grid; gap: 0.6rem; padding-top: 0.75rem; border-top: 1px solid var(--linea); min-width: 0; }
  .integridad { display: grid; gap: 0.55rem; padding: 0.75rem 0.85rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); min-width: 0; }
  .integridad.alerta { border-color: color-mix(in srgb, var(--rojo) 45%, var(--linea)); background: var(--rojof); }
  .linea-integridad { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; }
  .linea-integridad :global(.ic) { color: var(--ok); flex: none; }
  .integridad.alerta .linea-integridad :global(.ic) { color: var(--rojo); }
  .metadatos { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 8.5rem), 1fr)); gap: 0.5rem 0.75rem; font-size: var(--f-sec); }
  .metadatos > div { display: grid; gap: 0.15rem; min-width: 0; }
  dt { font-size: var(--f-etiqueta); color: var(--txt3); }
  dd { color: var(--txt); font-weight: 550; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .acciones, .selector-archivos { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; }
  .selector-archivos .b { max-width: 100%; overflow: hidden; text-overflow: ellipsis; }
  .codigo {
    margin: 0; padding: 0.7rem; max-height: 20rem; overflow: auto;
    color: var(--txt); font: 400 0.75rem/1.5 var(--mono);
    white-space: pre-wrap; overflow-wrap: anywhere; user-select: text;
  }
  @container biblioteca (max-width: 520px) { .detalle-reforzado { padding: 0.85rem; } }
</style>
