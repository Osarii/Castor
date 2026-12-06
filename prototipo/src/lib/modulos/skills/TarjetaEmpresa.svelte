<script lang="ts">
  import {
    formatearFechaDato,
    formatearNumero,
    insigniaOrigenEmpresa,
    mensajeComponentesEmpresa,
    resumenConteosEmpresa,
    type ResumenEmpresa,
  } from './rankingsModelo';
  import { inicialesEmpresa } from './rankingsUi';

  let {
    empresa,
    actualizadoEn,
    activa = false,
    alSeleccionar,
  }: {
    empresa: ResumenEmpresa;
    actualizadoEn: number;
    activa?: boolean;
    alSeleccionar: (slug: string, evento: MouseEvent) => void;
  } = $props();

  const origenInfo = $derived(insigniaOrigenEmpresa(empresa.official, empresa.componentesOficiales, empresa.componentesComunidad));
  const conteos = $derived(resumenConteosEmpresa(empresa.counts));
  const estadoComp = $derived(
    mensajeComponentesEmpresa(
      empresa.estadoComponentes,
      empresa.componentesDeclarados,
      empresa.componentesResueltos,
    ),
  );
</script>

<li>
  <button
    type="button"
    class="empresa-card tarjeta tarjeta-interactiva"
    class:activo={activa}
    aria-current={activa ? 'true' : undefined}
    data-fila
    onclick={e => alSeleccionar(empresa.slug, e)}
  >
    <div class="card-top">
      <div class="identidad">
        <span class="monograma" class:oficial={empresa.official} aria-hidden="true">
          {inicialesEmpresa(empresa.name)}
        </span>
        <div class="nombre-grupo">
          <strong class="titulo-ficha">{empresa.name}</strong>
          <span class="slug mono">{empresa.slug}</span>
        </div>
      </div>
      <span class={`pil ${origenInfo.clase}`} title={origenInfo.detalle}>
        {origenInfo.etiqueta}
      </span>
    </div>

    <p class="desc ficha-descripcion" title={empresa.description}>{empresa.description || 'Sin descripción indicada en el catálogo.'}</p>

    <div class="cifras">
      <span class="mono"><strong>{formatearNumero(empresa.installs)}</strong> instalaciones</span>
      {#if empresa.totalComponentes !== null}
        <span class="mono"><strong>{formatearNumero(empresa.totalComponentes)}</strong> componentes</span>
      {/if}
      {#if empresa.lastAdded}
        <span>Último añadido: {formatearFechaDato(empresa.lastAdded, actualizadoEn)}</span>
      {/if}
    </div>

    {#if conteos.length > 0}
      <div class="conteos" aria-label="Conteos por tipo">
        {#each conteos.slice(0, 4) as conteo (conteo.tipo)}
          <span class="conteo">
            <span>{conteo.nombre}</span>
            <span class="mono">{formatearNumero(conteo.cantidad)}</span>
          </span>
        {/each}
        {#if conteos.length > 4}
          <span class="conteo mono">+{conteos.length - 4} tipos</span>
        {/if}
      </div>
    {/if}

    <p class="estado-comp" title={estadoComp.detalle}>{estadoComp.etiqueta} <span class="ficha-accion" aria-hidden="true">Ver ficha →</span></p>
  </button>
</li>

<style>
  p { margin: 0; }
  .empresa-card {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    width: 100%;
    height: 100%;
    padding: 0.9rem 1rem;
    text-align: left;
    color: var(--txt);
    content-visibility: auto;
    contain-intrinsic-size: auto 168px;
  }
  .card-top {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: 0.45rem 0.6rem;
  }
  .identidad { display: flex; align-items: center; gap: 0.65rem; min-width: 0; flex: 1 1 11rem; }
  .monograma {
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    flex: none;
    border-radius: var(--r-sm);
    background: var(--campo);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font: 700 0.8125rem var(--mono);
  }
  .monograma.oficial { background: var(--okf); border-color: color-mix(in srgb, var(--ok) 55%, var(--linea)); color: var(--ok); }
  .nombre-grupo { display: grid; gap: 0.1rem; min-width: 0; }
  .nombre-grupo strong { font-size: 0.9375rem; font-weight: 650; overflow-wrap: anywhere; }
  .slug { font-size: var(--f-etiqueta); color: var(--txt3); overflow-wrap: anywhere; }
  .desc {
    font-size: var(--f-base);
    color: var(--txt2);
    line-height: 1.45;
    overflow-wrap: anywhere;
  }
  .cifras {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem 0.85rem;
    font-size: var(--f-sec);
    color: var(--txt3);
  }
  .cifras strong { color: var(--txt); font-weight: 650; }
  .conteos { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  .conteo {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    font-size: var(--f-etiqueta);
    color: var(--txt2);
    background: var(--campo);
    border: 1px solid var(--linea);
    border-radius: var(--r-boton);
    padding: 0.12rem 0.5rem;
  }
  .estado-comp {
    display:flex; gap:6px; width:100%; flex-wrap:wrap;
    margin-top: auto;
    padding-top: 0.45rem;
    border-top: 1px solid color-mix(in srgb, var(--linea) 65%, transparent);
    font-size: var(--f-etiqueta);
    color: var(--txt3);
  }
  @container biblioteca (max-width: 480px) {
    .empresa-card { padding: 0.75rem 0.85rem; }
  }
</style>
