<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';

  let { teclado, enfocar, alCerrar, children }: { teclado: boolean; enfocar: boolean; alCerrar: () => void; children: Snippet } = $props();
  let panel: HTMLDivElement;
  onMount(() => {
    if (enfocar) panel.querySelector<HTMLButtonElement>('button')?.focus();
  });
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => !teclado };
  function escape(nodo: HTMLElement) {
    const cerrar = (evento: KeyboardEvent) => {
      if (evento.key !== 'Escape' || evento.defaultPrevented) return;
      evento.preventDefault();
      evento.stopPropagation();
      alCerrar();
    };
    nodo.addEventListener('keydown', cerrar);
    return { destroy: () => nodo.removeEventListener('keydown', cerrar) };
  }
</script>

<div class="inspector-biblioteca" bind:this={panel} in:alternarMovimiento={fundido} use:escape>
  {@render children()}
</div>

<style>
  .inspector-biblioteca { min-width: 0; min-height: 100%; background: var(--hoy-fila); color: var(--txt); }
</style>
