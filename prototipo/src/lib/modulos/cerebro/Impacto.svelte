<script lang="ts">
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { activarImpacto, analizarImpacto, estadoImpacto } from './servicio';
  import { nombreCambio, resumenImpacto, type EstadoImpacto, type InformeImpacto } from './impacto';
  let { repo }: { repo: string } = $props();
  let estado = $state<EstadoImpacto | null>(null);
  let informe = $state<InformeImpacto | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  let montado = true;
  async function ejecutar(operacion: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await operacion(); }
    catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  async function consultar() {
    const nuevo = await estadoImpacto(repo);
    if (montado) estado = nuevo;
  }
  async function activar() {
    const nuevo = await activarImpacto(repo, !estado?.activo);
    if (montado) estado = nuevo;
  }
  async function analizar() {
    if (montado) informe = null;
    const nuevo = await analizarImpacto(repo);
    if (montado) informe = nuevo;
    await consultar();
  }
  onMount(() => { void ejecutar(consultar); return () => { montado = false; }; });
</script>

<section aria-label="Impacto del cambio" aria-busy={ocupado}>
  <h3>Impacto</h3>
  <p>Detecta archivos y símbolos borrados, firmas modificadas y quién los usa. Análisis local, sin modelos ni red.</p>
  <div class="acciones">
    <button disabled={ocupado} onclick={() => ejecutar(analizar)}>{ocupado ? 'Comprobando…' : 'Analizar cambios locales'}</button>
    <button disabled={ocupado || !estado || (!estado.directorio_activo && !estado.activo)} onclick={() => ejecutar(activar)}>{estado?.activo ? 'Desactivar comprobación' : 'Activar comprobación'}</button>
    <button disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  </div>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if estado}
    <p class="ayuda" role="status">{estado.activo ? 'Activa: comprueba los candidatos de los agentes y antes de integrar. Un hallazgo rompe o revisar detiene el avance automático.' : 'Desactivada: las tareas siguen sin esta comprobación. Puedes analizar manualmente sin activarla.'}</p>
    {#if !estado.directorio_activo}<p class="ayuda">Para activar la comprobación, calcula y activa primero el directorio inteligente de arriba. Después actualiza este estado.</p>{/if}
  {/if}
  {#if informe}
    <p role="status">{resumenImpacto(informe)}</p>
    <p class="ayuda">Base <code title={informe.base}>{informe.base.slice(0, 12)}</code> · {informe.archivos_antes} archivos antes · {informe.archivos_despues} ahora. Compara HEAD con el árbol local, incluidos archivos nuevos. Vuelve a analizar después de editar.</p>
    <ul aria-label="Cambios de impacto">
      {#each informe.cambios as c}
        <li>
          <p><strong>{c.nivel === 'rompe' ? 'Rompe' : c.nivel === 'revisar' ? 'Revisar' : 'Sin usos identificados'}</strong> · {nombreCambio(c)}</p>
          <p><code>{c.archivo}</code>{#if c.simbolo} · <code>{c.simbolo}</code>{/if}</p>
          {#if c.usuarios.length}<p class="ayuda">Usado por: {c.usuarios.join(', ')}</p>
          {:else}<p class="ayuda">No demuestra ausencia de usos.</p>{/if}
        </li>
      {/each}
    </ul>
    {#each informe.hallazgos.filter(h => !h.archivo) as h}<p role="status">{h.mensaje}</p>{/each}
    <details use:plegable>
      <summary>Qué no se puede resolver</summary>
      <p class="ayuda">{informe.referencias_sin_resolver} referencias sin resolver en el candidato, incluidas dependencias externas.</p>
      <ul>{#each informe.limitaciones as limite}<li>{limite}</li>{/each}</ul>
      <p class="ayuda">Hasta 256 archivos por árbol, 64 KiB por archivo, 4 MiB de fuentes por árbol y 8 segundos. Se muestran hasta 256 cambios y 16 consumidores por cambio. Se rechazan enlaces y no se ejecuta código del proyecto.</p>
    </details>
  {:else}<p class="ayuda">Analiza cuando lo necesites. Abrir este panel solo consulta si la comprobación está activada.</p>{/if}
</section>

<style>
  section { display:grid;gap:12px;min-width:0;padding-block:20px;border-top:1px solid var(--linea); }
  h3,p { margin:0; }
  h3 { font-size:var(--f-base); }
  p,li { line-height:1.5;overflow-wrap:anywhere;max-width:72ch; }
  .ayuda { color:var(--txt2);font-size:var(--f-sec); }
  .acciones { display:flex;flex-wrap:wrap;gap:10px; }
  button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);min-height:2.75rem;padding:8px 12px;max-width:100%;cursor:pointer; }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.6;cursor:default; }
  :is(button,summary):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  ul { list-style:none;padding:0;margin:0;display:grid;gap:12px; }
  li { display:grid;gap:4px; }
  summary { cursor:pointer;padding-block:10px; }
  code { font-size:var(--f-sec); }
</style>
