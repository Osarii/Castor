<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
    if (montado) await consultar();
  }
  onMount(() => { void ejecutar(consultar); return () => { montado = false; }; });
</script>

<section aria-label="Impacto del cambio" aria-busy={ocupado}>
  <p>Detecta archivos y símbolos borrados, firmas modificadas y quién los usa. Análisis local, sin modelos ni red.</p>
  <BarraAcciones etiqueta="Acciones de impacto">
    <button class="b primario" disabled={ocupado} onclick={() => ejecutar(analizar)}>{ocupado ? 'Comprobando…' : 'Analizar cambios locales'}</button>
    <button disabled={ocupado || !estado || (!estado.directorio_activo && !estado.activo)} onclick={() => ejecutar(activar)}>{estado?.activo ? 'Desactivar comprobación' : 'Activar comprobación'}</button>
    <button disabled={ocupado} onclick={() => ejecutar(consultar)}>Actualizar estado</button>
  </BarraAcciones>
  {#if error}<EstadoVacio tipo="error" titulo="No se pudo comprobar el impacto" detalle={error} />{/if}
  {#if estado}
    <p class="ayuda" role="status">{estado.activo ? 'Activa: comprueba los candidatos de los agentes y antes de integrar. Un hallazgo rompe o revisar detiene el avance automático.' : 'Desactivada: las tareas siguen sin esta comprobación. Puedes analizar manualmente sin activarla.'}</p>
    {#if !estado.directorio_activo}<p class="ayuda">Para activar la comprobación, calcula y activa primero la sección Directorio inteligente. Después actualiza este estado.</p>{/if}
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
  ul { display:grid;gap:.75rem; }
</style>
