<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { abrirRuta } from '$lib/shell/menuEntidad';
  import { rutaArchivo } from '$lib/shell/armazonModelo';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import DetalleTecnico from '../persistente/DetalleTecnico.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';

  type Vista = { tipo: string; bytes: number; src?: string };
  let { repo, ruta, antes, despues, integrada = true }: { integrada?: boolean; repo: string; ruta: string; antes?: string; despues?: string } = $props();
  const datos = $derived(invoke<{ versiones: [Vista | null, Vista | null]; en_carpeta: boolean }>('inspector_imagen', { repo, ruta, antes: antes ?? null, despues: despues ?? null }));
  const destino = $derived(rutaArchivo(repo, ruta));
  const formato = new Intl.NumberFormat('es-CR', { maximumFractionDigits: 1 });
  let dimensiones = $state<Record<string, string>>({});
</script>

{#await datos}
  <CargaEscritorio mensaje="Leyendo versiones del archivo…" />
{:then { versiones, en_carpeta }}
  <div class="versiones" class:integrada>
    {#each versiones as version, i (i)}
      {#if version}
        {@const etiqueta = i === 0 ? 'Antes' : 'Después'}
        <figure>
          <figcaption>{etiqueta} · {version.tipo}</figcaption>
          {#if version.src}
            <img src={version.src} alt={`${ruta} · ${etiqueta}`} onload={e => {
              dimensiones[etiqueta] = `${(e.currentTarget as HTMLImageElement).naturalWidth} × ${(e.currentTarget as HTMLImageElement).naturalHeight} px`;
            }} onerror={e => { (e.currentTarget as HTMLImageElement).hidden = true; dimensiones[etiqueta] = 'El formato no se pudo abrir'; }} />
          {:else}<p>Vista previa no disponible.</p>{/if}
          <small>{dimensiones[etiqueta] ? `${dimensiones[etiqueta]} · ` : ''}{version.bytes >= 1024 ? `${formato.format(version.bytes / 1024)} KiB` : `${version.bytes} bytes`}</small>
        </figure>
      {/if}
    {/each}
    {#if versiones.every(version => !version)}<p>Las versiones registradas de este archivo ya no están disponibles.</p>{/if}
  </div>
  {#if enEscritorio && destino && en_carpeta && integrada}
    <button class="control-vista" onclick={() => abrirRuta(destino, true)}>Mostrar en Finder</button>
  {:else if enEscritorio && destino && en_carpeta}
    <div class="accion-finder">
      <BotonPagina tamano="fila" variante="suave" onclick={() => abrirRuta(destino, true)}>Mostrar en Finder</BotonPagina>
    </div>
  {/if}
{:catch error}
  <p role="status">No se pudieron leer las versiones de este archivo.</p>
  <DetalleTecnico texto={String(error)} />
{/await}

<style>
  .versiones { display: flex; gap: 16px; flex-wrap: wrap; }
  figure { flex: 1 1 140px; min-width: 0; margin: 0; padding: 8px; border: 1px solid var(--linea); }
  .versiones:not(.integrada) figure { flex-basis: 180px; padding: 12px; border: 0; border-radius: 12px; background: var(--hoy-fila); }
  figcaption, small { font-size: 13px; color: var(--txt2); }
  img { display: block; width: 100%; height: auto; max-height: 45vh; object-fit: contain; margin-block: 8px; border-radius: 6px; }
  :not(.integrada) > figure p, .versiones:not(.integrada) > p { margin: 8px 0; color: var(--txt2); font-size: 14px; }
  .versiones.integrada { gap: 10px; }
  .versiones.integrada :is(figcaption, small) { font-size: 12px; }
  .versiones.integrada img { max-height: 40vh; margin-block: 6px; border-radius: 0; }
  button.control-vista { margin-top: 8px; }
  .accion-finder { margin-top: 10px; }
</style>
