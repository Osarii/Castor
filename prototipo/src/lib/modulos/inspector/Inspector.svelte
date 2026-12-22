<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack, type Snippet } from 'svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { resumirCambios } from '$lib/ui/pagina/metricasHerramientasModelo';
  import VacioProyecto from '../proyecto/VacioProyecto.svelte';
  import '../proyecto/codigo.css';
  import Carpeta from './Carpeta.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, segmentado, relleno } from '$lib/ui/movimiento';
  import { contenido, diferencias, cambios, archivosCambiados, type Cambio } from './servicio';
  import VistaArchivoBinario from './VistaArchivoBinario.svelte';
  import { arbolCambios, marcaCambio, type RamaCambios } from './cambiosArbolModelo';
  import { esImagen } from '../proyecto/diffModelo';
  import { etiquetaEstadoGit } from './estadoGit';
  import type { LineaDiff } from '$lib/servicios/vistaCambios';

  type Modo = 'archivos' | 'cambios';
  let { repo, modoInicial = 'archivos', alCambiar, revisionTarea, alElegirCarpeta, integrada = true, proyecto, totalProyectos, conCarpeta, controles: controlesProyecto, estado }: {
    repo: string; modoInicial?: Modo; alCambiar?: (modo: Modo) => void; revisionTarea?: Snippet<[Snippet]>; alElegirCarpeta?: () => void; integrada?: boolean; proyecto?: string; totalProyectos?: number; conCarpeta?: number; controles?: Snippet; estado?: Snippet;
  } = $props();
  let modo = $state(untrack(() => modoInicial));
  $effect(() => { const solicitado = modoInicial; if (alCambiar) untrack(() => cambiar(solicitado)); });
  let ruta = $state(''), texto = $state(''), error = $state(''), restriccion = $state<string | null>(null);
  let cargando = $state(false), indice = $state(false), revision = $state(0), revisionArbol = $state(0);
  let lineas = $state<LineaDiff[]>([]);
  let lista = $state<Cambio[]>([]), errorCambios = $state(''), leyendoCambios = $state(false);
  let cambiosCargados = $state(false);
  let conPuntero = $state(false);
  const arbolModificado = $derived(arbolCambios(lista));
  const imagen = $derived(esImagen(ruta));
  const cambio = $derived(lista.find(item => item.ruta === ruta));
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  let versionLectura = 0;

  $effect(() => {
    void repo;
    untrack(() => { limpiar(); lista = []; errorCambios = ''; leyendoCambios = false; cambiosCargados = false; });
  });
  $effect(() => {
    const carpeta = repo;
    void revision;
    if (!carpeta || modo !== 'cambios' || revisionTarea) return;
    let activa = true;
    leyendoCambios = true; errorCambios = '';
    void (alCambiar ? archivosCambiados(carpeta) : cambios(carpeta)).then(c => { if (activa) { lista = c; cambiosCargados = true; } })
      .catch(e => { if (activa) errorCambios = String(e); })
      .finally(() => { if (activa) leyendoCambios = false; });
    return () => { activa = false; };
  });

  async function elegir(archivo: string, aviso: string | null, puntero = false) {
    const carpeta = repo;
    const version = ++versionLectura;
    const vigente = () => version === versionLectura && carpeta === repo;
    conPuntero = puntero;
    ruta = archivo; texto = ''; lineas = []; restriccion = aviso; error = ''; cargando = !aviso;
    if (aviso) return;
    if (esImagen(archivo)) { cargando = false; return; }
    try {
      if (modo === 'archivos') { const t = await contenido(carpeta, archivo); if (vigente()) texto = t; }
      else { const l = await diferencias(carpeta, archivo, indice); if (vigente()) lineas = l; }
    } catch (e) { if (vigente()) error = String(e); }
    finally { if (vigente()) cargando = false; }
  }
  function limpiar() {
    versionLectura++; ruta = ''; texto = ''; lineas = []; error = ''; restriccion = null; cargando = false;
  }
  function cambiar(valor: Modo) {
    if (valor !== modo) { limpiar(); modo = valor; alCambiar?.(valor); }
  }
  function actualizar() {
    limpiar();
    if (modo === 'archivos') revisionArbol++;
    else revision++;
  }
</script>

<section class={integrada ? 'codigo-integrado' : 'panel-aplicacion vista-escritorio'} aria-label="Inspector de código">
  {#if integrada}
    {#if modo === 'cambios' && revisionTarea}{@render revisionTarea(selector)}
    {:else if !repo}
      {#if revisionTarea}<div class="alto-codigo suelto">{@render selector()}</div>{/if}
      <VacioProyecto titulo="Este proyecto no tiene carpeta" detalle="Elegí dónde está el código para ver sus archivos y sus cambios.">
        {#if alElegirCarpeta}<button type="button" class="control-vista primaria-vista" use:relleno onclick={alElegirCarpeta}>Elegir carpeta</button>{/if}
      </VacioProyecto>
    {:else}
      <div class="codigo-proyecto" data-momento-contenido>
        <aside class="arbol-codigo" aria-label="Exploración del proyecto" use:navegarFilas>
          <div class="alto-codigo">{@render selector()}
            <button type="button" class="control-vista icono-vista" aria-label="Actualizar" title="Actualizar" onclick={actualizar}><Icono nombre="girando" /></button></div>
          {#if modo === 'archivos'}
            {#key `${repo}:${revisionArbol}`}<Carpeta {repo} {elegir} rutaActiva={ruta} />{/key}
          {:else}
            {@render filtroIndice()}
            {#if leyendoCambios && !lista.length}<CargaEscritorio mensaje="Leyendo cambios…" />{/if}
            {#if errorCambios}
              <p class="nota-codigo error" role="alert">{lista.length ? 'Sin actualizar. ' : ''}{errorCambios}</p>
              <button type="button" class="control-vista" onclick={() => revision++}>Reintentar</button>
            {/if}
            {@render filas()}
          {/if}
        </aside>
        <section class="lee-codigo" aria-label="Contenido" aria-busy={cargando}>
          {#if ruta}
            <header class="cabecera-codigo"><h2>{ruta}</h2>
              <small>{restriccion ? 'Restringido' : cambio ? `${etiquetaEstadoGit(cambio.estado)}${indice ? ', preparado' : ''}` : 'Solo lectura'}</small></header>
            {@render lectura()}
          {:else if modo === 'cambios' && cambiosCargados && !lista.length && !errorCambios}
            <div class="centro-codigo"><h2>No hay cambios</h2><p>Todo lo que hay en la carpeta ya está guardado en el historial del proyecto.</p></div>
          {:else}
            <div class="centro-codigo"><p>{modo === 'archivos' ? 'Elegí un archivo para leerlo.' : 'Elegí un archivo para ver qué cambió.'}</p></div>
          {/if}
        </section>
      </div>
    {/if}
  {:else}
    <PaginaHerramienta titulo="Inspector" expandir ocupado={leyendoCambios}>
      {#snippet controles()}
        {@render controlesProyecto?.()}
        {@render segmento()}
      {/snippet}
      {#snippet principal()}
        {#if repo}
          <button class="control-vista primaria-vista" use:relleno disabled={leyendoCambios} onclick={actualizar}>
            <Icono nombre="girando" /><EtiquetaRodante>Actualizar</EtiquetaRodante>
          </button>
        {:else}
          <button class="control-vista primaria-vista" use:relleno onclick={() => irSeccion('lista-proyectos')}><EtiquetaRodante>Ver proyectos</EtiquetaRodante></button>
        {/if}
      {/snippet}
      {#snippet metricas()}
        {#if modo === 'cambios' && repo}
          {@const resumen = resumirCambios(lista)}
          <TarjetaMetrica etiqueta="Rutas con cambios" valor={cambiosCargados ? resumen.total : undefined} />
          <TarjetaMetrica etiqueta="Sin seguimiento" valor={cambiosCargados ? resumen.sinSeguimiento : undefined} />
          <TarjetaMetrica etiqueta="Rutas protegidas" valor={cambiosCargados ? resumen.protegidos : undefined} />
        {:else}
          <TarjetaMetrica etiqueta="Proyectos" valor={totalProyectos} />
          <TarjetaMetrica etiqueta="Con carpeta local" valor={totalProyectos === undefined ? undefined : conCarpeta} />
          <TarjetaMetrica etiqueta="Proyecto seleccionado" valor={proyecto} />
        {/if}
      {/snippet}
      {#if estado}<Tarjeta>{@render estado()}</Tarjeta>{/if}
      {#if !repo}
        {#if !estado}
          <Tarjeta>
            <EstadoVacio icono="codigo" titulo="Este proyecto todavía no tiene carpeta local">
              <button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
            </EstadoVacio>
          </Tarjeta>
        {/if}
      {:else}
        {#if modo === 'cambios'}
          {@render filtroIndice()}
          {#if errorCambios}
            <Tarjeta>
              <EstadoVacio tipo="error" titulo={lista.length ? 'Cambios sin actualizar' : 'No se pudieron leer los cambios'} detalle={errorCambios}>
                <button class="control-vista" onclick={() => revision++}>Reintentar</button>
              </EstadoVacio>
            </Tarjeta>
          {/if}
        {/if}
        {#if modo === 'archivos' || lista.length || ruta}
          <div class="columnas-herramienta">
            <Tarjeta titulo={modo === 'archivos' ? 'Archivos del proyecto' : 'Cambios de Git'}>
              <nav aria-label="Exploración del proyecto" use:navegarFilas>
                {#if modo === 'archivos'}
                  {#key `${repo}:${revisionArbol}`}<Carpeta {repo} {elegir} rutaActiva={ruta} />{/key}
                {:else}
                  {@render filas()}
                {/if}
              </nav>
            </Tarjeta>
            {#if ruta}
              <Tarjeta titulo="Detalle">
                {@render ficha()}
              </Tarjeta>
            {:else}
              <Tarjeta titulo={modo === 'archivos' ? 'Repositorio local' : 'Detalle del cambio'}>
                {#if modo === 'archivos'}<code class="ruta-repo">{repo}</code>{/if}
                <p class="indicacion">{modo === 'archivos' ? 'Selecciona un archivo para consultar su contenido.' : 'Selecciona una ruta para revisar sus diferencias.'}</p>
              </Tarjeta>
            {/if}
          </div>
        {:else if !errorCambios}
          <Tarjeta>
            {#if leyendoCambios || !cambiosCargados}
              <CargaEscritorio mensaje="Leyendo cambios…" />
            {:else}
              <EstadoVacio icono="codigo" titulo="No hay cambios en el repositorio">
                <button class="control-vista" onclick={() => cambiar('archivos')}>Ver archivos</button>
              </EstadoVacio>
            {/if}
          </Tarjeta>
        {/if}
      {/if}
      <ComoFunciona>
        <p>El inspector lee la carpeta del proyecto. En Cambios, puedes revisar las diferencias de la carpeta de trabajo o las que están preparadas en el índice de Git.</p>
      </ComoFunciona>
    </PaginaHerramienta>
  {/if}
</section>

{#snippet selector()}
  <div class="modos-codigo" role="group" aria-label="Qué ver">
    <button type="button" aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button>
    <button type="button" aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button>
  </div>
{/snippet}

{#snippet segmento()}
  {#if repo || revisionTarea}
    <nav class="segmentado-vista" aria-label="Vista del inspector" use:segmentado={{ valor: modo, rapido: true }}>
      <button aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button>
      <button aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button>
    </nav>
  {/if}
{/snippet}

{#snippet filtroIndice()}
  <label class="indice"><input type="checkbox" checked={indice} onchange={e => { indice = e.currentTarget.checked; if (ruta) void elegir(ruta, restriccion); }} /> Cambios preparados</label>
{/snippet}

{#snippet filas()}
  {@render rama(arbolModificado.principales)}
  {#if arbolModificado.generados.archivos.length || arbolModificado.generados.carpetas.size}
    <details use:plegable class="carpeta"><summary>Generados y archivos de bloqueo</summary>{@render rama(arbolModificado.generados)}</details>
  {/if}
{/snippet}

{#snippet rama(nodo: RamaCambios)}
  {#each nodo.carpetas as [nombre, subcarpeta] (nombre)}
    <details use:plegable class="carpeta" open><summary>{nombre}/</summary>{@render rama(subcarpeta)}</details>
  {/each}
  {#each nodo.archivos as c (c.ruta)}
    <button class={integrada ? 'archivo' : 'fila-escritorio cambio'} data-fila aria-current={c.ruta === ruta ? 'true' : undefined} title={c.ruta} onclick={e => elegir(c.ruta, c.aviso, e.detail > 0)}>
      <span class="nombre">{c.ruta.split('/').at(-1)}</span><small>{marcaCambio(c.estado)}{c.aviso ? ' · Protegido' : ''}</small>
    </button>
  {/each}
{/snippet}

{#snippet ficha()}
  {#key ruta}
    <div class="detalle" in:alternarMovimiento={fundido}>
      <section aria-label="Propiedades del archivo">
        <h3>Propiedades</h3>
        <dl>
          <div><dt>Ruta</dt><dd><code>{ruta}</code></dd></div>
          <div><dt>Acceso</dt><dd>{restriccion ? 'Restringido' : 'Solo lectura'}</dd></div>
          {#if cambio}
            <div><dt>Estado en Git</dt><dd>{etiquetaEstadoGit(cambio.estado)}</dd></div>
            <div><dt>Origen</dt><dd>{indice ? 'Índice' : 'Carpeta de trabajo'}</dd></div>
          {/if}
        </dl>
      </section>
      {@render lectura()}
    </div>
  {/key}
{/snippet}

{#snippet lectura()}
      {#if cargando}<CargaEscritorio mensaje={modo === 'archivos' ? 'Leyendo archivo…' : 'Leyendo diferencias…'} />
      {:else if restriccion}<p class="estado-escritorio" role="status">{restriccion}</p>
      {:else if imagen || /binari[oa]/i.test(error)}
        <VistaArchivoBinario {repo} {ruta} antes={modo === 'cambios' ? 'HEAD' : undefined} despues={modo === 'cambios' && indice ? 'indice' : 'local'} />
      {:else if error}
        <EstadoVacio tipo="error" titulo="No se pudo leer la selección" detalle={error}>
          <button class="control-vista" onclick={() => elegir(ruta, null)}>Reintentar</button>
        </EstadoVacio>
      {:else if modo === 'archivos'}
        {#if !integrada}<h3>Contenido</h3>{/if}
        {#if texto}<textarea class="texto-codigo" readonly value={texto} spellcheck="false" aria-label={`Contenido de ${ruta}`}></textarea>
        {:else}<p class="estado-escritorio">El archivo está vacío.</p>{/if}
      {:else}
        {#key indice}<DiffPrompt {lineas} titulo={`Cambios de ${ruta}`} />{/key}
        {#if !lineas.some(l => l.tipo !== 'igual')}<p class="estado-escritorio">No hay diferencias de contenido respecto a HEAD.</p>{/if}
      {/if}
{/snippet}

<style>
  .codigo-integrado { block-size:100%; min-block-size:0; }
  .ruta-repo { overflow-wrap:anywhere; user-select:text; }
  .indicacion { margin:0; color:var(--txt2); }
  .indice { display:flex; align-items:center; gap:6px; padding:3px 8px 8px; color:var(--txt2); font-size:var(--f-sec); }
  .carpeta { padding-inline-start:9px; border-inline-start:1px solid var(--linea); }
  .carpeta summary { padding:5px 2px; font-size:12px; }
  .cambio { display:grid; gap:2px; }
  .detalle { overflow-wrap:anywhere; display:flex; flex-direction:column; gap:10px; }
  h3 { margin:0; font-size:var(--f-base); }
  dl { margin:6px 0; }
  dl div { display:grid; grid-template-columns:minmax(72px,.45fr) minmax(0,1fr); gap:10px; padding:7px 0; border-bottom:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; user-select:text; }
  textarea { flex:1; min-height:9rem; width:100%; resize:none; white-space:pre; padding:10px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:var(--f-sec)/1.6 var(--mono); user-select:text; }
</style>
