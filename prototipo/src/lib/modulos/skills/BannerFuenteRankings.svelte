<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
  <div class="resumen-fuente">
    <div class="meta-fuente" aria-live="polite" aria-atomic="true">
      <p class="linea-principal">
        Fuente: <strong>{metadatos?.nombreFuente ?? 'aitmpl.com'}</strong>
        {#if metadatos}
          · Fecha del dato: <strong>{metadatos.fechaTexto}</strong>
          · <span class:actualizado={!metadatos.desdeCache}>{metadatos.desdeCache ? 'Caché local' : 'Actualizado'}</span>
        {/if}
        {#if resumenExtra}
          · {resumenExtra}
        {/if}
      </p>
      <p class="alcance">{metadatos?.alcanceCifras ?? NOTA_ALCANCE_CIFRAS}</p>
    </div>

    <BotonPagina variante="suave" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Actualizando…" onclick={alActualizar}>
      {etiquetaActualizar}
    </BotonPagina>
  </div>

  {#if sinConexion}
    <div class="aviso-linea" role="status">
      <Icono nombre="wifi" tamano={16} />
      <p>
        <strong>Sin conexión a internet.</strong>
        {#if metadatos}
          Se muestran los últimos datos guardados en caché local. Podés actualizar cuando vuelva la red.
        {:else}
          Se intentará leer la caché local si existe. Cuando vuelva la conexión, pulsá actualizar.
        {/if}
      </p>
    </div>
  {/if}

  {#if aviso}
    <div class="aviso-linea" role="status">
      <Icono nombre="alerta" tamano={16} />
      <p><strong>Aviso sobre los datos:</strong> {aviso}</p>
    </div>
  {/if}
</div>

<style>
  .cabecera-datos { display: grid; gap: 8px; min-width: 0; }
  .resumen-fuente { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; }
  .meta-fuente { display: grid; gap: 2px; flex: 1 1 20rem; min-width: 0; }
  .linea-principal { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; overflow-wrap: anywhere; }
  .linea-principal strong { color: var(--txt); font-weight: 600; }
  .actualizado { color: var(--hoy-verde); font-weight: 500; }
  .alcance { margin: 0; font-size: 13px; color: var(--txt3); line-height: 1.4; }
  .aviso-linea { display: flex; align-items: flex-start; gap: 8px; padding: 10px 14px; border-radius: 10px; background: var(--hoy-fila); font-size: 13px; color: var(--txt2); }
  .aviso-linea p { margin: 0; line-height: 1.45; }
  .aviso-linea strong { color: var(--txt); }
</style>
