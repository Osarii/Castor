<script lang="ts">
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import ResumenMarkdown from './ResumenMarkdown.svelte';
  import { duracion, fechaLocal, nombresEstado, nombresMotivo, textoRuta } from './motor/modelo';
  import { motor } from './motor/estado';

  let { id, visible }: { id: string; visible: boolean } = $props();
  let leyendo = $state(false);
  let errorLectura = $state('');
  let cancelando = $state<string | null>(null);
  let errores = $state<Record<string, string>>({});
  let ahora = $state(Date.now());
  const corridas = $derived($motor.corridas[id]);
  const enCurso = $derived(corridas?.some(c => c.estado === 'corriendo'));

  $effect(() => {
    if (!visible || !enCurso) return;
    ahora = Date.now();
    const intervalo = setInterval(() => ahora = Date.now(), 1000);
    return () => clearInterval(intervalo);
  });

  async function cargar() {
    errorLectura = '';
    leyendo = true;
    try { await motor.cargarCorridas(id); }
    catch (error) { errorLectura = String(error); }
    finally { leyendo = false; }
  }

  async function cancelar(corridaId: string) {
    cancelando = corridaId;
    errores[corridaId] = '';
    try { await motor.cancelar(corridaId); }
    catch (error) { errores[corridaId] = String(error); }
    finally { cancelando = null; }
  }
  onMount(() => { void cargar(); });
</script>

<section class="auto-bloque" aria-label="Corridas">
  <h3>Corridas</h3>
  {#if leyendo && !corridas}<p class="auto-meta" role="status">Consultando corridas…</p>{/if}
  {#if errorLectura}
    <p class="auto-error seleccionable" role="alert">{errorLectura}</p>
    <button type="button" class="control-vista" onclick={cargar}>Reintentar</button>
  {:else if corridas?.length === 0}<p class="auto-meta">Aún no hay corridas.</p>{/if}

  {#each corridas ?? [] as c (c.id)}
    <article class="corrida">
      <details use:plegable>
        <summary>
          <time datetime={new Date(c.inicio).toISOString()}>{fechaLocal(c.inicio, true)}</time>
          <span class="auto-meta">{nombresMotivo[c.motivo]}</span>
          {#if c.estado !== 'corriendo'}<span>{nombresEstado[c.estado]}</span>{/if}
          <span class="auto-meta cifra">{duracion(c.inicio, c.fin ?? ahora)}</span>
        </summary>
        {#each c.pasos ?? [] as paso, i (i)}
          <details use:plegable>
            <summary>{paso.ruta ? textoRuta(paso.ruta) + " · " : ""}{paso.nombre || paso.id} · {nombresEstado[paso.estado]} · {duracion(paso.inicio, paso.fin ?? ahora)}</summary>
            {#if paso.estado !== "omitida"}<p class="auto-meta">Intento {paso.intento || 1} · {paso.reintentos ?? 0} reintentos</p>{/if}
            <p class="auto-meta">Inicio: {fechaLocal(paso.inicio, true)} · Fin: {paso.fin ? fechaLocal(paso.fin, true) : 'En curso'}</p>
            <p>Entrada</p><pre class="seleccionable">{paso.entrada || 'Sin entrada'}</pre>
            {#if paso.salida !== null}<p>Salida</p><pre class="seleccionable">{paso.salida}</pre>{/if}
            {#if paso.salida_json !== null}<p>Salida en JSON</p><pre class="seleccionable">{JSON.stringify(paso.salida_json, null, 2)}</pre>{/if}
            {#if paso.error}<p class="auto-error seleccionable" role="alert">{paso.error}</p>{/if}
          </details>
        {/each}
        {#if c.error}<p class="auto-error seleccionable">{c.error}</p>{/if}
        {#if c.resumen}<ResumenMarkdown texto={c.resumen} />
        {:else if !c.error && c.estado !== 'corriendo'}<p class="auto-meta">Sin resumen.</p>{/if}
      </details>
      {#if c.estado === 'corriendo' || c.estado === 'espera_aprobacion'}
        <div class="auto-controles progreso">
          <span role="status">{#if c.estado === "corriendo"}<PuntoAgente estado="Trabajando" animar={visible} />{/if}{nombresEstado[c.estado]}</span>
          <button type="button" class="control-vista" disabled={cancelando !== null} onclick={() => cancelar(c.id)}>{cancelando === c.id ? 'Cancelando…' : 'Cancelar'}</button>
        </div>
        {#if errores[c.id]}<p class="auto-error seleccionable" role="alert">{errores[c.id]}</p>{/if}
      {/if}
    </article>
  {/each}
</section>

<style>
  pre { white-space:pre-wrap; overflow-wrap:anywhere; font-size:13px; }
  h3,p { margin:0; }
  h3 { font-size:13px; }
  .corrida { border-top:1px solid var(--linea); padding-block:4px; }
  summary { cursor:default; min-height:28px; padding-block:5px; line-height:1.7; overflow-wrap:anywhere; }
  summary :is(time,span) { margin-inline-end:7px; }
  .cifra { white-space:nowrap; font-variant-numeric:tabular-nums; }
  .progreso { justify-content:space-between; padding-inline-start:10px; }
</style>
