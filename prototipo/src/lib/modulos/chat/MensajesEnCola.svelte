<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  const formularioId = $props.id();
  import { untrack } from 'svelte';
  import { tareasUI, cargarTareas } from '$lib/estado/tareas.svelte';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { notaValida } from '$lib/servicios/mensajesCola';

  let { objetivoId }: { objetivoId: string | null } = $props();
  const objetivo = $derived(tareasUI.objetivos.find(o => o.id === objetivoId) ?? null);
  let texto = $state('');
  let tarea = $state('');
  let editando = $state<string | null>(null);
  let error = $state<string | null>(null);
  let ocupada = $state(false);
  const pendientes = $derived(objetivo?.mensajes?.filter((m) => m.estado === 'pendiente') ?? []);
  const entregados = $derived(objetivo?.mensajes?.filter((m) => m.estado === 'entregado') ?? []);
  const sinTurnos = $derived(!objetivo || objetivo.cancelado || objetivo.vencido || objetivo.estado === 'verificado');

  async function cargar() {
    await cargarTareas(true);
    error = tareasUI.error || null;
  }

  // Un borrador o una edición nunca pasan de un objetivo a otro.
  const idActual = $derived(objetivoId);
  $effect(() => {
    void idActual;
    untrack(() => { texto = ''; tarea = ''; editando = null; error = null; });
  });

  async function guardar() {
    if (!objetivoId || ocupada) return;
    ocupada = true;
    error = null;
    try {
      if (editando) await servicioObjetivos.editarMensaje(objetivoId, editando, texto);
      else await servicioObjetivos.encolarMensaje(objetivoId, texto, tarea || undefined);
      texto = '';
      editando = null;
      await cargar();
    } catch (e) { error = String(e); }
    finally { ocupada = false; }
  }

  async function cancelar(id: string) {
    if (!objetivoId || ocupada) return;
    ocupada = true;
    error = null;
    try { await servicioObjetivos.cancelarMensaje(objetivoId, id); await cargar(); }
    catch (e) { error = String(e); }
    finally { ocupada = false; }
  }
</script>

{#if objetivoId && objetivo}
  <details use:plegable class="cola blq" aria-label="Mensajes para el siguiente turno">
    <summary>Notas para el próximo turno{pendientes.length ? ` · ${pendientes.length} en cola` : ''}</summary>
    <p>No interrumpe al agente ni gasta cuota; se entrega cuando empiece el siguiente turno que tú autorices.</p>
    <p>No pegues claves aquí.</p>
    {#if sinTurnos}<p>Este objetivo ya no tiene turnos disponibles.</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
    {#if !sinTurnos}
      <form onsubmit={(e) => { e.preventDefault(); void guardar(); }}>
        <label for={`${formularioId}-nota-turno`}>Nota para el próximo turno</label>
        <textarea id={`${formularioId}-nota-turno`} bind:value={texto} maxlength="1000" required disabled={ocupada}></textarea>
        {#if !editando}
          <label for={`${formularioId}-fase-turno`}>Fase opcional</label>
          <select id={`${formularioId}-fase-turno`} bind:value={tarea} disabled={ocupada}>
            <option value="">Próxima fase disponible</option>
            {#each objetivo.tareas.filter((f) => f.estado !== 'verificada' && f.estado !== 'descartada') as fase (fase.id)}<option value={fase.id}>{fase.id}</option>{/each}
          </select>
        {/if}
        <button type="submit" class="btn btn-pri" disabled={ocupada || !notaValida(texto)}>{editando ? 'Guardar edición' : 'Encolar nota'}</button>
        {#if editando}<button type="button" class="btn" onclick={() => { editando = null; texto = ''; }}>Descartar edición</button>{/if}
      </form>
    {/if}
    {#if pendientes.length}
      <ul>{#each pendientes as nota (nota.id)}
        <li><span>{nota.texto} {nota.tarea ? `· ${nota.tarea}` : ''}</span>
          <button type="button" class="btn" disabled={ocupada || sinTurnos} onclick={() => { editando = nota.id; texto = nota.texto; }}>Editar</button>
          <button type="button" class="btn" disabled={ocupada} onclick={() => void cancelar(nota.id)}>Cancelar</button>
        </li>
      {/each}</ul>
    {/if}
    {#if entregados.length}<details use:plegable><summary>Entregados ({entregados.length})</summary><ul>{#each entregados as nota (nota.id)}<li>{nota.texto} · Misión {nota.entregado_en?.mision}</li>{/each}</ul></details>{/if}
  </details>
{/if}

<style>
  .cola { flex: none; max-height: 40vh; overflow: auto; padding: 8px 12px; font-size: 13px; }
  summary { cursor: pointer; color: var(--txt2); }
  p { margin: 4px 0; color: var(--txt2); }
  form { display: flex; flex-direction: column; gap: 6px; margin-top: 10px; }
  textarea, select { padding: 6px 8px; border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--campo); color: var(--txt); font: inherit; }
  textarea { min-height: 56px; resize: vertical; }
  ul { padding-left: 20px; }
  li { margin: 6px 0; overflow-wrap: anywhere; white-space: pre-wrap; }
  button { margin-right: 6px; }
</style>
