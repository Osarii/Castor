<script>
  import { cargarPlantilla, rellenarPlantilla } from './plantillas/plantilla.js';
  import { generarPromptPlantilla } from './plantillas/prompt-plantilla.js';
  import { estimarTokens } from './prompt.js';

  /** @type {{ bloqueEstilo?: string }} */
  let { bloqueEstilo = '' } = $props();

  let plantilla = $state(null);
  let errorCarga = $state('');
  let relleno = $state('');
  let errorRelleno = $state('');
  let documento = $state('');
  let copiado = $state(false);

  let prompt = $derived(plantilla ? generarPromptPlantilla(plantilla.manifiesto, bloqueEstilo) : '');

  async function elegirZip(evento) {
    const archivo = evento.currentTarget.files?.[0];
    plantilla = null;
    documento = '';
    errorCarga = '';
    errorRelleno = '';
    if (!archivo) return;
    try {
      plantilla = await cargarPlantilla(new Uint8Array(await archivo.arrayBuffer()));
    } catch (e) {
      errorCarga = e instanceof Error ? e.message : 'No se pudo leer la plantilla.';
    }
  }

  function aplicar() {
    errorRelleno = '';
    documento = '';
    try {
      documento = rellenarPlantilla(plantilla, JSON.parse(relleno));
    } catch (e) {
      errorRelleno = e instanceof SyntaxError ? 'El relleno no es un JSON válido.' : (e instanceof Error ? e.message : 'No se pudo rellenar la plantilla.');
    }
  }

  async function copiar() {
    try {
      await navigator.clipboard.writeText(prompt);
      copiado = true;
      setTimeout(() => (copiado = false), 2000);
    } catch {
      errorRelleno = 'No se pudo copiar automáticamente. Puedes seleccionar el texto manualmente.';
    }
  }
</script>

<div class="panel-plantillas">
  <h3>Plantillas zip con marcadores</h3>
  <p class="ayuda">
    Un zip con <code>plantilla.json</code> e <code>index.html</code> con marcadores <code>{'{{campo}}'}</code>.
    El agente solo devuelve un JSON pequeño con los textos; el HTML sale de la plantilla y se valida antes de mostrarse.
    El archivo se lee en memoria y no se guarda en disco.
  </p>

  <label class="etiqueta" for="plantilla-zip">Archivo de plantilla (.zip)</label>
  <input id="plantilla-zip" type="file" accept=".zip,application/zip" onchange={elegirZip} />

  {#if errorCarga}
    <p class="error" role="alert">{errorCarga}</p>
  {/if}

  {#if plantilla}
    <h4>{plantilla.manifiesto.nombre}</h4>
    <ul class="campos">
      {#each Object.entries(plantilla.manifiesto.campos) as [clave, c] (clave)}
        <li><code>{clave}</code> · máx. {c.max}{c.descripcion ? ` · ${c.descripcion}` : ''}</li>
      {/each}
    </ul>

    <div class="fila">
      <strong>Instrucciones para el agente · ~{estimarTokens(prompt)} tokens</strong>
      <button type="button" class="btn" onclick={copiar}>{copiado ? 'Copiado' : 'Copiar'}</button>
    </div>
    <pre class="bloque" aria-label="Instrucciones para el agente"><code>{prompt}</code></pre>

    <label class="etiqueta" for="plantilla-relleno">Respuesta JSON del agente</label>
    <textarea id="plantilla-relleno" rows="6" bind:value={relleno} spellcheck="false" placeholder={'{"campo": "texto"}'}></textarea>
    <button type="button" class="btn" onclick={aplicar} disabled={!relleno.trim()}>Rellenar y validar</button>

    {#if errorRelleno}
      <p class="error" role="alert">{errorRelleno}</p>
    {/if}
    {#if documento}
      <p class="ok" role="status">La plantilla rellenada pasó el validador de seguridad.</p>
      <iframe title="Vista previa de la plantilla" sandbox="" srcdoc={documento}></iframe>
    {/if}
  {/if}
</div>

<style>
  .panel-plantillas { display: flex; flex-direction: column; gap: 12px; }
  .ayuda { font-size: 13px; color: var(--text-muted); margin: 0; }
  .etiqueta { font-size: 13px; font-weight: 500; color: var(--text-main); }
  .campos { margin: 0; padding-left: 18px; font-size: 13px; }
  .fila { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  .bloque { max-height: 260px; overflow: auto; margin: 0; padding: 12px; white-space: pre-wrap; font-size: 12px; border: 1px solid var(--border, #3333); border-radius: 8px; }
  textarea { font-family: monospace; font-size: 12px; padding: 8px; border-radius: 6px; }
  .btn { align-self: flex-start; font-size: 13px; padding: 6px 12px; border-radius: 6px; cursor: pointer; }
  .btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .error { color: #ef4444; font-size: 13px; margin: 0; }
  .ok { color: #16a34a; font-size: 13px; margin: 0; }
  iframe { width: 100%; height: 360px; border: 1px solid var(--border, #3333); border-radius: 8px; background: #fff; }
</style>
