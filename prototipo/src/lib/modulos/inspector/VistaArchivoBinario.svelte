<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { abrirRuta } from '$lib/shell/menuEntidad';
  import { rutaArchivo } from '$lib/shell/armazonModelo';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import DetalleTecnico from '../persistente/DetalleTecnico.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';

  type Vista = { tipo: string; bytes: number; src?: string };
  let { repo, ruta, antes, despues }: { repo: string; ruta: string; antes?: string; despues?: string } = $props();
  const datos = $derived(invoke<{ versiones: [Vista | null, Vista | null]; en_carpeta: boolean }>('inspector_imagen', { repo, ruta, antes: antes ?? null, despues: despues ?? null }));
  const destino = $derived(rutaArchivo(repo, ruta));
  const formato = new Intl.NumberFormat('es-CR', { maximumFractionDigits: 1 });
  let dimensiones = $state<Record<string,string>>({});
</script>

{#await datos}
  <CargaEscritorio mensaje="Leyendo versiones del archivo…" />
{:then { versiones, en_carpeta }}
  <div class="versiones">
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
  {#if enEscritorio && destino && en_carpeta}<button class="control-vista" onclick={() => abrirRuta(destino, true)}>Mostrar en Finder</button>{/if}
{:catch error}
  <p role="status">No se pudieron leer las versiones de este archivo.</p>
  <DetalleTecnico texto={String(error)} />
{/await}

<style>
  .versiones { display:flex; gap:10px; flex-wrap:wrap; }
  figure { flex:1 1 140px; min-width:0; margin:0; border:1px solid var(--linea); padding:8px; }
  figcaption, small { font-size:12px; color:var(--txt2); }
  img { display:block; width:100%; height:auto; max-height:40vh; object-fit:contain; margin-block:6px; }
  button { margin-top:8px; }
</style>
