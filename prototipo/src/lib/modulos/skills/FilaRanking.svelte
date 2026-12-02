<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import {
    insigniaSeguridad,
    nombreTipoSingular,
    textoAutor,
    textoLicencia,
  } from './catalogoModelo';
  import {
    formatearNumero,
    metricaPrincipalRanking,
    type ElementoRanking,
    type TipoRanking,
  } from './rankingsModelo';

  let {
    item,
    lista,
    activo = false,
    estadoProyecto = null,
    alAbrirDetalle,
  }: {
    item: ElementoRanking;
    lista: TipoRanking;
    activo?: boolean;
    estadoProyecto?: 'instalado' | 'activo' | 'apagado' | null;
    alAbrirDetalle: (id: string) => void;
  } = $props();

  const seg = $derived(insigniaSeguridad(item.skillspector));
  const metrica = $derived(metricaPrincipalRanking(item, lista));
  const variacionPositiva = $derived(lista === 'subida' && (item.deltaInstaladores ?? 0) > 0);
  const variacionNegativa = $derived(lista === 'subida' && (item.deltaInstaladores ?? 0) < 0);
</script>

<li>
  <article class="fila-ranking tarjeta tarjeta-interactiva" class:activo>
    <span
      class="posicion mono"
      class:podio-uno={item.posicion === 1}
      class:podio-dos={item.posicion === 2}
      class:podio-tres={item.posicion === 3}
      aria-label={`Posición ${item.posicion}`}
    >
      #{item.posicion}
    </span>

    <div class="info-item">
      <div class="titulo-linea">
        <h3>{item.name}</h3>
        {#if item.tipo}
          <span class="pil hecha">{nombreTipoSingular(item.tipo)}</span>
        {/if}
        {#if item.category && item.category !== item.tipo}
          <span class="pil hecha">{item.category}</span>
        {/if}
        <span class={`pil ${seg.clase}`} title={seg.detalle}>{seg.etiqueta}</span>
        {#if estadoProyecto === 'instalado'}
          <span class="pil trabajando">Instalado</span>
        {:else if estadoProyecto === 'activo'}
          <span class="pil trabajando">Activo</span>
        {:else if estadoProyecto === 'apagado'}
          <span class="pil necesita">Apagado</span>
        {/if}
      </div>

      <p class="ruta mono">{item.path}</p>

      <div class="meta-fila">
        <span>Autor: <strong>{textoAutor(item.author)}</strong></span>
        <span>Licencia: <strong>{textoLicencia(item.license)}</strong></span>
        {#if lista === 'subida'}
          {#if item.installersWeek !== null}
            <span class="mono">Semana: {formatearNumero(item.installersWeek)}</span>
          {/if}
          {#if item.installersPrevWeek !== null}
            <span class="mono">Previa: {formatearNumero(item.installersPrevWeek)}</span>
          {/if}
          <span class="mono">Total: {formatearNumero(item.downloadsTotal)}</span>
        {:else}
          {#if lista !== 'dia' && item.downloadsToday !== null}
            <span class="mono">Hoy: {formatearNumero(item.downloadsToday)}</span>
          {/if}
          {#if lista !== 'semana' && item.downloadsWeek !== null}
            <span class="mono">Semana: {formatearNumero(item.downloadsWeek)}</span>
          {/if}
          {#if lista !== 'instalados'}
            <span class="mono">Total: {formatearNumero(item.downloadsTotal)}</span>
          {/if}
        {/if}
      </div>
    </div>

    <div class="columna-metrica">
      <div
        class="metrica"
        class:positiva={variacionPositiva}
        class:negativa={variacionNegativa}
      >
        <strong class="mono">{metrica.valor}</strong>
        <span>{metrica.etiqueta}</span>
      </div>

      {#if item.catalogoId}
        {@const idCatalogo = item.catalogoId}
        <button
          type="button"
          class="b chico"
          aria-pressed={activo}
          onclick={() => alAbrirDetalle(idCatalogo)}
        >
          <Icono nombre="ojo" />
          {seg.bloqueado ? 'Inspeccionar' : 'Ver detalle'}
        </button>
      {:else}
        <span
          class="pil dormida"
          title="Este elemento figura en el ranking, pero no coincide de forma inequívoca con el catálogo."
        >
          Sin ficha
        </span>
      {/if}
    </div>
  </article>
</li>

<style>
  h3, p { margin: 0; }
  .fila-ranking {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.85rem;
    padding: 0.8rem 0.95rem;
    content-visibility: auto;
    contain-intrinsic-size: auto 96px;
  }
  .posicion {
    display: grid;
    place-items: center;
    min-width: 2.5rem;
    height: 2.5rem;
    padding: 0 0.4rem;
    border-radius: var(--r-sm);
    background: var(--campo);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font-weight: 700;
  }
  .posicion.podio-uno { background: var(--prif); border-color: var(--pri); color: var(--pri-t); }
  .posicion.podio-dos { background: var(--atnf); border-color: var(--atn); color: var(--atn); }
  .posicion.podio-tres { background: var(--sel); border-color: var(--linea2); color: var(--txt); }
  .info-item { display: grid; gap: 0.3rem; min-width: 0; }
  .titulo-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 0.35rem; min-width: 0; }
  h3 { font-size: 0.9375rem; font-weight: 650; overflow-wrap: anywhere; }
  .ruta { font-size: var(--f-etiqueta); color: var(--txt3); overflow-wrap: anywhere; }
  .meta-fila {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem 0.85rem;
    font-size: var(--f-sec);
    color: var(--txt3);
  }
  .meta-fila strong { color: var(--txt2); font-weight: 600; }
  .columna-metrica { display: grid; justify-items: end; gap: 0.45rem; flex: none; }
  .metrica { display: grid; justify-items: end; gap: 0.1rem; text-align: right; }
  .metrica strong { font-size: 0.9375rem; color: var(--txt); font-weight: 700; }
  .metrica.positiva strong { color: var(--ok); }
  .metrica.negativa strong { color: var(--rojo); }
  .metrica span { font-size: var(--f-etiqueta); color: var(--txt3); }
  @container biblioteca (max-width: 600px) {
    .fila-ranking { grid-template-columns: auto minmax(0, 1fr); padding: 0.75rem 0.85rem; gap: 0.65rem 0.75rem; }
    .columna-metrica {
      grid-column: 1 / -1;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      width: 100%;
      padding-top: 0.5rem;
      border-top: 1px solid color-mix(in srgb, var(--linea) 70%, transparent);
    }
    .metrica { justify-items: start; text-align: left; }
  }
  @media (max-width: 680px) {
    .fila-ranking { grid-template-columns: auto minmax(0, 1fr); }
    .columna-metrica {
      grid-column: 1 / -1;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      width: 100%;
      padding-top: 0.5rem;
      border-top: 1px solid color-mix(in srgb, var(--linea) 70%, transparent);
    }
    .metrica { justify-items: start; text-align: left; }
  }
</style>
