<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import Icono from '$lib/ui/Icono.svelte';
  import { estadoTamanoInstalacion } from './instalacionLimitesModelo';
  import {
    insigniaSeguridad,
    nombreTipoSingular,
    type RevisionSeguridad,
    type TipoElemento,
  } from './catalogoModelo';

  let {
    nombre,
    tipo = null,
    resumen = '',
    skillspector = null,
    descargas = 0,
    archivosCantidad = 0,
    bytesTotales,
    metricaTexto,
    variacion = null,
    posicion,
    estadoProyecto = null,
    activo = false,
    deshabilitado = false,
    alAbrir,
  }: {
    nombre: string;
    tipo?: TipoElemento | null;
    resumen?: string;
    skillspector?: RevisionSeguridad | null;
    descargas?: number;
    archivosCantidad?: number;
    bytesTotales?: number | null;
    metricaTexto?: string;
    variacion?: 'positiva' | 'negativa' | null;
    posicion?: number;
    estadoProyecto?: 'instalado' | 'activo' | 'apagado' | null;
    activo?: boolean;
    deshabilitado?: boolean;
    alAbrir?: (evento: MouseEvent) => void;
  } = $props();

  const seg = $derived(insigniaSeguridad(skillspector));
  const tamano = $derived(estadoTamanoInstalacion({ archivosCantidad, bytesTotales }));
  const recomendacion = $derived(skillspector?.recommendation ?? null);
  const textoResumen = $derived(resumen.trim() || 'Sin resumen disponible.');
  const textoMetrica = $derived(
    metricaTexto ?? `${descargas.toLocaleString('es-CR')} descargas`,
  );
</script>

<li>
  <button
    type="button"
    class="tarjeta-catalogo tarjeta tarjeta-interactiva"
    class:activo
    data-fila
    disabled={deshabilitado}
    aria-current={activo ? 'true' : undefined}
    onclick={e => alAbrir?.(e)}
    oncontextmenu={e => { if (alAbrir) void menuEntidad(e, { tipo: 'skill', abrir: () => alAbrir?.(e) }); }}
  >
    <div class="cabecera">
      <div class="titulo-bloque">
        {#if posicion !== undefined}
          <span
            class="posicion mono"
            class:podio-uno={posicion === 1}
            class:podio-dos={posicion === 2}
            class:podio-tres={posicion === 3}
            aria-label={`Posición ${posicion}`}
          >
            #{posicion}
          </span>
        {/if}
        <strong class="titulo-ficha">{nombre}</strong>
      </div>
      <div class="etiquetas-top">
        {#if estadoProyecto === 'instalado'}
          <span class="pil trabajando">Instalado</span>
        {:else if estadoProyecto === 'activo'}
          <span class="pil trabajando">Activo</span>
        {:else if estadoProyecto === 'apagado'}
          <span class="pil necesita">Apagado</span>
        {/if}
        {#if tipo}
          <PastillaCategoria texto={nombreTipoSingular(tipo)} />
        {/if}
      </div>
    </div>

    <p class="resumen" title={textoResumen}>{textoResumen}</p>
    {#if tamano.deshabilitado && (tipo === 'skills' || tipo === 'agents' || tipo === 'commands')}
      <p class="tamano" title={tamano.motivo}>{tamano.etiqueta}</p>
    {/if}

    <div class="pie">
      <span class="seg">
        {#if recomendacion === 'CAUTION'}
          <span class="pil necesita" title={seg.detalle}>Precaución</span>
        {:else if recomendacion === 'DO_NOT_INSTALL'}
          <span class="pil error" title={seg.detalle}>Bloqueado</span>
        {:else if recomendacion === 'SAFE'}
          <span class="escudo-seguro" title={seg.detalle} aria-label={seg.etiqueta}>
            <Icono nombre="escudo" />
          </span>
        {:else if deshabilitado}
          <span class="sin-ficha" title="Sin ficha en el catálogo">Sin ficha</span>
        {/if}
      </span>
      <span
        class="descargas mono"
        class:positiva={variacion === 'positiva'}
        class:negativa={variacion === 'negativa'}
      >
        {textoMetrica}
      </span>
    </div>
  </button>
</li>

<style>
  p { margin: 0; }
  .tamano { color: var(--atn); font-size: var(--f-etiqueta); overflow-wrap: anywhere; }
  .tarjeta-catalogo {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
    width: 100%;
    height: 100%;
    padding: 0.75rem 0.85rem;
    text-align: left;
    color: var(--txt);
    content-visibility: auto;
    contain-intrinsic-size: auto 112px;
  }
  .tarjeta-catalogo:disabled {
    opacity: 0.78;
    cursor: default;
  }
  .cabecera {
    display: flex;
    align-items: start;
    justify-content: space-between;
    gap: 0.45rem;
    min-width: 0;
  }
  .titulo-bloque {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    min-width: 0;
  }
  .titulo-bloque strong {
    font-size: 0.9375rem;
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .etiquetas-top {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    flex: none;
  }
  .posicion {
    display: inline-grid;
    place-items: center;
    min-width: 1.7rem;
    height: 1.35rem;
    padding: 0 0.3rem;
    border-radius: var(--r-sm);
    background: var(--campo);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font-size: var(--f-etiqueta);
    font-weight: 700;
    flex: none;
  }
  .posicion.podio-uno { background:transparent; border-color:var(--linea2); color:var(--txt2); }
  .posicion.podio-dos { background:transparent; border-color:var(--linea2); color:var(--txt2); }
  .posicion.podio-tres { background:transparent; border-color:var(--linea2); color:var(--txt2); }
  .resumen {
    font-size: var(--f-sec);
    color: var(--txt2);
    line-height: 1.45;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    min-height: 2.9em;
  }
  .pie {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin-top: auto;
    padding-top: 0.4rem;
    border-top: 1px solid color-mix(in srgb, var(--linea) 65%, transparent);
    font-size: var(--f-etiqueta);
    color: var(--txt3);
    white-space: nowrap;
    min-width: 0;
  }
  .seg {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    min-width: 0;
  }
  .escudo-seguro {
    display: inline-flex;
    align-items: center;
    color: var(--txt3);
    opacity: 0.85;
  }
  .escudo-seguro :global(.ic) {
    width: 14px;
    height: 14px;
  }
  .sin-ficha {
    color: var(--txt3);
  }
  .descargas {
    margin-inline-start: auto;
    color: var(--txt3);
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .descargas.positiva { color: var(--txt2); font-weight: 600; }
  .descargas.negativa { color: var(--txt2); font-weight: 600; }
</style>
