<script lang="ts" module>
  export type MarcaConfirmacion = { instante: number };
  export const marcarConfirmacion = (): MarcaConfirmacion => ({ instante: Date.now() });
  const mostradas = new WeakSet<MarcaConfirmacion>();
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { rebotarConfirmacion } from './movimiento';
  import Icono from './Icono.svelte';

  let { marca, mensaje }: { marca: MarcaConfirmacion; mensaje?: string } = $props();
  let visible = $state(false);
  onMount(() => {
    if (mostradas.has(marca) || Date.now() - marca.instante > 1500) return;
    mostradas.add(marca);
    visible = true;
    const reloj = setTimeout(() => { visible = false; }, 850);
    return () => clearTimeout(reloj);
  });

  function animar(nodo: HTMLElement) {
    const movimiento = rebotarConfirmacion(nodo);
    return { destroy: movimiento.matar };
  }
</script>

{#if visible}
  <span class="confirmacion" use:animar role={mensaje ? 'status' : undefined} aria-hidden={mensaje ? undefined : true}>
    <Icono nombre="check" />
    {#if mensaje}<span class="mensaje">{mensaje}</span>{/if}
  </span>
{/if}

<style>
  .confirmacion { display:inline-flex; flex:none; align-items:center; vertical-align:middle; color:var(--ok); }
  .mensaje { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); white-space:nowrap; }
</style>
