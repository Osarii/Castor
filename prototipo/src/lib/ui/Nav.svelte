<script lang="ts" generics="T extends { id: string }">
  import { duracionAccesible } from '$lib/estado/accesibilidad.svelte';
  import type { Snippet } from 'svelte';
  import { flip } from 'svelte/animate';
  import { fly } from 'svelte/transition';

  let {
    items,
    activo,
    onelegir,
    item,
    escalonar = false,
    esCabecera = () => false,
  }: {
    items: T[];
    activo: string | null;
    onelegir: (it: T) => void;
    item: Snippet<[T]>;
    escalonar?: boolean;
    /** Filas que agrupan (p. ej. un dispositivo): se dibujan pero no se seleccionan. */
    esCabecera?: (it: T) => boolean;
  } = $props();

  let lista: HTMLElement;
  // El indicador es UN elemento que se desliza (solo transform): nunca se
  // reinicia al cambiar de sección porque la barra no se vuelve a montar.
  let ind = $state({ y: 0, h: 0, visible: false, sinAnim: true });
  let estabaVisible = false; // no reactivo: el efecto solo ESCRIBE `ind`, nunca lo lee

  $effect(() => {
    // dependencias: opción activa y cantidad de elementos
    const id = activo;
    void items.length;
    const el = id ? lista.querySelector<HTMLElement>(`[data-id="${CSS.escape(id)}"]`) : null;
    if (!el) {
      ind = { y: 0, h: 0, visible: false, sinAnim: true };
      estabaVisible = false;
      return;
    }
    // La primera vez aparece en su sitio sin deslizarse; después siempre se desliza.
    ind = { y: el.offsetTop, h: el.offsetHeight, visible: true, sinAnim: !estabaVisible };
    estabaVisible = true;
  });
</script>

<nav class="nav" class:escalonar bind:this={lista}>
  <span class="nav-ind" class:sin-anim={ind.sinAnim} aria-hidden="true"
    style:transform="translateY({ind.y}px)" style:height="{ind.h}px" style:opacity={ind.visible ? 1 : 0}></span>
  {#each items as it, i (it.id)}
    <div class="nav-fila" animate:flip={{ duration: duracionAccesible(220), easing: (t) => 1 - Math.pow(1 - t, 3) }} in:fly={{ x: -16, duration: duracionAccesible(220) }}>
      {#if esCabecera(it)}
        <div class="nav-cab">{@render item(it)}</div>
      {:else}
        <button class="nav-item" class:is-on={it.id === activo} data-id={it.id} style:--i={i}
          aria-current={it.id === activo ? 'page' : undefined}
          onclick={() => onelegir(it)}>
          {@render item(it)}
        </button>
      {/if}
    </div>
  {/each}
</nav>

<style>
  .nav { position: relative; display: flex; flex-direction: column; gap: 2px; }
  /* Separación entre grupos (la primera fila es la 2.ª: la 1.ª es el indicador) */
  .nav-fila:not(:nth-child(2)) > .nav-cab { margin-top: 10px; }
  .nav-cab { padding-bottom: 2px; }
  .nav-ind {
    position: absolute; left: 0; right: 0; top: 0; border-radius: 11px; background: var(--panel);
    /* Recorrido parejo y sin prisa (antes la curva hacía casi todo al inicio y se sentía brusco) */
    transition: transform var(--t-medio) cubic-bezier(0.45, 0, 0.2, 1), opacity var(--t-medio); pointer-events: none;
  }
  .nav-ind.sin-anim { transition: none; }
  .nav-ind::before {
    content: ''; position: absolute; left: -10px; top: 50%; width: 4px; height: 16px; margin-top: -8px;
    border-radius: 0 3px 3px 0; background: var(--pri);
  }
  .nav-item {
    position: relative; display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 6px 10px;
    border-radius: 11px; color: var(--txt2); text-align: left; width: 100%; transition: color 0.2s, background-color 0.2s;
  }
  .nav-item:hover { color: var(--txt); background: var(--hover); }
  .nav-item.is-on { color: var(--txt); background: transparent; }
  .nav-item :global(.ic) { color: var(--txt3); }
  .nav-item.is-on :global(.ic) { color: var(--pri); }

  /* Entrada escalonada de las opciones de DEVSEC */
  .escalonar .nav-item {
    opacity: 0; transform: translateX(18px);
    transition: opacity var(--t-medio), transform var(--t-medio) var(--e-res), color var(--t-medio), background-color var(--t-medio);
  }
  :global(.devsec) .escalonar .nav-item { opacity: 1; transform: none; transition-delay: calc(0.1s + var(--i) * 0.05s); }
</style>
