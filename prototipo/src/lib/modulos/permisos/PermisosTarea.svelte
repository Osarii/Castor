<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
  import SelectorPermisos from './SelectorPermisos.svelte';
  import { cambiarPermisos } from './servicio';
  import { LIMITACION_MOTOR, nombreGuardado, normalizarModo, type ModoPermisos } from './modelo';
  let { objetivo, ocupado, ejecutarAccion }: { objetivo: ObjetivoPersistente; ocupado: boolean; ejecutarAccion: (fn: () => Promise<unknown>, mensaje?: string) => void } = $props();
  let modo = $state<ModoPermisos>('medio');
  let archivos = $state('');
  let editorAbierto = $state(false);
  $effect(() => { modo = normalizarModo(objetivo.politica.permisos); });
  const editable = $derived(objetivo.pausado && !objetivo.cancelado && !objetivo.tareas.some(t => t.estado === 'en_curso' || t.estado === 'verificada' || t.commit_fase || t.checkpoint));
  function guardar() {
    if (!window.confirm('¿Guardar estos permisos para esta tarea? Se mantiene en pausa y se revocan sus aprobaciones anteriores.')) return;
    ejecutarAccion(() => cambiarPermisos(objetivo.id, modo, archivos.split('\n').map(p => p.trim()).filter(Boolean)), 'Permisos guardados.');
  }
</script>
<div class="permisos-tarea">
  <p><strong>Permisos activos: {nombreGuardado(objetivo.politica.permisos)}</strong></p>
  {#if !editorAbierto}<p>{LIMITACION_MOTOR}</p>{/if}
  <details use:plegable bind:open={editorAbierto}>
    <summary>Cambiar permisos de esta tarea</summary>
    <SelectorPermisos valor={modo} deshabilitado={ocupado || !editable} alCambiar={valor => { modo = valor; }} />
    {#if modo === 'estricto'}<label>Archivos exactos autorizados, uno por línea<textarea bind:value={archivos} rows="3" disabled={ocupado || !editable} placeholder="src/main.ts"></textarea></label>{/if}
    <p>Tope total: {objetivo.politica.max_invocaciones ?? 'sin tope de llamadas heredado'} llamadas. Al cambiar de modo, se conserva el tope existente; si falta, se fija en 600.</p>
    {#if !editable}<p>Pausa la tarea para cambiar el modo. Las tareas con entregas o checkpoints conservan su política.</p>{/if}
    <button type="button" onclick={guardar} disabled={ocupado || !editable}>Guardar permisos</button>
  </details>
</div>
<style>
  .permisos-tarea, details[open] { display:grid; gap:12px; }
  p { margin:0; color:var(--txt2); font-size:0.8125rem; line-height:1.5; }
  summary { cursor:pointer; font-size:0.8125rem; }
  label { display:grid; gap:6px; font-size:0.8125rem; }
  textarea, button { padding:10px 12px; border:1px solid var(--linea2); border-radius:8px; color:var(--txt); background:var(--campo); font:inherit; }
  button { justify-self:start; min-height:40px; }
  button:disabled { opacity:0.5; cursor:not-allowed; }
  summary:focus-visible, textarea:focus-visible, button:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
</style>
