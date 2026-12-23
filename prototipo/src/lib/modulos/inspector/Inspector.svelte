<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack, type Snippet } from 'svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { resumirCambios } from '$lib/ui/pagina/metricasHerramientasModelo';
  import VacioProyecto from '../proyecto/VacioProyecto.svelte';
  import '../proyecto/codigo.css';
  import Carpeta from './Carpeta.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import { contenido, diferencias, cambios, archivosCambiados, type Cambio } from './servicio';
  import VistaArchivoBinario from './VistaArchivoBinario.svelte';
  import { arbolCambios, marcaCambio, type RamaCambios } from './cambiosArbolModelo';
  import { esImagen } from '../proyecto/diffModelo';
  import { etiquetaEstadoGit } from './estadoGit';
  import type { LineaDiff } from '$lib/servicios/vistaCambios';

  type Modo = 'archivos' | 'cambios';
  let { repo, modoInicial = 'archivos', alCambiar, revisionTarea, alElegirCarpeta, integrada = true, totalProyectos, conCarpeta, controles: controlesProyecto, estado }: {
    repo: string; modoInicial?: Modo; alCambiar?: (modo: Modo) => void; revisionTarea?: Snippet<[Snippet]>; alElegirCarpeta?: () => void; integrada?: boolean; totalProyectos?: number; conCarpeta?: number; controles?: Snippet; estado?: Snippet;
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

<section class={integrada ? 'codigo-integrado' : 'panel-aplicacion inspector-pagina'} aria-label="Inspector de código">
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
            {#key `${repo}:${revisionArbol}`}<Carpeta {repo} {elegir} rutaActiva={ruta} {integrada} />{/key}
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
    <BarraHerramientas titulo="Inspector" />
    <div class="herramientas-inspector">
      <div class="grupo-controles">
        {@render controlesProyecto?.()}
        {@render segmento()}
        {#if modo === 'cambios' && repo}
          {@const resumen = resumirCambios(lista)}
          {#if cambiosCargados}
            <span class="resumen-callado">{resumen.total} con cambios · {resumen.sinSeguimiento} sin seguimiento · {resumen.protegidos} {resumen.protegidos === 1 ? 'protegida' : 'protegidas'}</span>
          {/if}
        {:else if totalProyectos !== undefined}
          <span class="resumen-callado">{totalProyectos} {totalProyectos === 1 ? 'proyecto' : 'proyectos'}{conCarpeta === undefined ? '' : ` · ${conCarpeta} con carpeta`}</span>
        {/if}
      </div>
      <div class="grupo-controles">
        {#if repo}
          <BotonPagina tamano="fila" variante="discreto" disabled={leyendoCambios} ocupado={leyendoCambios} textoOcupado="Actualizando…" onclick={actualizar}>Actualizar</BotonPagina>
        {:else}
          <BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>
        {/if}
      </div>
    </div>

    {#if estado}
      <PaginaQuimera etiqueta="Inspector">{@render estado()}</PaginaQuimera>
    {:else if !repo}
      <PaginaQuimera etiqueta="Inspector">
        <VacioPagina frase="Este proyecto todavía no tiene carpeta local">
          {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>{/snippet}
        </VacioPagina>
      </PaginaQuimera>
    {:else if modo === 'cambios' && !lista.length && !ruta}
      <PaginaQuimera etiqueta="Inspector">
        {@render filtroIndice()}
        {#if errorCambios}
          <div role="alert">
            <VacioPagina frase={`No se pudieron leer los cambios · ${errorCambios}`}>
              {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => revision++}>Reintentar</BotonPagina>{/snippet}
            </VacioPagina>
          </div>
        {:else if leyendoCambios || !cambiosCargados}
          <CargaEscritorio mensaje="Leyendo cambios…" />
        {:else}
          <VacioPagina frase="No hay cambios en el repositorio">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => cambiar('archivos')}>Ver archivos</BotonPagina>{/snippet}
          </VacioPagina>
        {/if}
      </PaginaQuimera>
    {:else}
      <div class="inspector-layout">
        <aside class="arbol-web" aria-label={modo === 'archivos' ? 'Archivos del proyecto' : 'Cambios de Git'} use:navegarFilas>
          {#if modo === 'cambios'}
            {@render filtroIndice()}
            {#if errorCambios}
              <div class="aviso-arbol" role="alert">
                <p>{lista.length ? 'Sin actualizar. ' : ''}{errorCambios}</p>
                <BotonPagina tamano="fila" variante="suave" onclick={() => revision++}>Reintentar</BotonPagina>
              </div>
            {/if}
          {/if}
          {#if modo === 'archivos'}
            {#key `${repo}:${revisionArbol}`}<Carpeta {repo} {elegir} rutaActiva={ruta} {integrada} />{/key}
          {:else}
            {@render filas()}
          {/if}
        </aside>

        <main class="contenido-web" aria-label="Contenido" aria-busy={cargando}>
          {#if ruta}
            {@render ficha()}
          {:else}
            <div class="vacio-contenido">
              <p class="titulo-vacio">{modo === 'archivos' ? 'Elegí un archivo para leerlo' : 'Elegí un archivo para ver qué cambió'}</p>
              {#if modo === 'archivos'}<code class="ruta-repo">{repo}</code>{/if}
            </div>
          {/if}
        </main>
      </div>
    {/if}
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
    <div class="modos-inspector" role="group" aria-label="Vista del inspector">
      <button type="button" aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button>
      <button type="button" aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button>
    </div>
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
    <button class={integrada ? 'archivo' : 'cambio-fila'} data-fila aria-current={c.ruta === ruta ? 'true' : undefined} title={c.ruta} onclick={e => elegir(c.ruta, c.aviso, e.detail > 0)}>
      <span class="nombre">{c.ruta.split('/').at(-1)}</span><small>{marcaCambio(c.estado)}{c.aviso ? ' · Protegido' : ''}</small>
    </button>
  {/each}
{/snippet}

{#snippet ficha()}
  {#key ruta}
    <div class="detalle-web" in:alternarMovimiento={fundido}>
      <header class="cabecera-web">
        <h2>{ruta}</h2>
        <p class="meta-web">
          {restriccion ? 'Restringido' : 'Solo lectura'}{cambio ? ` · ${etiquetaEstadoGit(cambio.estado)} · ${indice ? 'Índice' : 'Carpeta de trabajo'}` : ''}
        </p>
      </header>
      <div class="lectura-web">{@render lectura()}</div>
    </div>
  {/key}
{/snippet}

{#snippet lectura()}
  {#if cargando}<CargaEscritorio mensaje={modo === 'archivos' ? 'Leyendo archivo…' : 'Leyendo diferencias…'} />
  {:else if restriccion}<p class="estado-escritorio" role="status">{restriccion}</p>
  {:else if imagen || /binari[oa]/i.test(error)}
    <VistaArchivoBinario {repo} {ruta} {integrada} antes={modo === 'cambios' ? 'HEAD' : undefined} despues={modo === 'cambios' && indice ? 'indice' : 'local'} />
  {:else if error && integrada}
    <EstadoVacio tipo="error" titulo="No se pudo leer la selección" detalle={error}>
      <button class="control-vista" onclick={() => elegir(ruta, null)}>Reintentar</button>
    </EstadoVacio>
  {:else if error}
    <div role="alert">
      <VacioPagina frase={`No se pudo leer la selección · ${error}`}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => elegir(ruta, null)}>Reintentar</BotonPagina>{/snippet}
      </VacioPagina>
    </div>
  {:else if modo === 'archivos'}
    {#if texto}<textarea class="texto-codigo" readonly value={texto} spellcheck="false" aria-label={`Contenido de ${ruta}`}></textarea>
    {:else}<p class="estado-escritorio">El archivo está vacío.</p>{/if}
  {:else}
    {#key indice}<DiffPrompt {lineas} titulo={`Cambios de ${ruta}`} />{/key}
    {#if !lineas.some(l => l.tipo !== 'igual')}<p class="estado-escritorio">No hay diferencias de contenido respecto a HEAD.</p>{/if}
  {/if}
{/snippet}

<style>
  .codigo-integrado { block-size: 100%; min-block-size: 0; }
  .inspector-pagina {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--hoy-fondo);
    color: var(--txt);
    font: 14px/1.45 var(--sans);
    container-type: inline-size;
  }
  .herramientas-inspector {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 14px;
    padding: 8px clamp(16px, 3cqi, 32px);
    border-bottom: 1px solid var(--linea);
  }
  .grupo-controles { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; }
  .modos-inspector { display: flex; flex-wrap: wrap; gap: 6px; }
  .modos-inspector button {
    min-height: 34px;
    padding: 6px 14px;
    border: 0;
    border-radius: 17px;
    background: transparent;
    box-shadow: none;
    color: var(--txt2);
    font: 500 14px var(--sans);
  }
  .modos-inspector button:hover { background: var(--hoy-fila); color: var(--txt); }
  .modos-inspector button[aria-pressed='true'] { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .modos-inspector button:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .resumen-callado { color: var(--txt2); font-size: 13px; }
  .inspector-layout {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(220px, 280px) minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
  }
  .arbol-web {
    min-width: 0;
    overflow: auto;
    padding: 12px 10px;
    border-inline-end: 1px solid var(--linea);
  }
  .contenido-web {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
    padding: 20px clamp(20px, 3cqi, 40px);
  }
  .detalle-web { flex: 1; display: flex; flex-direction: column; min-height: 0; gap: 14px; }
  .cabecera-web { display: grid; gap: 4px; padding-bottom: 12px; border-bottom: 1px solid var(--linea); }
  .cabecera-web h2 { margin: 0; color: var(--hoy-titulo); font: 700 22px/1.2 var(--titulo); overflow-wrap: anywhere; user-select: text; }
  .meta-web { margin: 0; color: var(--txt2); font-size: 13px; }
  .lectura-web { flex: 1; display: flex; flex-direction: column; min-height: 0; }
  .lectura-web textarea {
    flex: 1;
    min-height: 18rem;
    width: 100%;
    box-sizing: border-box;
    resize: none;
    white-space: pre;
    padding: 16px;
    border: 0;
    border-radius: 12px;
    background: var(--hoy-fila);
    color: var(--txt);
    font: 13px/1.6 var(--mono);
    user-select: text;
  }
  .lectura-web :global(.diff-prompt) {
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
    backdrop-filter: none;
  }
  .lectura-web :global(.diff-prompt .encabezado) { padding: 0 0 8px; border: 0; }
  .lectura-web :global(.diff-prompt .segmento) { gap: 6px; padding: 0; border: 0; background: transparent; }
  .lectura-web :global(.diff-prompt .seg-btn) {
    height: auto;
    min-height: 30px;
    padding: 4px 12px;
    border: 0;
    border-radius: 15px;
    color: var(--txt2);
    box-shadow: none;
  }
  .lectura-web :global(.diff-prompt .seg-btn.activo) { background: var(--hoy-suave); color: var(--hoy-titulo); }
  .lectura-web :global(.diff-prompt .seg-btn:focus-visible) { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .lectura-web :global(.diff-prompt :is(.cuerpo, .tipo-vacia)) { background: transparent; }
  .lectura-web :global(.diff-prompt .tipo-agregada) { background: color-mix(in srgb, var(--figura-curso) 17%, transparent); }
  .lectura-web :global(.diff-prompt .tipo-quitada) { background: color-mix(in srgb, var(--figura-atencion) 15%, transparent); }
  .vacio-contenido { display: grid; gap: 8px; padding-top: 24px; max-width: 60ch; }
  .titulo-vacio { margin: 0; color: var(--hoy-titulo); font: 700 24px/1.15 var(--titulo); }
  .ruta-repo { color: var(--txt2); font-family: var(--mono); font-size: 13px; overflow-wrap: anywhere; user-select: text; }
  .indice { display: flex; align-items: center; gap: 6px; padding: 3px 8px 8px; color: var(--txt2); font-size: var(--f-sec); }
  .inspector-pagina .indice { padding-block-start: 4px; font-size: 13px; }
  .carpeta { padding-inline-start: 9px; border-inline-start: 1px solid var(--linea); }
  .carpeta summary { padding: 5px 2px; font-size: 12px; }
  .inspector-pagina .carpeta { padding-inline-start: 10px; }
  .inspector-pagina .carpeta summary { padding-inline: 4px; font-size: 13px; color: var(--txt); }
  .cambio-fila {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--txt);
    text-align: start;
    font: 13px var(--sans);
  }
  .cambio-fila:hover { background: var(--hoy-fila); }
  .cambio-fila[aria-current='true'] { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .cambio-fila small { color: var(--txt2); font-size: 13px; }
  .aviso-arbol { padding: 8px; color: var(--hoy-rojo-texto); font-size: 13px; display: grid; gap: 8px; }
  .aviso-arbol p { margin: 0; overflow-wrap: anywhere; }
  .inspector-pagina .estado-escritorio { color: var(--txt2); font-size: 14px; }
  textarea {
    flex: 1;
    min-height: 9rem;
    width: 100%;
    resize: none;
    white-space: pre;
    padding: 10px;
    border: 1px solid var(--linea);
    border-radius: var(--r-control);
    background: var(--campo);
    color: var(--txt);
    font: var(--f-sec)/1.6 var(--mono);
    user-select: text;
  }
  @container (max-width: 680px) {
    .inspector-layout { grid-template-columns: minmax(0, 1fr); }
    .arbol-web { max-height: 220px; border-inline-end: 0; border-bottom: 1px solid var(--linea); }
  }
</style>
