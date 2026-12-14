<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { barridoCarga, fotogramas, progreso } from '$lib/ui/movimiento';
  let { etapa, porcentaje }: { etapa: string; porcentaje?: number } = $props();
  const valores = new Map<string, number>();
  let brillo = $state<HTMLElement>();
  const tramo = $derived(Math.floor((porcentaje ?? 0) / 10));

  $effect(() => {
    if (!brillo || !tramo) return;
    const destello = fotogramas(brillo, [
      { transform: 'translateX(-110%) scaleX(.9)', opacity: 0 },
      { transform: 'translateX(130%) scaleX(1.25)', opacity: .55 },
      { transform: 'translateX(420%) scaleX(.95)', opacity: 0 },
    ], .52, 'power4.out');
    return () => destello.matar();
  });
</script>

<div class="barra" role="progressbar" aria-label={etapa} aria-valuenow={porcentaje}>
  {#if porcentaje === undefined}
    <span class="barrido" use:barridoCarga={{ activo: !movimientoReducido(), segundos: 1.5, recorrido: 340 }}></span>
  {:else}
    {#key etapa}
      <span class="avance" use:progreso={{ valor: porcentaje / 100, id: etapa, valores }}>
        <span class="brillo" bind:this={brillo}></span>
      </span>
    {/key}
  {/if}
</div>

<style>
  .barra { height:8px; overflow:hidden; border:1px solid var(--linea2); border-radius:4px; background:var(--campo); }
  .avance, .barrido { display:block; height:100%; border-radius:inherit; background:var(--traza-en-curso); }
  .avance { transform-origin:left center; overflow:hidden; }
  .barrido { width:30%; }
  .brillo { display:block; width:25%; height:100%; opacity:0;
    background:linear-gradient(90deg, transparent, var(--panel), transparent); }
</style>
