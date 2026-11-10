<script>
  import { Button } from './ui/button';
  let { total, pagina = $bindable(0), tamano = 40 } = $props();
  const ultima = $derived(Math.max(0, Math.ceil(total / tamano) - 1));
  $effect(() => { if (pagina > ultima) pagina = ultima; });
</script>

{#if total > tamano}
  <nav class="pager" aria-label="Paginación">
    <Button variant="outline" disabled={pagina === 0} onclick={() => pagina--}>Anterior</Button>
    <span aria-live="polite">{pagina + 1} / {ultima + 1}</span>
    <Button variant="outline" disabled={pagina >= ultima} onclick={() => pagina++}>Siguiente</Button>
  </nav>
{/if}
