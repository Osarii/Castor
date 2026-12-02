<script lang="ts">
  import { plegable, suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    insigniaSeguridad,
    nombreTipoSingular,
    type ResumenElemento,
  } from './catalogoModelo';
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
  }: {
    detalle: DetalleEmpresa | null;
    cargando?: boolean;
    error?: string;
    elementoActivoId?: string | null;
    contextoInstalacion?: ContextoInstalacionUi;
    alCerrar: () => void;
    alReintentar: () => void;
    alSeleccionarComponente: (id: string) => void;
  } = $props();

  let abriendoUrl = $state<string | null>(null);
  let errorEnlace = $state('');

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

  function textoSeguridadComponente(comp: ResumenElemento) {
    return insigniaSeguridad(comp.skillspector);
  }

  function estadoInstalacionComponente(id: string): { etiqueta: string; clase: string } | null {
    if (contextoInstalacion?.instaladosPorId[id]) {
      return { etiqueta: 'Instalado', clase: 'trabajando' };
    }
    const ref = contextoInstalacion?.reforzado?.reforzadosPorId[id];
    if (ref) {
      return ref.activo
        ? { etiqueta: 'Activo', clase: 'trabajando' }
        : { etiqueta: 'Apagado', clase: 'necesita' };
    }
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

<aside class="detalle-empresa tarjeta" aria-label="Detalle de empresa" in:suave>
  <header class="cabecera">
    <div class="titulo-grupo">
      {#if empresa && insigniaOrigen}
        <div class="identidad">
          <span
            class="monograma"
            class:oficial={empresa.official}
            aria-hidden="true"
          >
            {inicialesEmpresa(empresa.name)}
          </span>
          <div class="titulos">
            <div class="etiquetas">
              <span class={`pil ${insigniaOrigen.clase}`} title={insigniaOrigen.detalle}>
                {insigniaOrigen.etiqueta}
              </span>
              <span class="slug mono">{empresa.slug}</span>
            </div>
            <h3>{empresa.name}</h3>
          </div>
        </div>
      {:else}
        <h3>Detalle de empresa</h3>
      {/if}
    </div>
    <button type="button" class="b chico fantasma" onclick={alCerrar} aria-label="Cerrar detalle de empresa">
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  {#if cargando && !detalle}
    <div class="esqueleto" role="status" aria-label="Cargando detalle de empresa">
      <i></i><i></i><i></i>
    </div>
  {:else if error}
    <div class="banda" role="alert" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo cargar la empresa</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={alReintentar}>Reintentar</button>
    </div>
  {:else if detalle && empresa && insigniaOrigen && metadatos && estadoComponentes}
    {#if cargando}
      <p class="nota" role="status">Actualizando datos de la empresa…</p>
    {/if}

    <section class="origen" aria-label="Origen y fuente del dato">
      <p class="detalle-origen">{insigniaOrigen.detalle}</p>
      <p class="nota">
        Fuente: <strong class="mono">{metadatos.nombreFuente}</strong> · Fecha del dato:
        <strong>{metadatos.fechaTexto}</strong> · {metadatos.desdeCache ? 'Caché local' : 'Actualizado'}.
      </p>
      <p class="nota">{metadatos.alcanceCifras}</p>
      {#if detalle.aviso}
        <p class="nota aviso-texto">{detalle.aviso}</p>
      {/if}
    </section>

    <section class="bloque" aria-label="Resumen de la empresa">
      <p class="descripcion">{empresa.description || 'Sin descripción indicada en el catálogo.'}</p>

      <dl class="metricas">
        <div>
          <dt>Instalaciones en catálogo</dt>
          <dd class="mono">{formatearNumero(empresa.installs)}</dd>
        </div>
        <div>
          <dt>Componentes reportados</dt>
          <dd class="mono">{formatearNumero(empresa.totalComponentes)}</dd>
        </div>
        <div>
          <dt>Último añadido</dt>
          <dd>{empresa.lastAdded ? formatearFechaDato(empresa.lastAdded, detalle.actualizadoEn) : 'Sin dato'}</dd>
        </div>
      </dl>

      {#if urlSitio || urlGithub}
        <div class="enlaces">
          {#if urlSitio}
            <button
              type="button"
              class="b chico"
              disabled={abriendoUrl !== null}
              title={urlSitio}
              onclick={() => void abrirExterno(urlSitio)}
            >
              <Icono nombre="globo" />
              {abriendoUrl === urlSitio ? 'Abriendo…' : 'Sitio web'}
            </button>
          {/if}
          {#if urlGithub}
            <button
              type="button"
              class="b chico"
              disabled={abriendoUrl !== null}
              title={urlGithub}
              onclick={() => void abrirExterno(urlGithub)}
            >
              <Icono nombre="codigo" />
              {abriendoUrl === urlGithub ? 'Abriendo…' : 'GitHub'}
            </button>
          {/if}
        </div>
        {#if errorEnlace}
          <p class="ayuda mal" role="alert" transition:suave|global>{errorEnlace}</p>
        {/if}
      {/if}
    </section>

    {#if conteos.length > 0}
      <section class="bloque" aria-label="Distribución por tipo">
        <h4>Conteos declarados por tipo</h4>
        <dl class="metricas">
          {#each conteos as conteo (conteo.tipo)}
            <div>
              <dt>{conteo.nombre}</dt>
              <dd class="mono">{formatearNumero(conteo.cantidad)}</dd>
            </div>
          {/each}
        </dl>
      </section>
    {/if}

    <section class="bloque" aria-label="Componentes de la empresa">
      <div class="comp-cabecera">
        <h4>Componentes</h4>
        <span class={`pil ${estadoComponentes.disponibles ? 'trabajando' : 'hecha'}`}>
          {estadoComponentes.etiqueta}
        </span>
      </div>
      <p class="nota">{estadoComponentes.detalle}</p>

      {#if empresa.estadoComponentes !== 'no_disponibles' && detalle.componentes.length > 0}
        <ul class="lista-componentes">
          {#each detalle.componentes as comp (comp.id)}
            {@const seg = textoSeguridadComponente(comp)}
            {@const estadoProy = estadoInstalacionComponente(comp.id)}
            <li>
              <button
                type="button"
                class="item-comp tarjeta-interactiva"
                class:activo={elementoActivoId === comp.id}
                aria-current={elementoActivoId === comp.id ? 'true' : undefined}
                onclick={() => alSeleccionarComponente(comp.id)}
              >
                <div class="item-comp-top">
                  <strong>{comp.name}</strong>
                  <div class="etiquetas">
                    {#if estadoProy}
                      <span class={`pil ${estadoProy.clase}`}>{estadoProy.etiqueta}</span>
                    {/if}
                    <span class={`pil ${seg.clase}`}>{seg.etiqueta}</span>
                  </div>
                </div>
                <div class="item-comp-meta">
                  <span>{nombreTipoSingular(comp.tipo)}</span>
                  <span>{comp.category}</span>
                  <span class="mono">{formatearNumero(comp.downloads)} descargas</span>
                </div>
              </button>
            </li>
          {/each}
        </ul>
      {/if}

      {#if detalle.componentesNoResueltos.length > 0}
        <details use:plegable class="no-resueltos">
          <summary class="con-flecha">
            Referencias sin coincidencia exacta ({detalle.componentesNoResueltos.length})
          </summary>
          <ul>
            {#each detalle.componentesNoResueltos as referencia, idx (`${idx}-${referencia}`)}
              <li class="mono">{referencia}</li>
            {/each}
          </ul>
        </details>
      {/if}
    </section>
  {/if}
</aside>

<style>
  .detalle-empresa { display: grid; gap: 0.875rem; padding: 1rem; align-content: start; min-width: 0; }
  .cabecera { display: flex; align-items: start; justify-content: space-between; gap: 0.75rem; }
  .titulo-grupo { min-width: 0; }
  .identidad { display: flex; align-items: center; gap: 0.75rem; min-width: 0; }
  .monograma {
    display: grid; place-items: center; width: 2.5rem; height: 2.5rem; flex: none;
    border-radius: var(--r-sm); background: var(--campo); border: 1px solid var(--linea);
    color: var(--txt2); font: 700 0.875rem var(--mono);
  }
  .monograma.oficial { background: var(--okf); border-color: color-mix(in srgb, var(--ok) 55%, var(--linea)); color: var(--ok); }
  .titulos { display: grid; gap: 0.25rem; min-width: 0; }
  .etiquetas { display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem; }
  .slug { font-size: var(--f-etiqueta); color: var(--txt3); }
  h3, h4, p, dl, dd, ul { margin: 0; }
  h3 { font-size: 1.0625rem; font-weight: 650; overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .bloque { display: grid; gap: 0.55rem; padding-top: 0.75rem; border-top: 1px solid var(--linea); min-width: 0; }
  .origen { display: grid; gap: 0.45rem; padding: 0.75rem 0.85rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); min-width: 0; }
  .detalle-origen { font-size: var(--f-sec); color: var(--txt); line-height: 1.45; }
  .descripcion { color: var(--txt); line-height: 1.55; overflow-wrap: anywhere; }
  .metricas { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr)); gap: 0.5rem 0.75rem; font-size: var(--f-sec); }
  .metricas > div { display: grid; gap: 0.15rem; min-width: 0; }
  dt { font-size: var(--f-etiqueta); color: var(--txt3); }
  dd { color: var(--txt); font-weight: 600; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .enlaces { display: flex; flex-wrap: wrap; gap: 0.45rem; }
  .comp-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.45rem; }
  .lista-componentes { display: grid; gap: 0.45rem; list-style: none; padding: 0; min-width: 0; }
  .item-comp {
    display: grid; gap: 0.3rem; width: 100%; padding: 0.65rem 0.75rem; text-align: left;
    border-radius: var(--r-sm); border: 1px solid var(--linea); background: var(--campo); color: var(--txt);
  }
  .item-comp-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
  .item-comp-top strong { font-size: var(--f-base); font-weight: 650; overflow-wrap: anywhere; }
  .item-comp-meta { display: flex; flex-wrap: wrap; gap: 0.3rem 0.7rem; font-size: var(--f-etiqueta); color: var(--txt3); }
  .no-resueltos { font-size: var(--f-sec); color: var(--txt2); }
  .no-resueltos summary { color: var(--txt3); font-weight: 550; }
  .no-resueltos ul { padding-left: 1.1rem; margin-top: 0.35rem; display: grid; gap: 0.2rem; max-height: 8rem; overflow: auto; }
  @container biblioteca (max-width: 520px) { .detalle-empresa { padding: 0.85rem; } }
</style>
