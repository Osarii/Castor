<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount } from 'svelte';
  import { relleno } from '$lib/ui/movimiento';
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

<PaginaHerramienta titulo="Directorio de código" descripcion="Explora los archivos del último commit y sus relaciones." {controles} {ocupado}>
  {#snippet principal()}
    <button class="b primaria-vista" use:relleno disabled={ocupado || !datos} onclick={calcular}>
      {datos?.activo ? 'Actualizar directorio' : 'Calcular y activar'}
    </button>
  {/snippet}
  {#snippet secundarias()}
    <button class="b control-vista" data-cierra-popover disabled={ocupado} onclick={consultar}>Actualizar estado</button>
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if datos}
      <TarjetaEstado nombre="Contexto de código para agentes" activo={datos.activo} deshabilitado={ocupado}
        detalle={datos.activo ? 'Los agentes reciben los archivos relacionados con sus tareas.' : 'Los agentes trabajan sin contexto del directorio.'}
        revision={indice ? `Último índice · ${indice.commit.slice(0, 12)}` : undefined}
        alternar={() => datos?.activo ? ejecutar(() => desactivarDirectorio(repo)) : calcular()} />
    {/if}
  {/snippet}
  {#snippet metricas()}
    <TarjetaMetrica etiqueta="Commit indexado" valor={indice?.commit.slice(0, 12)} detalle={indice?.commit} />
    <TarjetaMetrica etiqueta="Archivos" valor={indice?.archivos.length} detalle={indice?.parcial ? `Índice parcial · ${indice.omitidos} omitidos` : undefined} />
    <TarjetaMetrica etiqueta="Relaciones" valor={indice?.relaciones.length} />
    <TarjetaMetrica etiqueta="Sin resolver" valor={indice?.sin_resolver} />
  {/snippet}
  {#if error}
    <Tarjeta>
      <EstadoVacio tipo="error" titulo="No se pudo actualizar el directorio" detalle={error}>
        <button class="b control-vista" onclick={consultar}>Volver a consultar</button>
      </EstadoVacio>
    </Tarjeta>
  {/if}
  {#if indice}
    <div class="columnas">
      <Tarjeta titulo={`Árbol del código · ${archivos.length.toLocaleString('es-CR')}`}>
        {#if archivos.length}
          <ul class="arbol" aria-label="Archivos del commit" use:navegarFilas={'[data-fila]'}>
            {#each carpetas as grupo (grupo.carpeta)}
              <li><details use:plegable open={Boolean(busqueda) || grupo.rutas.includes(elegido)}>
                <summary data-fila>{grupo.carpeta || 'Raíz del proyecto'} <small>({grupo.rutas.length})</small></summary>
                <ul>{#each grupo.rutas as archivo (archivo)}
                  <li><button class="b fila-escritorio" data-fila aria-current={elegido === archivo ? 'true' : undefined}
                    onclick={() => elegido = archivo}>{archivo.slice(grupo.carpeta ? grupo.carpeta.length + 1 : 0)}</button></li>
                {/each}</ul>
              </details></li>
            {/each}
          </ul>
        {:else}
          <EstadoVacio icono="buscar" titulo={busqueda.trim() ? 'El filtro no encontró archivos en este índice' : 'El commit no contiene archivos de código indexados'}>
            {#if busqueda.trim() && limpiarBusqueda}
              <button class="b control-vista" onclick={limpiarBusqueda}>Limpiar búsqueda</button>
            {:else}
              <button class="b control-vista" disabled={ocupado} onclick={calcular}>Actualizar directorio</button>
            {/if}
          </EstadoVacio>
        {/if}
      </Tarjeta>
      {#if archivos.length || elegido}<Tarjeta titulo="Relaciones directas">
        {#if elegido}
          <code>{elegido}</code>
          {#if relaciones.length}
            <ul aria-label="Relaciones del archivo seleccionado" use:navegarFilas>
              {#each relaciones as r}
                <li><button class="b fila-escritorio relacion" data-fila onclick={() => elegido = r.desde === elegido ? r.hacia : r.desde}>
                  <strong>{r.desde === elegido ? r.hacia : r.desde}</strong>
                  <small>{r.desde === elegido ? `Importa (${r.tipo})` : `Usado por (${r.tipo})`}</small>
                </button></li>
              {/each}
            </ul>
          {:else}
            <EstadoVacio icono="nodo" titulo="Sin relaciones locales para este archivo">
              <button class="b control-vista" onclick={() => elegido = ''}>Quitar selección</button>
            </EstadoVacio>
          {/if}
        {:else if archivos.length}
          <EstadoVacio icono="nodo" titulo="Selecciona un archivo para consultar sus relaciones">
            <button class="b control-vista" onclick={() => elegido = archivos[0]}>Ver primer archivo</button>
          </EstadoVacio>
        {/if}
      </Tarjeta>{/if}
    </div>
  {:else if !error}
    <Tarjeta titulo="Árbol y relaciones">
      {#if ocupado}
        <EstadoVacio tipo="cargando" titulo="Cargando el directorio…" />
      {:else}
        <EstadoVacio icono="codigo" titulo="Calcula el índice para explorar el código">
          <button class="b control-vista" disabled={!datos} onclick={calcular}>Calcular y activar</button>
        </EstadoVacio>
      {/if}
    </Tarjeta>
  {/if}
  <ComoFunciona>
    <p>Se lee el último commit y se excluyen los cambios locales. El análisis estático aproxima las relaciones. Las referencias sin resolver pueden incluir dependencias externas y rutas calculadas.</p>
    <p>Admite TypeScript, Svelte, Rust y Python. Procesa hasta 256 archivos, 64 KiB por archivo, 4 MiB de fuentes y 8 segundos. Conserva tres commits por proyecto y aporta hasta 4 KiB de contexto por turno. El cálculo no ejecuta el código.</p>
  </ComoFunciona>
</PaginaHerramienta>

<style>
  .columnas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,18rem),1fr)); gap:14px; }
  .arbol { max-height:24rem; overflow:auto; }
  summary { padding-inline:6px; border-radius:var(--r-control); cursor:default; }
  summary:hover { background:var(--hover); }
  details > ul { padding-inline-start:12px; }
  .relacion { align-items:start; flex-direction:column; gap:2px; }
  small { color:var(--txt2); }
  code { overflow-wrap:anywhere; }
</style>
