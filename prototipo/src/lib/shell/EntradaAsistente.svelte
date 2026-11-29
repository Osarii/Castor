<script lang="ts">
  let abierto = $state(false);
  let boton: HTMLButtonElement;
  function cerrar() { abierto = false; queueMicrotask(() => boton?.focus()); }
  function teclado(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.altKey && !e.shiftKey && e.code === 'KeyP' && !e.repeat && !document.querySelector('[aria-modal="true"]')) {
      e.preventDefault(); abierto ? cerrar() : abierto = true;
    }
  }
</script>

<svelte:window onkeydown={teclado} />
<button bind:this={boton} class="entrada-asistente" type="button" aria-expanded={abierto} aria-keyshortcuts="Control+Alt+P Meta+Alt+P" onclick={() => abierto ? cerrar() : abierto = true} title="Asistente · Ctrl/⌘ + Alt + P">Asistente</button>
{#if abierto}
  {#await import('$lib/modulos/asistente/Asistente.svelte')}<p class="cargando" role="status">Abriendo asistente…</p>{:then modulo}<modulo.default {cerrar} />{:catch}<p class="cargando" role="alert">No se pudo abrir el asistente. Ciérralo y vuelve a intentar.</p>{/await}
{/if}

<style>
  .entrada-asistente{position:fixed;right:1rem;bottom:var(--borde-barra-inferior,72px);z-index:54;min-height:2.75rem;padding:.5rem 1rem;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);color:var(--txt);font-size:var(--f-sec);font-weight:650}.entrada-asistente:hover{background:var(--hover)}.entrada-asistente:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}.cargando{position:fixed;right:1rem;bottom:calc(var(--borde-barra-inferior,72px) + 3.5rem);z-index:55;max-width:calc(100vw - 2rem);padding:1rem;background:var(--panel);color:var(--txt);border-radius:var(--r-control)}
</style>
