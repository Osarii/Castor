<script lang="ts">
  import { getContext } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { leerCierre, prepararWebCierre } from './servicio';
  import { abrirEnNavegadorIntegrado, type CierreProyecto } from './recorridoModelo';
  let { objetivo, proyecto, cierreVerificado }: { objetivo: string; proyecto: string; cierreVerificado?: CierreProyecto | null } = $props();
  const { irDiseno } = usarNavegacion();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let cierre = $state.raw<CierreProyecto | null>(null);
  let abriendo = $state(false), error = $state('');
  const efectivo = $derived(cierreVerificado === undefined ? cierre : cierreVerificado);
  sondearVisible(async () => {
    const id = objetivo;
    try {
      const siguiente = await leerCierre(id);
      if (id === objetivo) cierre = siguiente;
    } catch { /* El recorrido conserva su propia lectura y recuperación. */ }
  }, 5000, () => enEscritorio && visible() && cierreVerificado === undefined && cierre?.estado !== 'terminado' && cierre?.estado !== 'fallido');

  async function abrir() {
    abriendo = true; error = '';
    try { await abrirEnNavegadorIntegrado(objetivo, proyecto, { preparar: prepararWebCierre, abrirDiseno: irDiseno }); }
    catch (e) { error = String(e); }
    finally { abriendo = false; }
  }
</script>

{#if efectivo?.estado === 'terminado' && efectivo.web}
  <button class="control-vista" onclick={abrir} disabled={abriendo}>{abriendo ? 'Abriendo la web…' : 'Abrir la web'}</button>
  {#if error}<small class="error seleccionable" role="alert">{error}</small>{/if}
{/if}

<style>
  .error { color:var(--rojo); overflow-wrap:anywhere; }
</style>
