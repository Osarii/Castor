<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { bucleLineal, fotogramas, progreso } from '$lib/ui/movimiento';
  let { etapa, porcentaje }: { etapa: string; porcentaje?: number } = $props();
  const valores = new Map<string, number>();
  let barrido = $state<HTMLElement>();
  let brillo = $state<HTMLElement>();
  const tramo = $derived(Math.floor((porcentaje ?? 0) / 10));

  $effect(() => {
    if (!barrido || movimientoReducido()) return;
    const animacion = bucleLineal(barrido, [
      { offset: 0, transform: 'translateX(-100%)' },
      { offset: 1, transform: 'translateX(340%)' },
    ], 1.5);
    return () => animacion?.cancel();
  });

  $effect(() => {
    if (!brillo || !tramo) return;
    const destello = fotogramas(brillo, [
      { transform: 'translateX(-100%)', opacity: 0 },
      { transform: 'translateX(120%)', opacity: .45 },
      { transform: 'translateX(400%)', opacity: 0 },
    ], .45, 'power2.out');
    return () => destello.matar();
  });
</script>

<div class="barra" role="progressbar" aria-label={etapa} aria-valuenow={porcentaje}>
  {#if porcentaje === undefined}
    <span class="barrido" bind:this={barrido}></span>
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
