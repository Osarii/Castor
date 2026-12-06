<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import Carpeta from './Carpeta.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, segmentado } from '$lib/ui/movimiento';
  import { contenido, diferencias, cambios, type Cambio } from './servicio';
  import { etiquetaEstadoGit } from './estadoGit';
  import type { LineaDiff } from '$lib/servicios/vistaCambios';

  type Modo = 'archivos' | 'cambios';
  let { repo, modoInicial = 'archivos', integrada = true, controles, estado }: {
    repo: string; modoInicial?: Modo; integrada?: boolean; controles?: Snippet; estado?: Snippet;
  } = $props();
  let modo = $state(untrack(() => modoInicial));
  let ruta = $state(''), texto = $state(''), error = $state(''), restriccion = $state<string | null>(null);
  let cargando = $state(false), indice = $state(false), revision = $state(0), revisionArbol = $state(0);
  let lineas = $state<LineaDiff[]>([]);
  let lista = $state<Cambio[]>([]), errorCambios = $state(''), leyendoCambios = $state(false);
  let conPuntero = $state(false);
  const cambio = $derived(lista.find(item => item.ruta === ruta));
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  let versionLectura = 0;

  $effect(() => {
    void repo;
    untrack(() => { limpiar(); lista = []; errorCambios = ''; leyendoCambios = false; });
  });
  $effect(() => {
    const carpeta = repo;
    void revision;
    if (!carpeta || modo !== 'cambios') return;
    let activa = true;
    leyendoCambios = true; errorCambios = '';
    void cambios(carpeta).then(c => { if (activa) lista = c; })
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
    if (valor !== modo) { limpiar(); modo = valor; }
  }
  function actualizar() {
    limpiar();
    if (modo === 'archivos') revisionArbol++;
    else revision++;
  }
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Inspector de código">
  <BarraHerramientas titulo={integrada ? undefined : 'Inspector'} subtitulo={integrada ? undefined : repo || undefined}>
    {@render controles?.()}
    {#if repo}
      <nav class="segmentado-vista" aria-label="Vista del inspector" use:segmentado={modo}>
        <button aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button>
        <button aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button>
      </nav>
      <button class="control-vista icono-vista" aria-label="Actualizar inspector" title="Actualizar inspector" onclick={actualizar}><Icono nombre="girando" /></button>
    {/if}
  </BarraHerramientas>


  {#if estado}<div class="aviso">{@render estado()}</div>{/if}
  {#if !repo}
    {#if !estado}
      <div class="aviso"><EstadoVacio icono="codigo" titulo="Este proyecto todavía no tiene carpeta local" detalle="Configura la carpeta del repositorio en el proyecto para consultar sus archivos y cambios." /></div>
    {/if}
  {:else}
    <div class="division-escritorio" data-momento-contenido>
      <aside class="lateral-escritorio" aria-label="Exploración del proyecto" use:navegarFilas>
        <h3 class="titulo-lista-escritorio">{modo === 'archivos' ? 'Archivos del proyecto' : 'Cambios de Git'}</h3>
        {#if modo === 'archivos'}
          {#key `${repo}:${revisionArbol}`}<Carpeta {repo} {elegir} rutaActiva={ruta} />{/key}
        {:else}
          <label class="indice"><input type="checkbox" checked={indice} onchange={e => { indice = e.currentTarget.checked; if (ruta) void elegir(ruta, restriccion); }} /> Cambios preparados</label>
          {#if leyendoCambios}<CargaEscritorio mensaje="Leyendo cambios…" />{/if}
          {#if errorCambios}
            <p class="estado-escritorio" role="alert">{lista.length ? 'Sin actualizar. ' : ''}{errorCambios}</p>
            <button class="control-vista" onclick={() => revision++}>Reintentar</button>
          {/if}
          {#each lista as c (c.ruta)}
            <button class="fila-escritorio cambio" data-fila aria-current={c.ruta === ruta ? 'true' : undefined} onclick={e => elegir(c.ruta, c.aviso, e.detail > 0)}>
              <span>{c.ruta}</span><small>{etiquetaEstadoGit(c.estado)}{c.aviso ? ' · Protegido' : ''}</small>
            </button>
          {/each}
          {#if !leyendoCambios && !errorCambios && !lista.length}<p class="estado-escritorio">No hay cambios en el repositorio.</p>{/if}
        {/if}
      </aside>
      <div class="inspector-escritorio lectura" aria-busy={cargando}>
        {#if !ruta}
          <EstadoVacio icono="codigo" titulo={modo === 'archivos' ? 'Selecciona un archivo' : 'Selecciona un cambio'}
            detalle={modo === 'archivos' ? 'Abre una carpeta en la lista y elige un archivo para consultar sus propiedades y contenido.' : 'Elige una ruta de la lista para revisar las diferencias respecto a HEAD.'} />
        {:else}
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
              {#if cargando}<CargaEscritorio mensaje={modo === 'archivos' ? 'Leyendo archivo…' : 'Leyendo diferencias…'} />
              {:else if restriccion}<p class="estado-escritorio" role="status">{restriccion}</p>
              {:else if error}
                <EstadoVacio tipo="error" titulo="No se pudo leer la selección" detalle={error}>
                  <button class="control-vista" onclick={() => elegir(ruta, null)}>Reintentar</button>
                </EstadoVacio>
              {:else if modo === 'archivos'}
                <h3>Contenido</h3>
                {#if texto}<textarea readonly value={texto} spellcheck="false" aria-label={`Contenido de ${ruta}`}></textarea>
                {:else}<p class="estado-escritorio">El archivo está vacío.</p>{/if}
              {:else}
                {#key indice}<DiffPrompt {lineas} titulo={`Cambios de ${ruta}`} />{/key}
                {#if !lineas.some(l => l.tipo !== 'igual')}<p class="estado-escritorio">No hay diferencias de contenido respecto a HEAD.</p>{/if}
              {/if}
            </div>
          {/key}
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .aviso { padding:10px; }
  .indice { display:flex; align-items:center; gap:6px; padding:3px 8px 8px; color:var(--txt2); font-size:var(--f-sec); }
  .cambio { display:grid; gap:2px; }
  .lectura { overflow-wrap:anywhere; }
  .detalle { min-height:100%; display:flex; flex-direction:column; gap:10px; }
  h3 { margin:0; font-size:var(--f-base); }
  dl { margin:6px 0; }
  dl div { display:grid; grid-template-columns:minmax(72px,.45fr) minmax(0,1fr); gap:10px; padding:7px 0; border-bottom:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; user-select:text; }
  textarea { flex:1; min-height:9rem; width:100%; resize:none; white-space:pre; padding:10px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:var(--f-sec)/1.6 var(--mono); user-select:text; }
</style>
