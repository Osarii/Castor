<script lang="ts">
  import type { Snippet } from 'svelte';
  import { nav, type Pantalla } from '$lib/estado';

  let { id, children, persistente = false }: { id: Pantalla; children: Snippet; persistente?: boolean } = $props();

  const activa = $derived(nav.pantalla === id);

  // Solo la pantalla persistente (el lienzo) sigue montada al salir, para no perder su
  // estado. Mientras está oculta se «duerme» (content-visibility) y no ocupa memoria gráfica.
  let dormida = $state(false);
  $effect(() => {
    if (!persistente) return;
    if (activa) { dormida = false; return; }
    const t = setTimeout(() => (dormida = true), 250);
    return () => clearTimeout(t);
  });
</script>

{#if persistente}
  <section class="screen persistente" class:is-on={activa} class:dormida aria-hidden={!activa} inert={!activa}>
    {@render children()}
  </section>
{:else if activa}
  <!-- Las demás pantallas existen SOLO mientras se ven: al salir se desmontan y liberan
       sus capas. El cambio es instantáneo (sin fundido): crear una capa de pantalla
       completa para animarla costaba cuadros en WebKit. El movimiento lo da el indicador. -->
  <section class="screen">
    {@render children()}
  </section>
{/if}

<style>
  .screen { position: fixed; inset: 0; overflow: auto; contain: strict; }
  .persistente { opacity: 0; visibility: hidden; transition: opacity 0.2s var(--e-out), visibility 0s 0.2s; }
  .persistente.is-on { opacity: 1; visibility: visible; transition-delay: 0s; }
  .persistente.dormida { content-visibility: hidden; }
  /* Las animaciones infinitas (p. ej. la arista viva del lienzo) no gastan nada fuera de pantalla */
  .persistente:not(.is-on) :global(*) { animation-play-state: paused !important; }
</style>
