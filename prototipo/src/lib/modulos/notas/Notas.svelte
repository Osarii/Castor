<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { leerNotas, guardarNotas, copiarNotas, exportarNotas } from './servicio';
  import { leerVersiones, guardarVersion, eliminarVersion, conHistorialExclusivo } from './notasVersiones';
  import { seleccionarVersion, type HistorialNotas } from './modelo';
  let contenido = $state('');
  let error = $state(false);
  let copiando = $state(false);
  let aviso = $state('');
  let errorAccion = $state('');
  let historial = $state.raw<HistorialNotas>({ versiones: [], error: '' });
  let cargado = $state(false);
  let seleccionId = $state('');
  let confirmarEliminacion = $state(false);
  let copiandoVersion = $state(false);
  let avisoVersion = $state('');
  let errorVersion = $state('');
  let selector = $state<HTMLSelectElement>();
  let botonEliminar = $state<HTMLButtonElement>();
  const seleccion = $derived(seleccionarVersion(historial, seleccionId));
  const numero = $derived(historial.versiones.findIndex(version => version.id === seleccionId) + 1);
  let temporizadorGuardado: ReturnType<typeof setTimeout> | null = null;
  let guardadoPendiente = false;
  onMount(() => {
    contenido = leerNotas();
    historial = leerVersiones();
    cargado = true;
    return () => guardarPendiente();
  });
  function persistirNotasAhora() {
    if (temporizadorGuardado !== null) {
      clearTimeout(temporizadorGuardado);
      temporizadorGuardado = null;
    }
    guardadoPendiente = false;
    error = !guardarNotas(contenido);
  }
  function guardarPendiente() {
    if (guardadoPendiente) persistirNotasAhora();
  }
  function programarGuardado() {
    if (temporizadorGuardado !== null) clearTimeout(temporizadorGuardado);
    guardadoPendiente = true;
    temporizadorGuardado = setTimeout(persistirNotasAhora, 300);
  }
  function limpiarAvisoVersion() { avisoVersion = ''; errorVersion = ''; }
  async function guardarRevision() {
    guardarPendiente();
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
      avisoVersion = 'Versión eliminada. Los apuntes no han cambiado.';
      selector?.focus();
    } catch (error) { errorVersion = error instanceof Error ? error.message : 'No se pudo eliminar la versión.'; }
  }
  function cancelarEliminacion() {
    confirmarEliminacion = false;
    botonEliminar?.focus();
  }
  function actualizar(valor: string) {
    contenido = valor;
    aviso = '';
    errorAccion = '';
    programarGuardado();
  }
  async function copiar() {
    aviso = '';
    errorAccion = '';
    copiando = true;
    try {
      await copiarNotas(contenido);
      aviso = 'Notas copiadas al portapapeles.';
    } catch {
      errorAccion = 'No se pudieron copiar las notas. Puedes seleccionar y copiar el texto de Apuntes.';
    } finally { copiando = false; }
  }
  function exportar() {
    aviso = '';
    errorAccion = '';
    try {
      exportarNotas(contenido);
      aviso = 'Descarga solicitada: quimera-notas.md. Si no aparece, usa Copiar.';
    } catch {
      errorAccion = 'No se pudo solicitar la descarga. Usa Copiar para conservar tus notas.';
    }
  }
</script>
<section class="notas" aria-label="Notas rápidas">
  <h2>Notas rápidas</h2>
  <p>Solo en este dispositivo. Se guardan al escribir.</p>
  <label for="notas-rapidas">Apuntes</label>
  <textarea id="notas-rapidas" value={contenido} oninput={(e) => actualizar(e.currentTarget.value)} onblur={guardarPendiente} placeholder="Escribe aquí tus apuntes…"></textarea>
  {#if error}<p transition:suave|global role="alert">No se pudieron guardar las notas en este dispositivo.</p>{/if}
  <div class="acciones">
    <button type="button" disabled={contenido.length === 0 || copiando} onclick={copiar}>{copiando ? 'Copiando…' : 'Copiar'}</button>
    <button type="button" disabled={contenido.length === 0} onclick={exportar}>Exportar Markdown</button>
  </div>
  <p role="status">{aviso}</p>
  {#if errorAccion}<p transition:suave|global role="alert">{errorAccion}</p>{/if}
  <section class="versiones" aria-labelledby="titulo-versiones">
    <h3 id="titulo-versiones">Versiones locales</h3>
    <p>Guardado manual. Hasta 10 versiones, 64 KiB por versión y 256 KiB en total (UTF-8).</p>
    <div class="acciones">
      <button type="button" onclick={() => { historial = leerVersiones(); seleccionId = ''; confirmarEliminacion = false; limpiarAvisoVersion(); }}>Recargar versiones</button>
      <button type="button" disabled={!cargado || !!historial.error || contenido.length === 0} onclick={guardarRevision}>Guardar versión</button>
    </div>
    {#if historial.error}
      <p transition:suave|global role="alert">{historial.error}</p>
    {:else if cargado}
      <label for="notas-versiones">Revisiones ({historial.versiones.length}/10)</label>
      <select id="notas-versiones" bind:this={selector} bind:value={seleccionId} onchange={() => { confirmarEliminacion = false; limpiarAvisoVersion(); }}>
        <option value="">{historial.versiones.length ? 'Selecciona una versión' : 'Sin versiones guardadas'}</option>
        {#each historial.versiones as version, indice (version.id)}
          <option value={version.id}>Versión {indice + 1} · {new Date(version.fecha).toLocaleString('es')}</option>
        {/each}
      </select>
      {#if seleccion}
        <p id="nota-version">Versión {numero}. Solo lectura; los apuntes no cambian.</p>
        <label for="texto-version">Texto de la versión {numero}</label>
        <textarea class="texto-version" id="texto-version" readonly value={seleccion.texto} aria-describedby="nota-version"></textarea>
        <div class="acciones">
          <button type="button" disabled={copiandoVersion} onclick={copiarRevision}>{copiandoVersion ? 'Copiando versión…' : 'Copiar versión'}</button>
          <button type="button" onclick={exportarRevision}>Exportar versión</button>
          <button type="button" bind:this={botonEliminar} onclick={() => { confirmarEliminacion = true; limpiarAvisoVersion(); }}>Eliminar versión…</button>
        </div>
        {#if confirmarEliminacion}
          <div transition:suave class="confirmacion" role="group" aria-label="Confirmar eliminación">
            <p>¿Eliminar la versión {numero}? No podrás recuperarla. Los apuntes se conservan.</p>
            <div class="acciones">
              <button type="button" onclick={eliminarRevision}>Confirmar eliminación</button>
              <button type="button" onclick={cancelarEliminacion}>Cancelar</button>
            </div>
          </div>
        {/if}
      {/if}
    {/if}
    <p role="status">{avisoVersion}</p>
    {#if errorVersion}<p transition:suave|global role="alert">{errorVersion}</p>{/if}
  </section>
</section>
<style>
  .notas{height:100%;min-height:320px;display:flex;flex-direction:column;gap:8px;color:var(--txt)}h2,p{margin:0}h2{font-size:1.25rem}p,label{font-size:var(--f-sec);color:var(--txt2)}textarea{flex:1;min-height:180px;width:100%;padding:12px;resize:vertical;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;user-select:text}textarea:focus-visible{outline:2px solid var(--focus-line)}
  .acciones{display:flex;flex-wrap:wrap;gap:8px}.acciones button{min-height:44px;padding:8px 12px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;font-size:var(--f-sec)}.acciones button:hover:not(:disabled){background:var(--hover)}.acciones button:disabled{opacity:.5}
  .versiones{display:flex;flex-direction:column;gap:8px;border-top:1px solid var(--linea2);padding-top:12px;min-width:0}h3{margin:0;font-size:1rem}select{width:100%;min-height:44px;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit}.texto-version{flex:none;height:180px;min-height:120px;overflow-wrap:anywhere}.confirmacion{display:flex;flex-direction:column;gap:8px;padding:12px;border:1px solid var(--linea2);border-radius:var(--r-control)}button:focus-visible,select:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
</style>
