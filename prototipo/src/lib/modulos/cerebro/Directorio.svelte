<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
  <p>Árbol de archivos de código y sus relaciones locales de importación. Se lee el último commit, sin incluir cambios sin guardar en Git.</p>
  <BarraAcciones etiqueta="Acciones de directorio">
    <button class="b primario" disabled={ocupado || !datos} onclick={() => ejecutar(() => calcularDirectorio(repo))}>{ocupado ? 'Cargando…' : datos?.activo ? 'Actualizar directorio' : 'Calcular y activar'}</button>
    {#if datos?.activo}<button disabled={ocupado} onclick={() => ejecutar(() => desactivarDirectorio(repo))}>Desactivar directorio</button>{/if}
    {#if error}<button disabled={ocupado} onclick={() => ejecutar(() => estadoDirectorio(repo))}>Volver a consultar</button>{/if}
  </BarraAcciones>
  {#if error}<EstadoVacio tipo="error" titulo="No se pudo cargar el directorio" detalle={error} />{/if}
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
  h4 { margin-bottom:.75rem; }
  button { text-align:start; }
  button[aria-pressed=true] { background:var(--hover);color:var(--pri-t); }
  .columnas { display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,18rem),1fr));gap:1.25rem; }
  .columnas > div { min-width:0; }
  li { margin-bottom:.375rem; }
  .arbol { max-height:22rem;overflow:auto;scrollbar-color:var(--linea2) var(--campo); }
  .arbol button { width:100%; }
  summary { overflow-wrap:anywhere; }
  details > ul { padding-inline-start:.75rem; }
  .ruta { margin-bottom:.75rem;color:var(--txt2); }
</style>
