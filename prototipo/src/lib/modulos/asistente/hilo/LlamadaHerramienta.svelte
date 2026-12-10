<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { ETIQUETA_ESTADO_HERRAMIENTA, type ParteHerramienta } from './partesModelo';

  let { herramienta }: { herramienta: ParteHerramienta } = $props();

  const etiquetaEstado = $derived(ETIQUETA_ESTADO_HERRAMIENTA[herramienta.estado]);
</script>

<details class="llamada" data-estado={herramienta.estado} use:plegable>
  <summary class="cabecera-llamada">
    <span class="icono-llamada" aria-hidden="true">
      {#if herramienta.estado === 'en_curso'}
        <Icono nombre="girando" clase="gira" tamano={14} />
      {:else}
        <Icono nombre={herramienta.icono} tamano={14} />
      {/if}
    </span>
    <span class="principal-llamada">
      <span class="verbo">{herramienta.verbo}</span>
      {#if herramienta.destino}
        <span class="destino ruta">{herramienta.destino}</span>
      {/if}
    </span>
    <span class="estado-llamada" aria-live="polite">{etiquetaEstado}</span>
    <span class="chevron" data-chevron aria-hidden="true">
      <Icono nombre="abajo" tamano={14} />
    </span>
  </summary>

  <div class="detalle-llamada">
    <p class="descripcion-llamada seleccionable">{herramienta.detalle}</p>
    {#if herramienta.campos?.length}
      <dl class="campos-llamada">
        {#each herramienta.campos as campo}
          <div class="campo-llamada">
            <dt>{campo.etiqueta}</dt>
            <dd class="seleccionable">{campo.valor}</dd>
          </div>
        {/each}
      </dl>
    {/if}
  </div>
</details>

<style>
  .llamada {
    min-width: 0;
  }

  .cabecera-llamada {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 30px;
    padding: 4px 8px;
    border-radius: var(--r-sm);
    list-style: none;
    color: var(--txt);
    font-size: var(--f-base);
    -webkit-user-select: none;
    user-select: none;
  }

  .cabecera-llamada::-webkit-details-marker {
    display: none;
  }

  .cabecera-llamada:hover {
    background: var(--hover-vista);
  }

  .icono-llamada {
    display: grid;
    place-items: center;
    flex: none;
    width: 16px;
    height: 16px;
    color: var(--txt3);
  }

  .llamada[data-estado='en_curso'] .icono-llamada {
    color: var(--traza-en-curso, var(--pri-t));
  }

  .llamada[data-estado='por_aprobar'] .icono-llamada {
    color: var(--atn);
  }

  .llamada[data-estado='hecho'] .icono-llamada {
    color: var(--ok);
  }

  .principal-llamada {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
    flex: 1;
  }

  .verbo {
    flex: none;
    font-weight: 500;
    color: var(--txt);
  }

  .destino {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--mono);
    font-size: var(--f-sec);
    color: var(--txt3);
    -webkit-user-select: text;
    user-select: text;
  }

  .estado-llamada {
    flex: none;
    font-size: var(--f-sec);
    font-variant-numeric: tabular-nums;
    color: var(--txt3);
  }

  .llamada[data-estado='en_curso'] .estado-llamada {
    color: var(--traza-en-curso, var(--pri-t));
  }

  .llamada[data-estado='por_aprobar'] .estado-llamada {
    color: var(--atn);
  }

  .llamada[data-estado='hecho'] .estado-llamada {
    color: var(--ok);
  }

  .chevron {
    display: grid;
    place-items: center;
    flex: none;
    color: var(--txt3);
  }

  .llamada[open] .chevron {
    transform: rotate(180deg);
  }

  .detalle-llamada {
    margin: 2px 0 6px 15px;
    padding: 4px 0 4px 16px;
    border-inline-start: 1px solid var(--linea);
    display: grid;
    gap: 6px;
    font-size: var(--f-sec);
    color: var(--txt2);
  }

  .descripcion-llamada {
    margin: 0;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .campos-llamada {
    margin: 0;
    display: grid;
    gap: 4px;
  }

  .campo-llamada {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 8px;
    align-items: baseline;
  }

  dt {
    color: var(--txt3);
    font-size: var(--f-etiqueta);
    -webkit-user-select: none;
    user-select: none;
  }

  dd {
    margin: 0;
    color: var(--txt);
    font-family: var(--mono);
    font-size: var(--f-sec);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
