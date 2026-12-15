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

<label>
  <input type="checkbox" checked={marcada} disabled={deshabilitado}
    onchange={e => void consultar([{ id, marcada: e.currentTarget.checked }])} />
  Usar siempre en todos los proyectos
</label>
{#if error}<p role="alert">{error}</p>{/if}

<style>
  label { display: flex; align-items: center; gap: 6px; font-size: var(--f-sec); color: var(--txt2); }
  p { margin: 0; font-size: var(--f-sec); color: var(--rojo); }
</style>
