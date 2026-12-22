<script lang="ts">
  import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { candidatosPR, prepararPR, publicarPR, type CandidatoPR, type PlanPR } from '$lib/servicios/entregaPr';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  let candidatos = $state<CandidatoPR[]>([]);
  let tarea = $state('');
  let sha = $state('');
  let plan = $state<PlanPR | null>(null);
  let revisado = $state(false);
  let pr = $state('');
  let error = $state('');
  let ocupado = $state(false);
  const elegido = $derived(candidatos.find((c) => c.tarea === tarea));

  // La lista de objetivos se refresca sola: solo se descarta el plan si cambia algo relevante.
  const idObjetivo = $derived(objetivo.id);
  const verificadas = $derived(objetivo.tareas.filter((t) => t.estado === 'verificada').map((t) => `${t.id}:${t.mision}`).join('|'));
  $effect(() => {
    const id = idObjetivo;
    void verificadas;
    let vigente = true;
    candidatos = []; tarea = ''; sha = ''; plan = null; revisado = false; pr = ''; error = '';
    void candidatosPR(id).then((items) => { if (vigente) candidatos = items; })
      .catch((e) => { if (vigente) error = String(e); });
    return () => { vigente = false; };
  });
  function cambiarTarea(value: string) { tarea = value; sha = ''; plan = null; revisado = false; pr = ''; error = ''; }
  async function preparar() {
    ocupado = true; error = ''; pr = ''; plan = null; revisado = false;
    try { plan = await prepararPR(objetivo.id, tarea, elegido?.commit_fase ? undefined : sha.trim()); }
    catch (e) { error = String(e); }
    finally { ocupado = false; }
  }
  async function publicar() {
    if (!plan || !revisado) return;
    ocupado = true; error = '';
    try { pr = (await publicarPR(objetivo.id, tarea, plan)).pr; }
    catch (e) { error = String(e); }
    finally { ocupado = false; }
  }
</script>

<section class="entrega" aria-label="Subir rama y abrir PR">
  <h3>Subir la rama y abrir un PR</h3>
  {#if candidatos.length}
    <label>Tarea verificada
      <select value={tarea} disabled={ocupado} onchange={(e) => cambiarTarea(e.currentTarget.value)}>
        <option value="">Elegí una tarea</option>
        {#each candidatos as c}<option value={c.tarea}>{c.tarea}</option>{/each}
      </select>
    </label>
    {#if elegido && !elegido.commit_fase}
      <p>Primero guardá los cambios en un commit propio. Podés indicar cuál es o dejar el campo vacío para usar el último.</p>
      <label>Commit (opcional)<input value={sha} disabled={ocupado} oninput={(e) => { sha = e.currentTarget.value; plan = null; revisado = false; }} placeholder="HEAD" /></label>
    {/if}
    <button class="b primario" disabled={!tarea || ocupado} onclick={preparar}>Preparar PR</button>
    {#if plan}
      <article aria-label="Plan de publicación">
        <p><strong>Remoto:</strong> {plan.remoto} · <code>{plan.url}</code></p>
        <p><strong>Rama nueva:</strong> <code>{plan.rama}</code></p>
        <p><strong>Commit:</strong> <code>{plan.commit}</code></p>
        <p><strong>Rama base:</strong> <code>{plan.rama_base}</code> · <code>{plan.sha_base}</code></p>
        <strong>Commits que se publicarán</strong>
        <ul>{#each plan.commits as c}<li><code>{c.sha}</code> — {c.asunto} ({c.autor}){c.verificado ? ' · verificado' : ' · adicional'}</li>{/each}</ul>
        <strong>Archivos</strong><ul>{#each plan.archivos as f}<li><code>{f}</code></li>{/each}</ul>
        <p>Los hooks locales no se ejecutarán{plan.hooks.length ? `: ${plan.hooks.join(', ')}` : '.'}</p>
        <label class="confirmar"><input type="checkbox" bind:checked={revisado} /> Ya revisé el remoto, la rama y el commit</label>
        <button class="b primario" disabled={!revisado || ocupado} onclick={publicar}>Subir rama y abrir PR</button>
      </article>
    {/if}
    {#if pr}<p role="status">PR abierto: <a href={pr} target="_blank" rel="noopener noreferrer">{pr}</a></p>{/if}
  {:else if !error}<p>No hay tareas verificadas para publicar.</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  .entrega{display:grid;gap:12px;max-width:46rem;margin:0 0 22px;color:var(--txt2);font-size:14px;line-height:1.45;overflow-wrap:anywhere}
  h3,p,ul{margin:0} h3{color:var(--hoy-titulo);font-size:20px;font-weight:700;line-height:1.15}
  label{display:grid;gap:5px;color:var(--hoy-titulo);font-weight:600}
  select,input:not([type=checkbox]){min-height:36px;padding:8px 12px;border:0;border-radius:12px;background:var(--hoy-fila);color:var(--txt);font:inherit;font-weight:400}
  button{justify-self:start} article{display:grid;gap:8px} strong{color:var(--hoy-titulo);font-weight:600}
  ul{padding-left:20px} code{font-size:13px;user-select:text} .confirmar{display:flex;align-items:center;gap:8px;font-weight:500}
  a{color:var(--hoy-titulo)}
</style>
