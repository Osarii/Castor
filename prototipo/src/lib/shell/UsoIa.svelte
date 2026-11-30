<script lang="ts">
  import { abrirPanel } from './escritorio.svelte';
  import { cargadoresPaneles } from '$lib/modulos/registro';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import Portal from '$lib/ui/Portal.svelte';

  let abierto = $state(false);
  function cerrar() { abierto = false; }
</script>

<button class="isla" title="Ver cuotas por cuenta y reinicios" aria-haspopup="dialog" aria-expanded={abierto} onclick={() => abierto = true}>
  <Icono nombre="onda" /><span>Uso de IA</span>
</button>

{#if abierto}
  <Portal>
    <button class="fuera" aria-label="Cerrar uso de IA" tabindex="-1" onclick={cerrar}></button>
    <div class="detalle" role="dialog" aria-label="Uso de IA" aria-modal="true" tabindex="-1" use:focoDialogo={cerrar}>
      <header>
        <h2>Uso de IA</h2>
        <button class="b" onclick={() => { cerrar(); abrirPanel('cuotas'); }}>Abrir panel</button>
        <button class="b" onclick={cerrar}>Cerrar</button>
      </header>
      {#await cargadoresPaneles.cuotas()}
        <p role="status">Abriendo cuotas…</p>
      {:then modulo}
        <modulo.default />
      {:catch}
        <p role="alert">No se pudieron abrir las cuotas. Cierra y vuelve a abrir Uso de IA para reintentar.</p>
      {/await}
    </div>
  </Portal>
{/if}

<style>
  .isla{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:6px;min-width:0;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);color:var(--txt);font-size:var(--f-sec)}
  .isla:hover,.isla:focus-visible{background:var(--hover)}
  .isla :global(.ic){width:1rem;height:1rem;flex:none}
  .fuera{position:fixed;inset:0;width:100%;height:100%;cursor:default;background:transparent}
  .detalle{position:fixed;bottom:var(--borde-barra-inferior,72px);left:50%;transform:translateX(-50%);width:min(30rem,calc(100vw - 24px));max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px));overflow:auto;padding:16px;border:1px solid var(--linea2);border-radius:16px;background:var(--panel);color:var(--txt);box-shadow:var(--sombra-menu);font-size:var(--f-sec)}
  header{display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:14px}h2{margin:0;font-size:1.125rem;flex:1}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
</style>
