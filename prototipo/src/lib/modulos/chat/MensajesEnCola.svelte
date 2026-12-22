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
  <details use:plegable={{ popover: true, efecto: { ...borde, vars: { y: 24, opacidad: 0 } }, origen: 'bottom right' }} class="popover-vista cola" aria-label="Mensajes para el siguiente turno">
    <summary class="control-vista fantasma" title="Notas para el siguiente turno">Nota{pendientes.length ? ` · ${pendientes.length}` : ''}</summary>
    <div class="contenido-popover-vista con-formulario">
    <p>No interrumpe al agente ni gasta cuota; se entrega cuando empiece el siguiente turno que autoricés.</p>
    <p>No pegués claves acá.</p>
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
          <button type="submit" class="control-vista" disabled={ocupada || !notaValida(texto)}>{editando ? 'Guardar edición' : 'Encolar nota'}</button>
          {#if encolada}{#key encolada}<Confirmacion marca={encolada} mensaje="Nota encolada" />{/key}{/if}
        </div>
        {#if editando}<button type="button" class="control-vista" onclick={() => { editando = null; texto = ''; }}>Descartar edición</button>{/if}
      </form>
    {/if}
    {#if pendientes.length}
      <ul>{#each pendientes as nota (nota.id)}
        <li><span>{nota.texto} {nota.tarea ? `· ${nota.tarea}` : ''}</span>
          <button type="button" class="control-vista" disabled={ocupada || sinTurnos} onclick={() => { editando = nota.id; texto = nota.texto; }}>Editar</button>
          <button type="button" class="control-vista" disabled={ocupada} onclick={() => void cancelar(nota.id)}>Cancelar</button>
        </li>
      {/each}</ul>
    {/if}
    {#if entregados.length}<details use:plegable><summary>Entregadas ({entregados.length})</summary><ul>{#each entregados as nota (nota.id)}<li>{nota.texto} · Misión {nota.entregado_en?.mision}</li>{/each}</ul></details>{/if}
    </div>
  </details>
{/if}

<style>
  .cola .contenido-popover-vista { inset:auto 0 calc(100% + 14px) auto; inline-size:min(21rem, calc(100cqw - 32px)); padding:14px 16px 16px; font-size:14px; }
  summary { cursor:default; }
  p { margin:4px 0; color:var(--txt2); }
  [role='alert'] { color:var(--hoy-rojo-texto); }
  form { display:flex; flex-direction:column; gap:6px; margin-top:12px; }
  label { color:var(--hoy-titulo); font-weight:600; }
  .accion-nota { display:flex; align-items:center; margin-top:4px; }
  .accion-nota button { flex:1; }
  textarea, select { padding:9px 12px; border:0; border-radius:12px; background:var(--hoy-fila); color:var(--txt); font:15px/1.4 var(--sans); }
  :is(textarea, select):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  textarea { min-height:64px; resize:vertical; }
  ul { margin:10px 0 0; padding:0; list-style:none; }
  li { padding:6px 0; overflow-wrap:anywhere; white-space:pre-wrap; }
</style>
