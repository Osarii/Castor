<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
      if (!montado) return;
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
  <BarraAcciones etiqueta="Consultar preguntas"><button class="b" disabled={ocupado} onclick={() => ejecutar()}>{ocupado ? 'Cargando…' : 'Actualizar preguntas'}</button></BarraAcciones>
  {#if error}<EstadoVacio tipo="error" titulo="No se pudieron consultar las preguntas" detalle={error} />{/if}
  {#if aviso}<p role="status">{aviso}</p>{/if}
  {#if ocupado && !cargado}<EstadoVacio tipo="cargando" titulo="Cargando preguntas…" />
  {:else if cargado && !lista.length}<EstadoVacio icono="check" titulo="No hay preguntas pendientes" detalle="Aparecerán cuando un agente pida ayuda desde su copia de trabajo." />{/if}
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
  <details use:plegable><summary>Cómo piden ayuda los agentes</summary>
  <p class="ayuda">El agente espera tu respuesta. Durante la espera no hace llamadas ni consume cuota. Responder y continuar autoriza el siguiente turno con los límites existentes.</p>
  <p class="ayuda">Para pedir ayuda, el agente puede escribir una pregunta en .quimera/pregunta.md (texto UTF-8, hasta 2 KiB) y terminar su turno con éxito. Actualiza este panel para verla.</p>
  </details>
</section>

<style>
  form { padding-block:1rem;border-top:1px solid var(--linea); }
  .pregunta { white-space:pre-wrap; }
  textarea { resize:vertical; }
</style>
