<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { onMount } from 'svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { plegable } from '$lib/ui/transicion';
  import { calcularDirectorio, desactivarDirectorio, estadoDirectorio } from './servicio';
  import { agruparArchivos, filtrarArchivos, relacionesArchivo, type Directorio } from './directorio';
  let { repo, busqueda = '', controles, limpiarBusqueda }: { repo: string; busqueda?: string; controles?: Snippet; limpiarBusqueda?: () => void } = $props();
  let datos = $state<Directorio | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  let elegido = $state('');
  let montado = true;
  const indice = $derived(datos?.indice);
  function calcular() { return ejecutar(() => calcularDirectorio(repo)); }
  function consultar() { return ejecutar(() => estadoDirectorio(repo)); }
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

{#snippet foco()}
  <FocoPagina tamano="compacto" titulo="Directorio de código"
    detalle={datos ? (datos.activo ? 'Los agentes reciben los archivos relacionados con sus tareas.' : 'Los agentes trabajan sin contexto del directorio.') : 'Explorá los archivos del último commit y sus relaciones.'}>
    {#snippet acciones()}
      {#if controles}{@render controles()}{/if}
      <BotonPagina tamano="fila" variante="lleno" disabled={ocupado || !datos} ocupado={ocupado} textoOcupado="Actualizando…" onclick={calcular}>
        {datos?.activo ? 'Actualizar directorio' : 'Calcular y activar'}
      </BotonPagina>
      {#if datos}
        <BotonPagina tamano="fila" variante="suave" disabled={ocupado}
          onclick={() => datos?.activo ? ejecutar(() => desactivarDirectorio(repo)) : calcular()}>
          {datos.activo ? 'Pausar contexto' : 'Activar contexto'}
        </BotonPagina>
      {/if}
      <BotonPagina tamano="fila" variante="discreto" disabled={ocupado} onclick={consultar}>Actualizar estado</BotonPagina>
    {/snippet}
  </FocoPagina>
{/snippet}

<PaginaQuimera etiqueta="Directorio de código" {foco}>
  {#if indice}
    <p class="resumen-callado">
      {indice.archivos.length} {indice.archivos.length === 1 ? 'archivo' : 'archivos'} · {indice.relaciones.length} relaciones · {indice.sin_resolver} sin resolver · Commit <code>{indice.commit.slice(0, 12)}</code>{#if indice.parcial} · Índice parcial ({indice.omitidos} omitidos){/if}
    </p>
  {/if}
  {#if error}
    <div role="alert">
      <VacioPagina frase={`No se pudo actualizar el directorio · ${error}`}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={consultar}>Volver a consultar</BotonPagina>{/snippet}
      </VacioPagina>
    </div>
  {/if}
  {#if indice}
    <div class="columnas">
      <SeccionPagina titulo="Árbol del código" cuenta={archivos.length}>
        {#if archivos.length}
          <ul class="arbol" aria-label="Archivos del commit" use:navegarFilas={'[data-fila]'}>
            {#each carpetas as grupo (grupo.carpeta)}
              <li><details use:plegable open={Boolean(busqueda) || grupo.rutas.includes(elegido)}>
                <summary data-fila>{grupo.carpeta || 'Raíz del proyecto'} <small>({grupo.rutas.length})</small></summary>
                <ul>{#each grupo.rutas as archivo (archivo)}
                  <li><button class="archivo-fila" data-fila aria-current={elegido === archivo ? 'true' : undefined}
                    onclick={() => elegido = archivo}>{archivo.slice(grupo.carpeta ? grupo.carpeta.length + 1 : 0)}</button></li>
                {/each}</ul>
              </details></li>
            {/each}
          </ul>
        {:else}
          <VacioPagina frase={busqueda.trim() ? 'El filtro no encontró archivos en este índice' : 'El commit no contiene archivos de código indexados'}>
            {#snippet accion()}
              {#if busqueda.trim() && limpiarBusqueda}
                <BotonPagina tamano="fila" variante="suave" onclick={limpiarBusqueda}>Limpiar búsqueda</BotonPagina>
              {:else}
                <BotonPagina tamano="fila" variante="suave" disabled={ocupado} onclick={calcular}>Actualizar directorio</BotonPagina>
              {/if}
            {/snippet}
          </VacioPagina>
        {/if}
      </SeccionPagina>
      {#if archivos.length || elegido}
        <SeccionPagina titulo="Relaciones directas">
          {#if elegido}
            <p class="archivo-elegido"><code>{elegido}</code></p>
            {#if relaciones.length}
              <ul class="lista-relaciones" aria-label="Relaciones del archivo seleccionado" use:navegarFilas>
                {#each relaciones as r}
                  {@const destino = r.desde === elegido ? r.hacia : r.desde}
                  <li>
                    <FilaPagina nombre={destino} estado={r.desde === elegido ? `Importa (${r.tipo})` : `Usado por (${r.tipo})`}
                      tono="pendiente" onclick={() => elegido = destino} />
                  </li>
                {/each}
              </ul>
            {:else}
              <VacioPagina frase="Sin relaciones locales para este archivo">
                {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => elegido = ''}>Quitar selección</BotonPagina>{/snippet}
              </VacioPagina>
            {/if}
          {:else if archivos.length}
            <VacioPagina frase="Elegí un archivo para consultar sus relaciones">
              {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => elegido = archivos[0]}>Ver primer archivo</BotonPagina>{/snippet}
            </VacioPagina>
          {/if}
        </SeccionPagina>
      {/if}
    </div>
  {:else if !error}
    {#if ocupado}
      <CargaEscritorio mensaje="Cargando el directorio…" />
    {:else}
      <VacioPagina frase="Calculá el índice para explorar el código">
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" disabled={!datos} onclick={calcular}>Calcular y activar</BotonPagina>{/snippet}
      </VacioPagina>
    {/if}
  {/if}
  <p class="nota-pie">Se lee el último commit y se excluyen los cambios locales. Admite TypeScript, Svelte, Rust y Python sin ejecutar código.</p>
</PaginaQuimera>

<style>
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .columnas { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); gap: 28px; }
  .arbol { max-height: 28rem; overflow: auto; }
  summary { padding: 6px 8px; border-radius: 8px; color: var(--txt); font-size: 14px; cursor: default; }
  summary:hover { background: var(--hoy-fila); }
  details > ul { padding-inline-start: 14px; }
  .archivo-fila { width: 100%; padding: 6px 10px; border: 0; border-radius: 8px; background: transparent; color: var(--txt2); font-size: 14px; text-align: start; }
  .archivo-fila:hover { background: var(--hoy-fila); color: var(--txt); }
  .archivo-fila[aria-current='true'] { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .archivo-elegido { margin: 0 0 8px; color: var(--txt2); font-size: 13px; overflow-wrap: anywhere; }
  .lista-relaciones { display: grid; gap: 2px; }
  small { color: var(--txt2); font-size: 13px; }
  code { font-family: var(--mono); font-size: 13px; overflow-wrap: anywhere; }
  .nota-pie { margin: 8px 0 0; max-width: 65ch; color: var(--txt3); font-size: 13px; }
</style>
