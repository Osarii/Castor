<script lang="ts">
  import { getContext, untrack } from 'svelte';
  import { actividadCorrida, convertirPasoActividad } from '$lib/servicios/vistaFases';
  import { sinSolapar, sondear } from '$lib/util/sondeo';
  import { enTauri } from '$lib/util/tauri';

  let { mision }: { mision: string } = $props();
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  let ultima = $state('');

  $effect(() => {
    const id = mision.trim();
    if (!id || !enTauri()) return;
    ultima = '';
    let desde = 0;
    let desmontada = false;
    const consultar = sinSolapar(async () => {
      if (desmontada || !visible() || document.hidden) return;
      try {
        const { pasos, total } = await actividadCorrida(id, desde);
        if (desmontada) return;
        desde = total;
        const paso = pasos.at(-1);
        if (!paso) return;
        const { tipo, ruta } = convertirPasoActividad(paso);
        ultima = ruta && tipo === 'edit' ? `Editando ${ruta}`
          : ruta && tipo === 'read' ? `Leyendo ${ruta}` : paso.titulo.trim() || ruta || '';
      } catch {
        if (!desmontada) ultima = '';
      }
    });
    $effect(() => {
      if (visible()) return untrack(() => sondear(consultar, 2000));
    });
    return () => { desmontada = true; };
  });
</script>

{#if ultima}<p title={ultima}>{ultima}</p>{/if}

<style>
  p { margin:0; padding:0 12px 8px 52px; color:var(--txt3); font:var(--f-sec)/1.4 var(--mono); overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
</style>
