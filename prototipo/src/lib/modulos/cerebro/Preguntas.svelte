<script lang="ts">
  import { onMount } from 'svelte';
  import { preguntas, responder, cancelarPregunta } from './servicio';
  import { errorRespuesta, type Pregunta } from './preguntas';
  let { repo }: { repo: string } = $props();
  let lista = $state<Pregunta[]>([]);
  let respuestas = $state<Record<string, string>>({});
  let ocupado = $state(false);
  let cargado = $state(false);
  let error = $state('');
  let aviso = $state('');
  let confirmar = $state('');
  let montado = true;
  async function ejecutar(accion?: () => Promise<unknown>, mensaje = '') {
    if (ocupado) return;
    ocupado = true; error = ''; aviso = '';
    try {
      if (accion) await accion();
      if (montado && mensaje) aviso = mensaje;
      const resultado = await preguntas(repo);
      if (montado) {
        lista = resultado; cargado = true;
        respuestas = Object.fromEntries(resultado.map(p => [p.mision, respuestas[p.mision] ?? '']));
        if (!resultado.some(p => p.mision === confirmar)) confirmar = '';
      }
    } catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  function enviar(p: Pregunta) {
    const texto = respuestas[p.mision] ?? '';
    error = errorRespuesta(texto);
    if (!error) void ejecutar(() => responder(repo, p, texto), 'Respuesta guardada. La tarea continuará cuando el trabajador pueda despacharla, según sus límites y horario.');
  }
  onMount(() => { void ejecutar(); return () => { montado = false; }; });
</script>

<section aria-label="Preguntas pendientes" aria-busy={ocupado}>
  <div class="acciones"><h3>Preguntas pendientes</h3><button disabled={ocupado} onclick={() => ejecutar()}>{ocupado ? 'Cargando…' : 'Actualizar preguntas'}</button></div>
  <p class="ayuda">El agente espera tu respuesta. Durante la espera no hace llamadas ni consume cuota. Responder y continuar autoriza el siguiente turno con los límites existentes.</p>
  <p class="ayuda">Para pedir ayuda, el agente puede escribir una pregunta en .quimera/pregunta.md (texto UTF-8, hasta 2 KiB) y terminar su turno con éxito. Actualiza este panel para verla.</p>
  {#if error}<p role="alert">{error}</p>{/if}
  <p role="status">{aviso || (cargado && !lista.length ? 'No hay preguntas pendientes. Aparecerán cuando un agente pida ayuda desde su copia de trabajo.' : '')}</p>
  {#each lista as p (p.mision)}
    <form onsubmit={e => { e.preventDefault(); enviar(p); }}>
      <h4>{p.titulo} · {p.tarea}</h4>
      <p class="pregunta">{p.pregunta}</p>
      <label>Tu respuesta
        <textarea rows="3" bind:value={respuestas[p.mision]} disabled={ocupado} aria-describedby={`ayuda-${p.mision}`} required></textarea>
      </label>
      <p class="ayuda" id={`ayuda-${p.mision}`}>Hasta 900 caracteres. No incluyas claves ni contraseñas.</p>
      <div class="acciones">
        <button class="principal" type="submit" disabled={ocupado || !!errorRespuesta(respuestas[p.mision] ?? '')}>Responder y continuar</button>
        {#if confirmar === p.mision}
          <span>¿Cancelar esta tarea y su pregunta?</span>
          <button type="button" disabled={ocupado} onclick={() => ejecutar(() => cancelarPregunta(repo, p), 'Tarea cancelada. Su historial se conserva.')}>Sí, cancelar tarea</button>
          <button type="button" disabled={ocupado} onclick={() => confirmar = ''}>Volver</button>
        {:else}<button type="button" disabled={ocupado} onclick={() => confirmar = p.mision}>Cancelar tarea</button>{/if}
      </div>
    </form>
  {/each}
</section>

<style>
  section,form,label { display:grid;gap:10px;min-width:0; }
  section { border-top:1px solid var(--linea);padding-top:20px; }
  form { padding-block:16px;border-top:1px solid var(--linea); }
  h3,h4,p { margin:0;overflow-wrap:anywhere; }
  h3,h4 { font-size:var(--f-base); }
  p { line-height:1.5; }
  .pregunta { white-space:pre-wrap;max-width:72ch; }
  .ayuda,label { color:var(--txt2);font-size:var(--f-sec); }
  .acciones { display:flex;flex-wrap:wrap;gap:10px;align-items:center; }
  textarea,button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);padding:8px 12px;min-height:2.75rem;max-width:100%; }
  textarea { width:100%;box-sizing:border-box;resize:vertical; }
  button { cursor:pointer; }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.6;cursor:default; }
  .principal,.principal:hover:not(:disabled) { background:var(--pri);color:var(--sobre-pri); }
  :is(textarea,button):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
</style>
