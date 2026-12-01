<script lang="ts">
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { calcularDirectorio, desactivarDirectorio, estadoDirectorio } from './servicio';
  import { agruparArchivos, filtrarArchivos, relacionesArchivo, type Directorio } from './directorio';
  let { repo }: { repo: string } = $props();
  let datos = $state<Directorio | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  let busqueda = $state('');
  let elegido = $state('');
  let montado = true;
  const archivos = $derived(datos?.indice ? filtrarArchivos(datos.indice, busqueda) : []);
  const carpetas = $derived(agruparArchivos(archivos));
  const relaciones = $derived(datos?.indice && elegido ? relacionesArchivo(datos.indice, elegido) : []);
  async function ejecutar(operacion: () => Promise<Directorio>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try {
      const resultado = await operacion();
      if (montado) { datos = resultado; if (!resultado.indice?.archivos.includes(elegido)) elegido = ''; }
    } catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  onMount(() => { void ejecutar(() => estadoDirectorio(repo)); return () => { montado = false; }; });
</script>

<section aria-label="Directorio inteligente" aria-busy={ocupado}>
  <h3>Directorio inteligente</h3>
  <p>Árbol de archivos de código y sus relaciones locales de importación. Se lee el último commit, sin incluir cambios sin guardar en Git.</p>
  <div class="acciones">
    <button disabled={ocupado || !datos} onclick={() => ejecutar(() => calcularDirectorio(repo))}>{ocupado ? 'Cargando…' : datos?.activo ? 'Actualizar directorio' : 'Calcular y activar'}</button>
    {#if datos?.activo}<button disabled={ocupado} onclick={() => ejecutar(() => desactivarDirectorio(repo))}>Desactivar directorio</button>{/if}
    {#if error}<button disabled={ocupado} onclick={() => ejecutar(() => estadoDirectorio(repo))}>Volver a consultar</button>{/if}
  </div>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if datos}
    <p class="ayuda" role="status">{datos.activo ? 'Activo: las próximas invocaciones reciben archivos relacionados con su tarea y sus relaciones directas.' : 'Desactivado: no se calcula ni se entrega contexto a los agentes.'}</p>
    {#if datos.indice}
      <p class="ayuda">Commit <code title={datos.indice.commit}>{datos.indice.commit.slice(0, 12)}</code> · {datos.indice.archivos.length} archivos · {datos.indice.relaciones.length} relaciones</p>
      {#if datos.indice.parcial}<p role="status">Índice parcial: se alcanzó un límite o se omitieron archivos no admitidos. Archivos omitidos: {datos.indice.omitidos}.</p>{/if}
      <p class="ayuda">{datos.indice.sin_resolver} referencias sin resolver (incluye dependencias externas). Análisis estático aproximado; las rutas configuradas y los imports calculados pueden no resolverse.</p>
      <label>Buscar archivo<input type="search" bind:value={busqueda} placeholder="Ruta o nombre" /></label>
      <div class="columnas">
        <div>
          <h4>Árbol del código · {archivos.length}</h4>
          {#if !archivos.length}<p>No hay archivos de código que coincidan.</p>{/if}
          <ul class="arbol" aria-label="Archivos del commit">
            {#each carpetas as grupo (grupo.carpeta)}
              <li><details use:plegable open={Boolean(busqueda) || grupo.rutas.includes(elegido)}>
                <summary>{grupo.carpeta || 'Raíz del proyecto'} <span class="ayuda">({grupo.rutas.length})</span></summary>
                <ul>{#each grupo.rutas as archivo (archivo)}
                  <li><button aria-pressed={elegido === archivo} onclick={() => elegido = archivo}>{archivo.slice(grupo.carpeta ? grupo.carpeta.length + 1 : 0)}</button></li>
                {/each}</ul>
              </details></li>
            {/each}
          </ul>
        </div>
        <div>
          <h4>Relaciones directas</h4>
          {#if !elegido}<p>Selecciona un archivo para ver qué importa y quién lo usa.</p>
          {:else}
            <p class="ruta">{elegido}</p>
            {#if !relaciones.length}<p>Sin relaciones locales identificadas en este índice.</p>{/if}
            <ul aria-label="Relaciones del archivo seleccionado">
              {#each relaciones as r}
                <li><span class="ayuda">{r.desde === elegido ? `Importa (${r.tipo})` : `Usado por (${r.tipo})`}</span><button onclick={() => elegido = r.desde === elegido ? r.hacia : r.desde}>{r.desde === elegido ? r.hacia : r.desde}</button></li>
              {/each}
            </ul>
          {/if}
        </div>
      </div>
    {:else}<p>Calcula el directorio cuando lo necesites. No se ejecuta código del proyecto.</p>{/if}
  {/if}
  <p class="ayuda">TypeScript, Svelte, Rust y Python. Hasta 256 archivos, 64 KiB por archivo, 4 MiB de fuentes y 8 segundos de cálculo. Se conservan hasta tres commits por proyecto. El agente recibe como máximo 4 KiB de directorio por turno.</p>
</section>

<style>
  section { display:grid;gap:12px;min-width:0;padding-block:20px;border-top:1px solid var(--linea); }
  h3,h4,p { margin:0; }
  h3 { font-size:var(--f-base); }
  h4 { font-size:var(--f-sec);margin-bottom:12px; }
  p { line-height:1.5;overflow-wrap:anywhere;max-width:72ch; }
  .ayuda { color:var(--txt2);font-size:var(--f-sec); }
  .acciones { display:flex;flex-wrap:wrap;gap:10px; }
  label { display:grid;gap:6px;font-size:var(--f-sec);color:var(--txt2); }
  input,button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);min-height:2.75rem;padding:8px 12px;max-width:100%; }
  input { width:100%;box-sizing:border-box;min-width:0; }
  button { cursor:pointer;overflow-wrap:anywhere;text-align:start; }
  button:hover:not(:disabled),button[aria-pressed=true] { background:var(--hover); }
  button:disabled { opacity:.6;cursor:default; }
  :is(input,button,summary):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  .columnas { display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,18rem),1fr));gap:20px; }
  .columnas > div { min-width:0; }
  ul { list-style:none;padding:0;margin:0; }
  li { display:grid;gap:4px;margin-bottom:6px; }
  .arbol { max-height:22rem;overflow:auto;scrollbar-color:var(--linea2) var(--campo); }
  .arbol button { width:100%; }
  summary { cursor:pointer;padding:10px 4px;overflow-wrap:anywhere; }
  details > ul { padding-inline-start:12px; }
  .ruta { margin-bottom:12px;color:var(--txt2); }
</style>
