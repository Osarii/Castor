<script lang="ts">
  import type { Snippet } from 'svelte';
  import { seguirCapsula, esperarSalida } from './flotanteServicio';

  let { id, ancla, abierta, cerrar, children }: {
    id: string; ancla: HTMLButtonElement | undefined; abierta: boolean;
    cerrar: () => void; children: Snippet;
  } = $props();
  let capa: HTMLDivElement;
  let saliendo = $state(false);
  let estuvoAbierta = false;
  $effect(() => {
    if (ancla && capa) return seguirCapsula(ancla, capa);
  });
  $effect(() => {
    if (abierta) { estuvoAbierta = true; saliendo = true; return; }
    if (!estuvoAbierta) return;
    return esperarSalida(capa, () => saliendo = false);
  });
  function teclado(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.defaultPrevented) return;
    e.preventDefault(); e.stopPropagation(); cerrar(); ancla?.focus({ preventScroll: true });
  }
</script>

<!-- La capa superior evita el recorte sin mover el DOM ni alterar el orden de Tab. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={capa} {id} class="flotante-barra" class:abierta popover="manual" data-acordeon
  data-superpuesta={abierta || saliendo ? '' : undefined} inert={!abierta} aria-hidden={!abierta}
  onkeydown={teclado}>
  {@render children()}
</div>

<style>
  .flotante-barra { position:fixed; inset:auto; margin:0; box-sizing:border-box; min-width:0; padding:8px; border:1px solid var(--linea2); border-radius:var(--r-panel); background:var(--panel); color:var(--txt); box-shadow:var(--sombra-menu); overflow:auto; overscroll-behavior:contain; scrollbar-width:thin; z-index:49; opacity:0; transform:translateY(8px); transform-origin:bottom; pointer-events:none; transition:transform var(--t-acordeon) var(--e-out),opacity var(--t-acordeon) var(--e-out); }
  .flotante-barra.abierta { opacity:1; transform:translateY(0); pointer-events:auto; }
  @media (prefers-reduced-motion:reduce) { .flotante-barra { transition:none; transform:none; } }
</style>
