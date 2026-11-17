<script lang="ts">
  import { onMount } from 'svelte';
  import { nav, tema, cargarProyectos, retroceder } from '$lib/estado';
  import { modulos } from '$lib/modulos/registro';
  import Barras from '$lib/layout/Barras.svelte';
  import IslaTop from '$lib/layout/IslaTop.svelte';
  import Pantalla from '$lib/ui/Pantalla.svelte';
  import Diagnostico from '$lib/diag/Diagnostico.svelte';
  // Solo en la compilación de diagnóstico (VITE_DIAG=1); en la normal no se incluye.
  const diag = import.meta.env.VITE_DIAG === '1';

  // La clase .devsec vive en <html> para que cualquier componente reaccione a ella.
  $effect(() => { document.documentElement.classList.toggle('devsec', nav.devsec); });

  onMount(() => {
    document.documentElement.dataset.theme = tema.actual;
    cargarProyectos();
    // Al cargar no se anima nada; las transiciones se habilitan dos cuadros después.
    requestAnimationFrame(() => requestAnimationFrame(() => document.documentElement.classList.remove('sin-trans')));
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') retroceder(); }} />

{#each modulos as m (m.id)}
  <Pantalla id={m.id} persistente={m.persistente}><m.componente /></Pantalla>
{/each}

<Barras />
<IslaTop />
{#if diag}<Diagnostico />{/if}
