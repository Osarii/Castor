<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import CatalogoBiblioteca from './CatalogoBiblioteca.svelte';
  import EmpresasBiblioteca from './EmpresasBiblioteca.svelte';
  import ExploradorGithub from './ExploradorGithub.svelte';
  import RankingsBiblioteca from './RankingsBiblioteca.svelte';

  type SeccionPanel = 'catalogo' | 'rankings' | 'empresas' | 'github';
  let seccion = $state<SeccionPanel>('catalogo');
</script>

<section class="panel-skills" aria-label="Skills y plugins">
  <header class="cabecera">
    <div class="intro">
      <h2>Skills y plugins</h2>
      <p>
        Explora el catálogo completo, consulta rankings de tendencia y colecciones por empresa,
        o busca repositorios públicos directamente en GitHub.
      </p>
    </div>
    <nav class="modos" aria-label="Origen de exploración">
      <button
        type="button"
        class="b"
        aria-pressed={seccion === 'catalogo'}
        onclick={() => { seccion = 'catalogo'; }}
      >
        <Icono nombre="libro" />
        Catálogo completo
      </button>
      <button
        type="button"
        class="b"
        aria-pressed={seccion === 'rankings'}
        onclick={() => { seccion = 'rankings'; }}
      >
        <Icono nombre="onda" />
        Rankings
      </button>
      <button
        type="button"
        class="b"
        aria-pressed={seccion === 'empresas'}
        onclick={() => { seccion = 'empresas'; }}
      >
        <Icono nombre="maletin" />
        Por empresa
      </button>
      <button
        type="button"
        class="b"
        aria-pressed={seccion === 'github'}
        onclick={() => { seccion = 'github'; }}
      >
        <Icono nombre="globo" />
        Explorar GitHub
      </button>
    </nav>
  </header>

  {#if seccion === 'catalogo'}
    <CatalogoBiblioteca alIrAGithub={() => { seccion = 'github'; }} />
  {:else if seccion === 'rankings'}
    <RankingsBiblioteca alIrAGithub={() => { seccion = 'github'; }} />
  {:else if seccion === 'empresas'}
    <EmpresasBiblioteca alIrAGithub={() => { seccion = 'github'; }} />
  {:else}
    <ExploradorGithub />
  {/if}
</section>

<style>
  .panel-skills {
    display: grid;
    gap: 1rem;
    min-width: 0;
    color: var(--txt);
  }
  .cabecera {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: space-between;
    gap: 0.75rem 1rem;
    padding-bottom: 0.75rem;
    border-bottom: 1px solid var(--linea);
  }
  .intro {
    display: grid;
    gap: 0.35rem;
    min-width: 0;
  }
  h2, p { margin: 0; }
  h2 { font-size: 1.25rem; }
  p { color: var(--txt2); line-height: 1.5; max-width: 72ch; }
  .modos {
    display: flex;
    flex-wrap: wrap;
    gap: 0.45rem;
  }
  .modos [aria-pressed='true'] {
    background: var(--sel);
    color: var(--pri-t);
    border-color: var(--pri);
  }
</style>
