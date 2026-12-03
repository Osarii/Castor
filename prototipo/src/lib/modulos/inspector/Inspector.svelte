<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Carpeta from './Carpeta.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import { contenido, diferencias, cambios, type Cambio } from './servicio';
  import { etiquetaEstadoGit } from './estadoGit';
  import type { LineaDiff } from '$lib/servicios/vistaCambios';
  let { repo }: { repo: string } = $props();
  let modo = $state<'archivos' | 'cambios'>('archivos');
  let ruta = $state(''), texto = $state(''), error = $state('');
  let cargando = $state(false), indice = $state(false), revision = $state(0);
  let lineas = $state<LineaDiff[]>([]);
  let lista = $state<Cambio[]>([]), errorCambios = $state(''), leyendoCambios = $state(false);
  let versionLectura = 0;
  $effect(() => {
    void repo;
    untrack(() => { limpiar(); lista = []; errorCambios = ''; leyendoCambios = false; });
  });
  $effect(() => {
    const carpeta = repo;
    void revision;
    if (modo !== 'cambios' || !carpeta) return;
    let activa = true;
    leyendoCambios = true; errorCambios = ''; lista = [];
    void cambios(carpeta).then(c => { if (activa) lista = c; }).catch(e => { if (activa) errorCambios = String(e); }).finally(() => { if (activa) leyendoCambios = false; });
    return () => { activa = false; };
  });
  async function elegir(archivo: string, aviso: string | null) {
    const carpeta = repo;
    const vigente = () => version === versionLectura && carpeta === repo;
    const version = ++versionLectura;
    ruta = archivo; texto = ''; lineas = []; error = aviso ?? ''; cargando = false;
    if (aviso) return;
    cargando = true;
    try {
      if (modo === 'archivos') { const t = await contenido(carpeta, archivo); if (vigente()) texto = t; }
      else { const l = await diferencias(carpeta, archivo, indice); if (vigente()) lineas = l; }
    } catch (e) { if (vigente()) error = String(e); }
    finally { if (vigente()) cargando = false; }
  }
  function limpiar() { versionLectura++; ruta = ''; texto = ''; lineas = []; error = ''; cargando = false; }
  function cambiar(valor: typeof modo) { limpiar(); modo = valor; }
</script>
<section transition:suave|global={{ soloOpacidad:true }} class="inspector" aria-label="Inspector de código">
  {#if !repo}
    <div class="vacio" role="status">
      <strong>Este proyecto todavía no tiene carpeta local</strong>
      <p>Configura la ruta del repositorio en el proyecto para consultar sus archivos.</p>
    </div>
  {:else}
    <header>
      <nav aria-label="Vista del inspector">
        <button class="b" aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button>
        <button class="b" aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button>
      </nav>
      <div class="acciones">
        <span class="pil hecha">Solo lectura</span>
        <button class="b fantasma" onclick={() => { limpiar(); revision++; }}>Actualizar</button>
      </div>
    </header>
    <div class="cuerpo">
      <aside aria-label="Exploración del proyecto">
        {#if modo === 'archivos'}{#key `${repo}:${revision}`}<Carpeta {repo} {elegir} rutaActiva={ruta} />{/key}
        {:else}
          <label><input type="checkbox" checked={indice} onchange={e => { indice = e.currentTarget.checked; if (ruta) void elegir(ruta, lista.find(c => c.ruta === ruta)?.aviso ?? null); }} /> Ver cambios preparados (índice Git)</label>
          {#if leyendoCambios}<p role="status">Leyendo cambios…</p>{/if}
          {#if errorCambios}<p transition:suave|global role="alert">{errorCambios}</p>{/if}
          {#each lista as c (c.ruta)}
            <button class="cambio" aria-current={c.ruta === ruta ? 'true' : undefined} onclick={() => elegir(c.ruta, c.aviso)}>
              <span>{c.ruta}</span>
              <small>{etiquetaEstadoGit(c.estado)}{c.aviso ? ' · Protegido' : ''}</small>
            </button>
          {/each}
          {#if !leyendoCambios && !errorCambios && !lista.length}<p>No hay cambios.</p>{/if}
        {/if}
      </aside>
      <div class="lectura" class:archivo={ruta && modo === 'archivos' && !cargando && !error} aria-busy={cargando}>
        {#if !ruta}<p>Selecciona un archivo para ver su contenido o sus cambios.</p>
        {:else if modo === 'archivos' || cargando || error}<h2>{ruta}</h2>{/if}
        {#if cargando}<p role="status">Leyendo archivo…</p>{:else if error}<p transition:suave|global role="alert">{error}</p>
        {:else if ruta && modo === 'archivos'}<textarea readonly value={texto} spellcheck="false" aria-label={`Contenido de ${ruta}`}></textarea>
        {:else if ruta}{#key `${ruta}:${indice}`}<DiffPrompt {lineas} titulo={`Cambios de ${ruta} · ${indice ? 'Índice' : 'Proyecto'}`} />{/key}{#if !lineas.some(l => l.tipo !== 'igual')}<p>No hay diferencias de contenido respecto a HEAD.</p>{/if}{/if}
      </div>
    </div>
  {/if}
</section>
<style>
  .inspector{display:flex;flex-direction:column;gap:12px;min-width:0;min-height:14rem;height:100%;color:var(--txt)}
  header{display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap}
  nav,.acciones{display:flex;align-items:center;gap:4px;flex-wrap:wrap}
  .acciones{margin-inline-start:auto}
  nav .b[aria-pressed="true"]{background:var(--sel);color:var(--pri-t);border-color:var(--linea2)}
  .cuerpo{display:grid;grid-template-columns:minmax(160px,28%) minmax(0,1fr);min-height:0;flex:1;gap:12px}
  aside{overflow:auto;border-right:1px solid var(--linea);padding-right:8px}
  label{display:flex;align-items:baseline;gap:4px;padding-block:4px 8px;font-size:var(--f-sec);color:var(--txt2)}
  p{margin:0;font-size:var(--f-sec);color:var(--txt2);overflow-wrap:anywhere}
  .cambio{display:grid;gap:2px;text-align:left;overflow-wrap:anywhere;padding:8px;width:100%;font-size:var(--f-sec);border-radius:var(--r-control)}
  .cambio small{font-size:inherit;color:var(--txt2)}
  .cambio:hover{background:var(--hover)}
  .cambio[aria-current="true"]{background:var(--sel);color:var(--pri-t)}
  .cambio[aria-current="true"] span{font-weight:600}
  .lectura{min-width:0;overflow:auto}
  .lectura.archivo{display:flex;flex-direction:column;gap:8px}
  h2{margin:0 0 8px;font:600 var(--f-base) var(--mono);overflow-wrap:anywhere}
  .archivo h2{margin:0}
  textarea{flex:1;min-height:0;width:100%;resize:none;overflow:auto;white-space:pre;margin:0;padding:12px;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:var(--f-sec)/1.6 var(--mono);user-select:text}
  button:focus-visible,textarea:focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px}
  @container ventana (max-width:600px){
    .cuerpo{grid-template-columns:minmax(0,1fr);grid-template-rows:minmax(0,35%) minmax(0,1fr)}
    aside{border-right:0;border-bottom:1px solid var(--linea);padding:0 0 8px}
  }
</style>
