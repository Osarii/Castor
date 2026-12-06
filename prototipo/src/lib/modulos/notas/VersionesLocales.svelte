<script lang="ts">
  import { onMount } from 'svelte';
  import { copiarNotas, exportarNotas } from './servicio';
  import { leerVersiones, guardarVersion, eliminarVersion, conHistorialExclusivo } from './notasVersiones';
  import { seleccionarVersion, type HistorialNotas } from './modelo';
  import { plegable } from '$lib/ui/transicion';

  let { contenido }: { contenido: string } = $props();
  let historial = $state.raw<HistorialNotas>({ versiones: [], error: '' });
  let seleccionId = $state('');
  let confirmarEliminacion = $state(false);
  let copiandoVersion = $state(false);
  let avisoVersion = $state('');
  let errorVersion = $state('');
  let selector = $state<HTMLSelectElement>();
  let botonEliminar = $state<HTMLButtonElement>();
  const seleccion = $derived(seleccionarVersion(historial, seleccionId));
  const numero = $derived(historial.versiones.findIndex(version => version.id === seleccionId) + 1);
  onMount(() => { historial = leerVersiones(); });
  function limpiarAvisoVersion() { avisoVersion = ''; errorVersion = ''; }
  async function guardarRevision() {
    limpiarAvisoVersion();
    try {
      const texto = contenido;
      historial = await conHistorialExclusivo(() => guardarVersion(historial, texto));
      seleccionId = historial.versiones.at(-1)!.id;
      confirmarEliminacion = false;
      avisoVersion = 'Versión guardada en este dispositivo.';
    } catch (error) { errorVersion = error instanceof Error ? error.message : 'No se pudo guardar la versión.'; }
  }
  async function copiarRevision() {
    if (!seleccion) return;
    limpiarAvisoVersion();
    copiandoVersion = true;
    try {
      await copiarNotas(seleccion.texto);
      avisoVersion = 'Versión copiada al portapapeles.';
    } catch { errorVersion = 'No se pudo copiar la versión. Puedes seleccionar su texto y copiarlo.'; }
    finally { copiandoVersion = false; }
  }
  function exportarRevision() {
    if (!seleccion) return;
    limpiarAvisoVersion();
    try {
      const nombre = `quimera-notas-version-${numero}.md`;
      exportarNotas(seleccion.texto, nombre);
      avisoVersion = `Descarga solicitada: ${nombre}. Si no aparece, usa Copiar versión.`;
    } catch { errorVersion = 'No se pudo solicitar la descarga de la versión. Usa Copiar versión.'; }
  }
  async function eliminarRevision() {
    if (!seleccion || !confirmarEliminacion) return;
    limpiarAvisoVersion();
    try {
      const id = seleccion.id;
      historial = await conHistorialExclusivo(() => eliminarVersion(historial, id, true));
      seleccionId = '';
      confirmarEliminacion = false;
      avisoVersion = 'Versión eliminada.';
      selector?.focus();
    } catch (error) { errorVersion = error instanceof Error ? error.message : 'No se pudo eliminar la versión.'; }
  }
  function cancelarEliminacion() {
    confirmarEliminacion = false;
    botonEliminar?.focus();
  }
</script>

<details class="versiones" use:plegable>
  <summary class="control-vista">Versiones locales <span data-chevron aria-hidden="true">›</span></summary>
  <div class="historial">
    <p>Guardado manual. Hasta 10 versiones, 64 KiB por versión y 256 KiB en total (UTF-8).</p>
    <div class="acciones">
      <button class="control-vista" type="button" onclick={() => { historial = leerVersiones(); seleccionId = ''; confirmarEliminacion = false; limpiarAvisoVersion(); }}>Recargar versiones</button>
      <button class="control-vista" type="button" disabled={!!historial.error || contenido.length === 0} onclick={guardarRevision}>Guardar versión</button>
    </div>
    {#if historial.error}
      <p role="alert">{historial.error}</p>
    {:else}
      <label for="notas-versiones">Revisiones ({historial.versiones.length}/10)</label>
      <select id="notas-versiones" bind:this={selector} bind:value={seleccionId} onchange={() => { confirmarEliminacion = false; limpiarAvisoVersion(); }}>
        <option value="">{historial.versiones.length ? 'Selecciona una versión' : 'Sin versiones guardadas'}</option>
        {#each historial.versiones as version, indice (version.id)}
          <option value={version.id}>Versión {indice + 1} · {new Date(version.fecha).toLocaleString('es-CR')}</option>
        {/each}
      </select>
      {#if seleccion}
        <p id="nota-version">Versión {numero} · Solo lectura</p>
        <label for="texto-version">Texto de la versión {numero}</label>
        <textarea class="texto-version" id="texto-version" readonly value={seleccion.texto} aria-describedby="nota-version"></textarea>
        <div class="acciones">
          <button class="control-vista" type="button" disabled={copiandoVersion} onclick={copiarRevision}>{copiandoVersion ? 'Copiando versión…' : 'Copiar versión'}</button>
          <button class="control-vista" type="button" onclick={exportarRevision}>Exportar versión</button>
          <button class="control-vista" type="button" bind:this={botonEliminar} onclick={() => { confirmarEliminacion = true; limpiarAvisoVersion(); }}>Eliminar versión…</button>
        </div>
        {#if confirmarEliminacion}
          <div class="confirmacion" role="group" aria-label="Confirmar eliminación">
            <p>¿Eliminar la versión {numero}? No podrás recuperarla. Los apuntes se conservan.</p>
            <div class="acciones">
              <button class="control-vista" type="button" onclick={eliminarRevision}>Confirmar eliminación</button>
              <button class="control-vista" type="button" onclick={cancelarEliminacion}>Cancelar</button>
            </div>
          </div>
        {/if}
      {/if}
    {/if}
    <p role="status">{avisoVersion}</p>
    {#if errorVersion}<p role="alert">{errorVersion}</p>{/if}
  </div>
</details>

<style>
  .versiones { border-top:1px solid var(--linea); padding-top:6px; }
  .historial,.confirmacion { display:grid; gap:8px; padding-block:8px; }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  p { margin:0; color:var(--txt2); }
  select,textarea { width:100%; padding:6px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; }
  textarea { min-height:7rem; resize:vertical; user-select:text; }
</style>
