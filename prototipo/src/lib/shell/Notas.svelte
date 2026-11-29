<script lang="ts">
  import { onMount } from 'svelte';
  import { leerNotas, guardarNotas, copiarNotas, exportarNotas } from './notasModelo';
  let contenido = $state('');
  let error = $state(false);
  let copiando = $state(false);
  let aviso = $state('');
  let errorAccion = $state('');
  onMount(() => { contenido = leerNotas(); });
  function actualizar(valor: string) {
    contenido = valor;
    error = !guardarNotas(valor);
    aviso = '';
    errorAccion = '';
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
  <textarea id="notas-rapidas" value={contenido} oninput={(e) => actualizar(e.currentTarget.value)} placeholder="Escribe aquí tus apuntes…"></textarea>
  {#if error}<p role="alert">No se pudieron guardar las notas en este dispositivo.</p>{/if}
  <div class="acciones">
    <button type="button" disabled={contenido.length === 0 || copiando} onclick={copiar}>{copiando ? 'Copiando…' : 'Copiar'}</button>
    <button type="button" disabled={contenido.length === 0} onclick={exportar}>Exportar Markdown</button>
  </div>
  <p role="status">{aviso}</p>
  {#if errorAccion}<p role="alert">{errorAccion}</p>{/if}
</section>
<style>
  .notas{height:100%;min-height:320px;display:flex;flex-direction:column;gap:8px;color:var(--txt)}h2,p{margin:0}h2{font-size:1.25rem}p,label{font-size:var(--f-sec);color:var(--txt2)}textarea{flex:1;min-height:180px;width:100%;padding:12px;resize:vertical;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;user-select:text}textarea:focus-visible{outline:2px solid var(--focus-line)}
  .acciones{display:flex;flex-wrap:wrap;gap:8px}.acciones button{min-height:44px;padding:8px 12px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;font-size:var(--f-sec)}.acciones button:hover:not(:disabled){background:var(--hover)}.acciones button:disabled{opacity:.5}
</style>
