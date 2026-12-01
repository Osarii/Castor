<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { escritorio, mostrarVentana } from './escritorio.svelte';
  const { nav } = usarNavegacion();
  import { untrack } from 'svelte';
  import { reservasDiseno, reservarDiseno, liberarDiseno } from '$lib/modulos/design/reservas.svelte';
  const id = untrack(() => escritorio.trabajos.find(v => v.navegacion.nav === nav)?.id ?? 'principal');
  const proyecto = $derived(nav.proyecto ?? '');
  const propietaria = $derived(reservasDiseno[proyecto]);
  $effect(() => {
    const p = proyecto;
    if (p && !propietaria) untrack(() => reservarDiseno(p, id));
  });
  $effect(() => {
    const p = proyecto;
    return () => liberarDiseno(p, id);
  });
</script>
{#if propietaria && propietaria !== id}
  <div class="diseno-ocupado" role="status"><p>El diseño de este proyecto está abierto en otra ventana.</p><button class="b" onclick={() => mostrarVentana(propietaria!)}>Ir a la ventana de Diseño</button></div>
{:else if propietaria === id}
  {#await import('$lib/modulos/design/DesignMode.svelte')}<p role="status">Abriendo diseño…</p>{:then modulo}<modulo.default />{:catch}<p transition:suave|global role="alert">No se pudo abrir Diseño.</p>{/await}
{/if}
<style>.diseno-ocupado{padding:16px;overflow-wrap:anywhere}</style>
