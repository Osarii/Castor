<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { borde } from '$lib/ui/movimiento';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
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
  let encolada = $state.raw<MarcaConfirmacion>();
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
    untrack(() => { texto = ''; tarea = ''; editando = null; error = null; encolada = undefined; });
  });

  async function guardar() {
    if (!objetivoId || ocupada) return;
    const id = objetivoId;
    ocupada = true;
    error = null;
    try {
      if (editando) await servicioObjetivos.editarMensaje(id, editando, texto);
      else {
        await servicioObjetivos.encolarMensaje(id, texto, tarea || undefined);
        if (objetivoId === id) encolada = marcarConfirmacion();
      }
      if (objetivoId !== id) return;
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
  <details use:plegable={{ popover: true, efecto: { ...borde, vars: { y: 24, opacidad: 0 } }, origen: 'bottom left' }} class="popover-vista cola" aria-label="Mensajes para el siguiente turno">
    <summary class="control-vista" title="Notas para el siguiente turno">Nota{pendientes.length ? ` · ${pendientes.length}` : ''}</summary>
    <div class="contenido-popover-vista">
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
        <div class="accion-nota">
          <button type="submit" class="b" disabled={ocupada || !notaValida(texto)}>{editando ? 'Guardar edición' : 'Encolar nota'}</button>
          {#if encolada}{#key encolada}<Confirmacion marca={encolada} mensaje="Nota encolada" />{/key}{/if}
        </div>
        {#if editando}<button type="button" class="b" onclick={() => { editando = null; texto = ''; }}>Descartar edición</button>{/if}
      </form>
    {/if}
    {#if pendientes.length}
      <ul>{#each pendientes as nota (nota.id)}
        <li><span>{nota.texto} {nota.tarea ? `· ${nota.tarea}` : ''}</span>
          <button type="button" class="b" disabled={ocupada || sinTurnos} onclick={() => { editando = nota.id; texto = nota.texto; }}>Editar</button>
          <button type="button" class="b" disabled={ocupada} onclick={() => void cancelar(nota.id)}>Cancelar</button>
        </li>
      {/each}</ul>
    {/if}
    {#if entregados.length}<details use:plegable><summary>Entregadas ({entregados.length})</summary><ul>{#each entregados as nota (nota.id)}<li>{nota.texto} · Misión {nota.entregado_en?.mision}</li>{/each}</ul></details>{/if}
    </div>
  </details>
{/if}

<style>
  .cola > summary { border:1px solid var(--borde-vista); border-radius:var(--r-boton); }
  .cola .contenido-popover-vista { inset: auto auto calc(100% + 7px) 0; width:min(21rem, calc(100cqw - 32px)); }
  summary { cursor: default; color: var(--txt2); }
  p { margin: 4px 0; color: var(--txt2); }
  form { display: flex; flex-direction: column; gap: 6px; margin-top: 10px; }
  .accion-nota { display:flex; align-items:center; }
  .accion-nota button { flex:1; }
  textarea, select { padding: 6px 8px; border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--campo); color: var(--txt); font: inherit; }
  textarea { min-height: 56px; resize: vertical; }
  ul { padding-left: 20px; }
  li { margin: 6px 0; overflow-wrap: anywhere; white-space: pre-wrap; }
  button { margin-right: 6px; }
</style>
