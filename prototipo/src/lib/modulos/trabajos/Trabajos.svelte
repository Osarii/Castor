<script lang="ts">
  import { onMount } from 'svelte';
  import { cargarTrabajos, irVistaTrabajos, trabajos, type VistaTrabajos } from '$lib/estado';
  import Pasos, { type ItemPaso } from '$lib/ui/Pasos.svelte';
  import './trabajos.css';
  import GrabarProblema from './GrabarProblema.svelte';
  import ConfirmarResumen from './ConfirmarResumen.svelte';
  import TableroTrabajos from './TableroTrabajos.svelte';
  import DetalleTrabajo from './DetalleTrabajo.svelte';
  import PerfilFde from './PerfilFde.svelte';

  const PASOS: readonly (ItemPaso & { id: VistaTrabajos; titulo: string })[] = [
    { id: 'grabar', etiqueta: 'Audio', titulo: '1 · Empresario: Cuéntanos tu problema' },
    { id: 'resumen', etiqueta: 'Resumen', titulo: '2 · Empresario: Confirma el resumen' },
    { id: 'tablero', etiqueta: 'Trabajos', titulo: '3 · FDE: Trabajos para ti' },
    { id: 'detalle', etiqueta: 'Detalle', titulo: '4 · FDE: Detalle del trabajo' },
    { id: 'perfil', etiqueta: 'Perfil', titulo: '5 · Perfil del FDE' },
  ];

  const numeroPaso = $derived(Math.max(1, PASOS.findIndex((p) => p.id === trabajos.vista) + 1));
  let dialogo: HTMLDialogElement | undefined = $state();

  onMount(() => {
    if (!trabajos.cargado) cargarTrabajos();
  });

  function saltar(id: VistaTrabajos) {
    dialogo?.close();
    irVistaTrabajos(id);
  }
</script>

<div class="tablero">
  <div class="trab-flujo">
    <div class="cab">
      <div class="cab-top">
        <span class="mono">Castor Trabajos</span>
        <span class="mono">Paso {numeroPaso} de {PASOS.length}</span>
      </div>
      <Pasos items={PASOS} actual={trabajos.vista} />
    </div>

    {#if trabajos.error}
      <p class="error" role="alert">{trabajos.error}</p>
    {/if}

    <div class="vista">
      {#if trabajos.vista === 'grabar'}
        <GrabarProblema />
      {:else if trabajos.vista === 'resumen'}
        <ConfirmarResumen />
      {:else if trabajos.vista === 'tablero'}
        <TableroTrabajos />
      {:else if trabajos.vista === 'detalle'}
        <DetalleTrabajo />
      {:else}
        <PerfilFde />
      {/if}
    </div>

    <div class="pie">
      <button type="button" class="trab-link" onclick={() => dialogo?.showModal()}>
        Índice de pantallas
      </button>
    </div>
  </div>
</div>

<dialog class="indice" bind:this={dialogo} aria-labelledby="indice-titulo">
  <div class="indice-cab">
    <h2 id="indice-titulo">Índice de pantallas</h2>
    <button type="button" class="trab-link" onclick={() => dialogo?.close()}>Cerrar</button>
  </div>
  <ol class="indice-lista">
    {#each PASOS as p (p.id)}
      <li>
        <button
          type="button"
          aria-current={trabajos.vista === p.id ? 'page' : undefined}
          onclick={() => saltar(p.id)}
        >
          {p.titulo}
        </button>
      </li>
    {/each}
  </ol>
</dialog>

<style>
  .cab { margin-bottom: 18px; }
  .cab-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
  }
  .vista { animation: entra 0.18s var(--e-out); }
  .error {
    margin: 0 0 12px;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
  }
  .pie { display: flex; justify-content: center; margin-top: 14px; }
  .indice {
    margin: auto;
    width: min(420px, calc(100% - 28px));
    border: 1px solid var(--line-2);
    border-radius: 18px;
    background: var(--bloque);
    color: var(--tx);
    padding: 18px;
    box-shadow: var(--sombra);
  }
  .indice::backdrop { background: rgba(10, 16, 13, 0.55); }
  .indice-cab { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .indice-cab h2 { font-size: 16px; }
  .indice-lista { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; }
  .indice-lista button {
    width: 100%;
    min-height: 44px;
    padding: 8px 12px;
    text-align: left;
    border-radius: 10px;
    background: var(--bloque-2);
    font-size: 13.5px;
  }
  .indice-lista button[aria-current='page'] {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    font-weight: 600;
  }
  @media (max-width: 720px) {
    .tablero { padding: 64px 12px 36px; }
  }
</style>
