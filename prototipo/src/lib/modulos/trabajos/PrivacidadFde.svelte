<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import {
    irVistaTrabajos,
    limpiarAvisosLocales,
    limpiarDatosLocalesDispositivos,
    limpiarDatosLocalesTrabajos,
    trabajos,
  } from '$lib/estado';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import Icono from '$lib/ui/Icono.svelte';

  let borrado = $state(false);

  function borrarDatosLocales() {
    limpiarDatosLocalesTrabajos();
    limpiarDatosLocalesDispositivos();
    limpiarAvisosLocales();
    borrado = true;
  }
</script>

<Tarjeta titulo="Privacidad del dispositivo">

  <div class="promesa">
    <Icono nombre="candado" />
    <strong>Sin analíticas. Tu audio no se comparte.</strong>
  </div>

  <div class="acciones-priv">
    <button type="button" class="btn-borrar" onclick={borrarDatosLocales}>
      Borrar datos locales
    </button>
    <button type="button" class="trab-link" onclick={() => irVistaTrabajos('inicio')}>
      Volver al resumen
    </button>
  </div>

  {#if borrado || trabajos.datosBorrados}
    <p class="trab-ok" role="status" aria-live="polite">
      Listo. Se limpiaron los filtros, avisos temporales y celulares vinculados en este dispositivo.
    </p>
  {/if}
</Tarjeta>

<ComoFunciona>
  <p>La app guarda el estado reciente de los trabajos, los avisos pendientes y la lista de equipos vinculados.</p>
  <p>Al borrar datos locales se limpian filtros, avisos temporales y vínculos de este dispositivo guardados en la app.</p>
</ComoFunciona>

<style>
  .promesa {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--sel);
    color: var(--pri-t);
    font-size: 0.875rem;
  }
  .acciones-priv { display: grid; gap: 6px; margin-top: 4px; }
  .btn-borrar {
    justify-self:start;
    min-height: 32px;
    padding: 0 18px;
    border-radius: 13px;
    background: var(--t-peligro-bg);
    color: var(--t-peligro);
    border: 1px solid var(--t-peligro);
    font-weight: 600;
    font-size: 0.875rem;
  }
</style>
