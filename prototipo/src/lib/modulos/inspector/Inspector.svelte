<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Carpeta from './Carpeta.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import { contenido, diferencias, cambios, type Cambio } from './servicio';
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
  <header><strong>Inspector de código · Solo lectura</strong><button class="b" onclick={() => { limpiar(); revision++; }}>Actualizar</button></header>
  <p class="nota">Solo lectura. Los archivos protegidos, enlaces simbólicos, binarios y archivos mayores de 256 KiB muestran un aviso. Los cambios comparan con HEAD, hasta 1200 líneas por versión.</p>
  {#if !repo}<p role="status">Configura una carpeta local para este proyecto.</p>{:else}
    <div class="cuerpo">
      <aside aria-label="Exploración del proyecto"><nav aria-label="Vista del inspector"><button class="b" aria-pressed={modo === 'archivos'} onclick={() => cambiar('archivos')}>Archivos</button><button class="b" aria-pressed={modo === 'cambios'} onclick={() => cambiar('cambios')}>Cambios</button></nav>
        {#if modo === 'archivos'}{#key `${repo}:${revision}`}<Carpeta {repo} {elegir} />{/key}
        {:else}
          <label><input type="checkbox" checked={indice} onchange={e => { indice = e.currentTarget.checked; if (ruta) void elegir(ruta, lista.find(c => c.ruta === ruta)?.aviso ?? null); }} /> Ver versión del índice</label>
          {#if leyendoCambios}<p role="status">Leyendo cambios…</p>{/if}
          {#if errorCambios}<p transition:suave|global role="alert">{errorCambios}</p>{/if}
          {#each lista as c (c.ruta)}<button class="cambio" onclick={() => elegir(c.ruta, c.aviso)}><code>{c.estado}</code> {c.ruta}{c.aviso ? ' · Protegido' : ''}</button>{/each}
          {#if !leyendoCambios && !errorCambios && !lista.length}<p>No hay cambios.</p>{/if}
        {/if}
      </aside>
      <div class="lectura" aria-busy={cargando}>
        {#if ruta}<h2>{ruta}</h2>{:else}<p>Selecciona un archivo para ver su contenido o sus cambios.</p>{/if}
        {#if cargando}<p role="status">Leyendo archivo…</p>{:else if error}<p transition:suave|global role="alert">{error}</p>
        {:else if ruta && modo === 'archivos'}<textarea readonly value={texto} spellcheck="false" aria-label={`Contenido de ${ruta}`}></textarea>
        {:else if ruta}{#key `${ruta}:${indice}`}<DiffPrompt {lineas} titulo={`Cambios de ${ruta} · ${indice ? 'Índice' : 'Proyecto'}`} />{/key}{#if !lineas.some(l => l.tipo !== 'igual')}<p>No hay diferencias de contenido respecto a HEAD.</p>{/if}{/if}
      </div>
    </div>
  {/if}
</section>
<style>
  .inspector{display:flex;flex-direction:column;gap:10px;min-width:0;height:100%;color:var(--txt)}header{display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap}.nota,p{margin:0;font-size:var(--f-sec);color:var(--txt2)}.cuerpo{display:grid;grid-template-columns:minmax(160px,28%) minmax(0,1fr);min-height:0;flex:1;gap:12px}aside{overflow:auto;border-right:1px solid var(--linea);padding-right:8px}nav{display:flex;gap:4px;flex-wrap:wrap;margin-bottom:8px}[aria-pressed=true]{background:var(--sel);color:var(--pri-t)}.cambio{display:block;text-align:left;overflow-wrap:anywhere;padding:8px;width:100%;font-size:var(--f-sec)}.cambio:hover{background:var(--hover)}.lectura{min-width:0;overflow:auto}h2{font:600 var(--f-base) var(--mono);overflow-wrap:anywhere}textarea{width:100%;height:60vh;resize:none;overflow:auto;white-space:pre;margin:0;padding:12px;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:var(--f-sec)/1.6 var(--mono);user-select:text}button:focus-visible,textarea:focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px}
  @container ventana (max-width:600px){.cuerpo{grid-template-columns:minmax(0,1fr);grid-template-rows:minmax(100px,35%) minmax(0,1fr)}aside{border-right:0;border-bottom:1px solid var(--linea)}}
</style>
