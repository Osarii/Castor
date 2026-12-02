<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { NOTA_ALCANCE_CIFRAS, type MetadatosFuente } from './rankingsModelo';

  let {
    metadatos,
    resumenExtra = '',
    aviso = '',
    cargando = false,
    sinConexion = false,
    etiquetaActualizar = 'Actualizar',
    alActualizar,
  }: {
    metadatos: MetadatosFuente | null;
    resumenExtra?: string;
    aviso?: string;
    cargando?: boolean;
    sinConexion?: boolean;
    etiquetaActualizar?: string;
    alActualizar: () => void;
  } = $props();
</script>

<div class="cabecera-datos">
  <div class="resumen-fuente tarjeta">
    <div class="meta-fuente" aria-live="polite" aria-atomic="true">
      <div class="linea-principal">
        <span class="etiqueta-fuente">
          <Icono nombre="reloj" />
          {#if metadatos}
            <span>Fuente: <strong class="mono">{metadatos.nombreFuente}</strong></span>
          {:else}
            <span>Fuente: <strong class="mono">aitmpl.com</strong></span>
          {/if}
        </span>

        {#if metadatos}
          <span class="separador" aria-hidden="true">·</span>
          <span>Fecha del dato: <strong>{metadatos.fechaTexto}</strong></span>
          <span class={`pil ${metadatos.desdeCache ? 'hecha' : 'trabajando'}`}>
            {metadatos.desdeCache ? 'Caché local' : 'Actualizado'}
          </span>
        {/if}

        {#if resumenExtra}
          <span class="separador" aria-hidden="true">·</span>
          <span class="extra">{resumenExtra}</span>
        {/if}
      </div>

      <p class="alcance">
        {metadatos?.alcanceCifras ?? NOTA_ALCANCE_CIFRAS}
      </p>
    </div>

    <button
      type="button"
      class="b chico"
      disabled={cargando}
      onclick={alActualizar}
    >
      <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
      {etiquetaActualizar}
    </button>
  </div>

  {#if sinConexion}
    <div class="banda aviso" role="status" transition:suave|global>
      <Icono nombre="wifi" />
      <div class="tx">
        <strong>Sin conexión a internet</strong>
        <span>
          {#if metadatos}
            Se muestran los últimos datos guardados en caché local. Puedes actualizar cuando vuelva la red.
          {:else}
            Se intentará leer la caché local si existe. Cuando vuelva la conexión, pulsa actualizar.
          {/if}
        </span>
      </div>
    </div>
  {/if}

  {#if aviso}
    <div class="banda aviso" role="status" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Aviso sobre los datos</strong>
        <span>{aviso}</span>
      </div>
    </div>
  {/if}
</div>

<style>
  .cabecera-datos {
    display: grid;
    gap: 0.6rem;
    min-width: 0;
  }
  .resumen-fuente {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.65rem 1rem;
    padding: 0.75rem 0.95rem;
  }
  .meta-fuente {
    display: grid;
    gap: 0.3rem;
    min-width: 0;
    flex: 1 1 20rem;
  }
  .linea-principal {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.35rem 0.5rem;
    font-size: var(--f-sec);
    color: var(--txt2);
  }
  .linea-principal strong {
    color: var(--txt);
    font-weight: 600;
  }
  .etiqueta-fuente {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    min-width: 0;
  }
  .etiqueta-fuente :global(.ic) {
    color: var(--txt3);
    width: 14px;
    height: 14px;
  }
  .separador {
    color: var(--txt3);
  }
  .extra {
    color: var(--txt2);
  }
  .alcance {
    margin: 0;
    font-size: var(--f-etiqueta);
    color: var(--txt3);
    line-height: 1.45;
  }
  @container biblioteca (max-width: 520px) {
    .resumen-fuente { padding: 0.65rem 0.8rem; }
  }
</style>
