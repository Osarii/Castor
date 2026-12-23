<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import MostrarBloqueadas from './MostrarBloqueadas.svelte';
  import TarjetaCatalogo from './TarjetaCatalogo.svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import type { ContextoInstalacionUi } from './instalacionModelo';
  import {
    formatearFechaDato,
    formatearNumero,
    insigniaOrigenEmpresa,
    mensajeComponentesEmpresa,
    resumenConteosEmpresa,
    resumirFuenteFecha,
    urlExternaSegura,
    type DetalleEmpresa,
  } from './rankingsModelo';
  import { servicioRankings } from './rankingsServicio';
  import { inicialesEmpresa } from './rankingsUi';

  let {
    detalle,
    cargando = false,
    error = '',
    elementoActivoId = null,
    contextoInstalacion,
    alCerrar,
    alReintentar,
    alSeleccionarComponente,
    mostrarBloqueadas,
    alCambiarBloqueadas,
  }: {
    detalle: DetalleEmpresa | null;
    cargando?: boolean;
    error?: string;
    elementoActivoId?: string | null;
    contextoInstalacion?: ContextoInstalacionUi;
    alCerrar: () => void;
    alReintentar: () => void;
    mostrarBloqueadas: boolean;
    alCambiarBloqueadas: (activo: boolean) => void;
    alSeleccionarComponente: (id: string) => void;
  } = $props();

  let abriendoUrl = $state<string | null>(null);
  let errorEnlace = $state('');
  let tecnicoAbierto = $state(false);
  let refsAbiertas = $state(false);

  const empresa = $derived(detalle?.empresa ?? null);
  const insigniaOrigen = $derived(empresa ? insigniaOrigenEmpresa(empresa.official, empresa.componentesOficiales, empresa.componentesComunidad) : null);
  const metadatos = $derived(detalle ? resumirFuenteFecha(detalle) : null);
  const conteos = $derived(empresa ? resumenConteosEmpresa(empresa.counts) : []);
  const estadoComponentes = $derived(
    empresa
      ? mensajeComponentesEmpresa(
          empresa.estadoComponentes,
          empresa.componentesDeclarados,
          empresa.componentesResueltos,
        )
      : null,
  );
  const urlSitio = $derived.by(() => {
    const u = urlExternaSegura(empresa?.website);
    return u && u.startsWith('https://') ? u : null;
  });
  const urlGithub = $derived.by(() => {
    const u = urlExternaSegura(empresa?.githubUrl);
    return u && u.startsWith('https://') ? u : null;
  });

  function estadoInstalacionComponente(id: string): 'instalado' | 'activo' | 'apagado' | null {
    if (contextoInstalacion?.instaladosPorId[id]) return 'instalado';
    const ref = contextoInstalacion?.reforzado?.reforzadosPorId[id];
    if (ref) return ref.activo ? 'activo' : 'apagado';
    return null;
  }

  async function abrirExterno(url: string) {
    if (abriendoUrl) return;
    abriendoUrl = url;
    errorEnlace = '';
    try {
      await servicioRankings().abrirUrlEmpresa(url);
    } catch (e) {
      errorEnlace = limpiarErrorBiblioteca(e, 'No se pudo abrir el enlace externo.');
    } finally {
      abriendoUrl = null;
    }
  }
</script>

<aside class="detalle-empresa" aria-label="Detalle de empresa">
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if empresa && insigniaOrigen}
        <p class="contexto" title={insigniaOrigen.detalle}>{insigniaOrigen.etiqueta} · {empresa.slug}</p>
        <div class="identidad">
          <span class="monograma" class:oficial={empresa.official} aria-hidden="true">
            {inicialesEmpresa(empresa.name)}
          </span>
          <h3>{empresa.name}</h3>
        </div>
      {:else}
        <h3>Detalle de empresa</h3>
      {/if}
    </div>
    <BotonPagina variante="discreto" tamano="fila" onclick={alCerrar} aria-label="Cerrar detalle de empresa">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  {#if cargando && !detalle}
    <div class="silueta" role="status" aria-label="Cargando detalle de empresa">
      <i></i><i></i><i></i>
    </div>
  {:else if error}
    <div class="aviso-error" role="alert">
      <strong><Icono nombre="alerta" tamano={15} /> No se pudo cargar la empresa</strong>
      <span>{error}</span>
      <div><BotonPagina variante="suave" tamano="fila" onclick={alReintentar}>Reintentar</BotonPagina></div>
    </div>
  {:else if detalle && empresa && insigniaOrigen && metadatos && estadoComponentes}
    {#if cargando}
      <p class="nota" role="status">Actualizando datos de la empresa…</p>
    {/if}

    <p class="descripcion">{empresa.description || 'Sin descripción indicada en el catálogo.'}</p>

    {#if urlSitio || urlGithub}
      <div class="enlaces">
        {#if urlSitio}
          <BotonPagina variante="suave" tamano="fila" disabled={abriendoUrl !== null} title={urlSitio} onclick={() => void abrirExterno(urlSitio)}>
            <Icono nombre="globo" tamano={15} />
            {abriendoUrl === urlSitio ? 'Abriendo…' : 'Sitio web'}
          </BotonPagina>
        {/if}
        {#if urlGithub}
          <BotonPagina variante="suave" tamano="fila" disabled={abriendoUrl !== null} title={urlGithub} onclick={() => void abrirExterno(urlGithub)}>
            <Icono nombre="codigo" tamano={15} />
            {abriendoUrl === urlGithub ? 'Abriendo…' : 'GitHub'}
          </BotonPagina>
        {/if}
      </div>
      {#if errorEnlace}
        <p class="error" role="alert">{errorEnlace}</p>
      {/if}
    {/if}

    <section class="bloque" aria-label="Componentes de la empresa">
      <div class="comp-cabecera">
        <h4>Componentes</h4>
        <span class="nota" class:disponible={estadoComponentes.disponibles}>{estadoComponentes.etiqueta}</span>
      </div>
      <p class="nota">{estadoComponentes.detalle}</p>
      <MostrarBloqueadas cantidad={detalle.bloqueadas ?? 0} activo={mostrarBloqueadas} alCambiar={alCambiarBloqueadas} />

      {#if empresa.estadoComponentes !== 'no_disponibles' && detalle.componentes.length > 0}
        <ul class="lista-componentes">
          {#each detalle.componentes as comp (comp.id)}
            <TarjetaCatalogo
              nombre={comp.name}
              archivosCantidad={comp.archivosCantidad}
              bytesTotales={comp.bytesTotales}
              tipo={comp.tipo}
              resumen={comp.resumenEs ?? comp.descriptionCorta}
              skillspector={comp.skillspector}
              descargas={comp.downloads}
              estadoProyecto={estadoInstalacionComponente(comp.id)}
              activo={elementoActivoId === comp.id}
              alAbrir={() => alSeleccionarComponente(comp.id)}
            />
          {/each}
        </ul>
      {/if}

      {#if detalle.componentesNoResueltos.length > 0}
        <details use:plegable class="plegable" bind:open={refsAbiertas}>
          <summary>
            <span>Referencias sin coincidencia exacta ({detalle.componentesNoResueltos.length})</span>
            <IndicadorDespliegue abierto={refsAbiertas} />
          </summary>
          <ul class="no-resueltos">
            {#each detalle.componentesNoResueltos as referencia, idx (`${idx}-${referencia}`)}
              <li class="mono">{referencia}</li>
            {/each}
          </ul>
        </details>
      {/if}
    </section>

    <details use:plegable class="plegable" bind:open={tecnicoAbierto} aria-label="Origen y fuente del dato">
      <summary>
        <span>Datos técnicos y fuente</span>
        <IndicadorDespliegue abierto={tecnicoAbierto} />
      </summary>
      <div class="tecnico">
        <p class="nota">{insigniaOrigen.detalle}</p>
        <p class="nota">
          Fuente: <strong>{metadatos.nombreFuente}</strong> · Fecha del dato:
          <strong>{metadatos.fechaTexto}</strong> · {metadatos.desdeCache ? 'Caché local' : 'Actualizado'}.
        </p>
        <p class="nota">{metadatos.alcanceCifras}</p>
        {#if detalle.aviso}<p class="nota aviso">{detalle.aviso}</p>{/if}

        <dl class="metricas" aria-label="Resumen de la empresa">
          <div><dt>Instalaciones en catálogo</dt><dd>{formatearNumero(empresa.installs)}</dd></div>
          <div><dt>Componentes reportados</dt><dd>{formatearNumero(empresa.totalComponentes)}</dd></div>
          <div><dt>Último añadido</dt><dd>{empresa.lastAdded ? formatearFechaDato(empresa.lastAdded, detalle.actualizadoEn) : 'Sin dato'}</dd></div>
        </dl>
        {#if conteos.length}
          <dl class="metricas" aria-label="Distribución por tipo">
            {#each conteos as conteo (conteo.tipo)}
              <div><dt>{conteo.nombre}</dt><dd>{formatearNumero(conteo.cantidad)}</dd></div>
            {/each}
          </dl>
        {/if}
      </div>
    </details>
  {/if}
</aside>

<style>
  .detalle-empresa { display: grid; gap: 18px; padding: 22px 20px; align-content: start; min-width: 0; color: var(--txt); }
  .cabecera { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .titulo-grupo { display: grid; gap: 6px; min-width: 0; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); overflow-wrap: anywhere; }
  .identidad { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .monograma { display: grid; place-items: center; width: 36px; height: 36px; flex: none; border-radius: 10px; background: var(--hoy-suave); color: var(--txt); font: 700 13px/1 var(--titulo); }
  .monograma.oficial { background: var(--hoy-suave-hover); color: var(--hoy-titulo); }
  h3 { margin: 0; font: 700 28px/1.08 var(--titulo); color: var(--hoy-titulo); overflow-wrap: anywhere; }
  h4 { margin: 0; font: 600 16px/1.2 var(--sans); color: var(--txt); }
  .descripcion { margin: 0; font-size: 15px; line-height: 1.5; color: var(--txt); overflow-wrap: anywhere; }
  .enlaces { display: flex; flex-wrap: wrap; gap: 8px; }
  .bloque { display: grid; gap: 10px; padding-top: 14px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); min-width: 0; }
  .comp-cabecera { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 8px; }
  .nota { margin: 0; font-size: 13px; line-height: 1.45; color: var(--txt2); overflow-wrap: anywhere; }
  .nota.disponible { color: var(--hoy-verde); font-weight: 500; }
  .nota.aviso, .error { color: var(--hoy-rojo-texto); font-size: 13px; margin: 0; }
  .lista-componentes { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .plegable { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); }
  .plegable summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; color: var(--txt2); cursor: default; }
  .plegable summary::-webkit-details-marker { display: none; }
  .plegable summary:hover { color: var(--txt); }
  .tecnico { display: grid; gap: 10px; margin-top: 10px; }
  .metricas { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr)); gap: 10px 14px; margin: 0; }
  .metricas > div { display: grid; gap: 2px; }
  dt { font-size: 13px; color: var(--txt3); }
  dd { margin: 0; font-size: 14px; font-weight: 600; color: var(--txt); font-variant-numeric: tabular-nums; }
  .no-resueltos { margin: 8px 0 0; padding-inline-start: 18px; display: grid; gap: 4px; font-size: 13px; max-height: 10rem; overflow: auto; }
  .silueta { display: grid; gap: 10px; }
  .silueta i { display: block; height: 18px; border-radius: 8px; background: var(--hoy-suave); }
  .aviso-error { display: grid; gap: 8px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fondo); font-size: 13px; }
  .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); }
</style>
