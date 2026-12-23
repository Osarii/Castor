<script lang="ts">
  import { copiarNotas, exportarNotas } from './servicio';
  import { leerVersiones, guardarVersion, eliminarVersion, conHistorialExclusivo } from './notasVersiones';
  import { seleccionarVersion, type HistorialNotas } from './modelo';
  import { plegable } from '$lib/ui/transicion';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';

  let { contenido, historial = $bindable() }: { contenido: string; historial: HistorialNotas } = $props();
  let abierto = $state(false);
  let seleccionId = $state('');
  let confirmarEliminacion = $state(false);
  let copiandoVersion = $state(false);
  let avisoVersion = $state('');
  let errorVersion = $state('');
  let selector = $state<HTMLSelectElement>();
  let botonEliminar = $state<HTMLButtonElement>();
  const seleccion = $derived(seleccionarVersion(historial, seleccionId));
  const numero = $derived(historial.versiones.findIndex(version => version.id === seleccionId) + 1);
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
    } catch { errorVersion = 'No se pudo copiar la versión. Podés seleccionar su texto y copiarlo.'; }
    finally { copiandoVersion = false; }
  }
  function exportarRevision() {
    if (!seleccion) return;
    limpiarAvisoVersion();
    try {
      const nombre = `quimera-notas-version-${numero}.md`;
      exportarNotas(seleccion.texto, nombre);
      avisoVersion = `Descarga solicitada: ${nombre}. Si no aparece, usá Copiar versión.`;
    } catch { errorVersion = 'No se pudo solicitar la descarga de la versión. Usá Copiar versión.'; }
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

<details use:plegable bind:open={abierto}>
  <summary>Versiones locales <IndicadorDespliegue {abierto} /></summary>
  <div class="historial">
    <div class="acciones">
      <button class="control-vista" type="button" onclick={() => { historial = leerVersiones(); seleccionId = ''; confirmarEliminacion = false; limpiarAvisoVersion(); }}>Recargar versiones</button>
      <button class="control-vista" type="button" disabled={!!historial.error || contenido.length === 0} onclick={guardarRevision}>Guardar versión</button>
    </div>
    {#if historial.error}
      <p role="alert">{historial.error}</p>
    {:else}
      <label for="notas-versiones">Revisiones ({historial.versiones.length}/10)</label>
      <select id="notas-versiones" bind:this={selector} bind:value={seleccionId} onchange={() => { confirmarEliminacion = false; limpiarAvisoVersion(); }}>
        <option value="">{historial.versiones.length ? 'Seleccioná una versión' : 'Sin versiones guardadas'}</option>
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
            <p>¿Eliminar la versión {numero}? La eliminación es permanente. Los apuntes se conservan.</p>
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
  summary { display:flex; list-style:none; align-items:center; gap:6px; width:fit-content; color:var(--txt2); cursor:pointer; }
  summary::-webkit-details-marker { display:none; }
  summary::before { display:none; }
  .historial,.confirmacion { display:grid; gap:8px; padding-block:8px; }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  button { min-height:34px; border:0; border-radius:17px; background:transparent; color:var(--txt); font:600 14px var(--sans); }
  button:hover, summary:hover { background:var(--hoy-fila); }
  :is(button, summary, select, textarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  p { margin:0; color:var(--txt2); overflow-wrap:anywhere; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
  select, textarea { box-sizing:border-box; width:100%; padding:8px 10px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  textarea { min-height:7rem; resize:vertical; user-select:text; }
</style>
