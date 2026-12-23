<script lang="ts">
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { servicioInstalacion } from './instalacionServicio';

  let { id, deshabilitado = false }: { id: string; deshabilitado?: boolean } = $props();
  let marcada = $state(false);
  let error = $state('');

  async function consultar(cambios?: { id: string; marcada: boolean }[]) {
    error = '';
    try { marcada = (await servicioInstalacion().skillsMarcadas('equipo', cambios)).siempre.includes(id); }
    catch (e) { error = limpiarErrorBiblioteca(e, 'No se pudo consultar «usar siempre».'); }
  }
  $effect(() => { void consultar(); });
</script>

<label class="usar-siempre">
  <input type="checkbox" checked={marcada} disabled={deshabilitado}
    onchange={e => void consultar([{ id, marcada: e.currentTarget.checked }])} />
  <span>Usar siempre en todos los proyectos</span>
</label>
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .usar-siempre { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: var(--txt2); }
  .usar-siempre input:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .error { margin: 0; font-size: 13px; color: var(--hoy-rojo-texto); }
</style>
