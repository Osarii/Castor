<script lang="ts">
  import DetalleTecnico from '$lib/modulos/persistente/DetalleTecnico.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { abrirGithub, abrirRuta, copiar, menuEntidad } from './menuEntidad';
  import { rutaArchivo } from './armazonModelo';
  import { enEscritorio } from './escritorio.svelte';

  let { titulo, subtitulo, propiedades, principal, ruta, urlGithub, archivos, error }: {
    titulo?: string; subtitulo?: string; propiedades: [string, string | null | undefined][];
    principal?: { texto: string; accion: () => void }; ruta?: string; urlGithub?: string; archivos?: string[]; error?: string;
  } = $props();
  let aviso = $state('');
  async function copiarDesde(evento: MouseEvent & { currentTarget: HTMLButtonElement }, texto: string) {
    aviso = '';
    if (await copiar(texto, evento.currentTarget)) aviso = 'Copiado al portapapeles.';
  }
</script>

<aside class="vista-escritorio" aria-label="Inspector">
  {#if titulo}
    <h2>{titulo}</h2>
    {#if subtitulo}<p>{subtitulo}</p>{/if}
    {@const accion = principal ?? (ruta && enEscritorio ? { texto: 'Abrir en editor', accion: () => void abrirRuta(ruta!) } : undefined)}
    {#if accion}<button class="control-vista primaria-vista" use:relleno onclick={accion.accion}>{accion.texto}</button>{/if}
    <dl>
      {#each propiedades as [nombre, valor] (nombre)}
        <dt>{nombre}</dt><dd class="seleccionable">{valor || 'Sin dato'}</dd>
      {/each}
    </dl>
    {#if archivos}
      <h3>Archivos tocados</h3>
      {#each new Set(archivos) as archivo (archivo)}
        {@const destino = rutaArchivo(ruta, archivo)}
        {#if enEscritorio && destino}
          <button class="archivo seleccionable" title="Abrir en editor" onclick={() => void abrirRuta(destino)}
            oncontextmenu={e => void menuEntidad(e, { tipo: 'fase', ruta: destino })}>{archivo}</button>
        {:else}
          <p class="seleccionable">{archivo}</p>
        {/if}
      {:else}<p>Ninguno registrado.</p>{/each}
    {/if}
    <div class="acciones">
      {#if urlGithub && enEscritorio}<button class="control-vista" onclick={() => void abrirGithub(urlGithub!)}>Abrir en GitHub</button>{/if}
      {#if ruta && enEscritorio}
        {#if principal}<button class="control-vista" onclick={() => void abrirRuta(ruta!)}>Abrir en editor</button>{/if}
        <button class="control-vista" onclick={() => void abrirRuta(ruta!, true)}>Mostrar en Finder</button>
        <button class="control-vista" onclick={e => void copiarDesde(e, ruta!)}>Copiar ruta</button>
      {/if}
      {#if error}<DetalleTecnico texto={error} />{/if}
    </div>
    <span class="solo-lectores" role="status">{aviso}</span>
  {:else}
    <h2>Inspector</h2>
    <p>Selecciona un proyecto, una fase o un agente.</p>
  {/if}
</aside>

<style>
  aside { padding:14px; }
  h2 { font-size:15px; margin:0; }
  p { margin:2px 0 12px; font-size:12px; color:var(--txt3); }
  dl { margin:12px 0; padding:10px 0; border-block:1px solid var(--linea); display:grid; grid-template-columns:minmax(60px,1fr) minmax(0,2fr); gap:6px 10px; font-size:12px; }
  dt { color:var(--txt3); }
  dd { margin:0; overflow-wrap:anywhere; white-space:pre-wrap; }
  h3 { font-size:12px; margin:8px 0 4px; }
  .archivo { display:block; font-size:12px; overflow-wrap:anywhere; padding:3px 0; color:var(--txt2); }
  .archivo:hover { color:var(--txt); }
  .acciones { margin-block-start:8px; display:flex; flex-wrap:wrap; gap:6px; }
</style>
