<script lang="ts">
  import {
    irVistaTrabajos,
    limpiarAvisosLocales,
    limpiarDatosLocalesDispositivos,
    limpiarDatosLocalesTrabajos,
    trabajos,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  let borrado = $state(false);

  function borrarDatosLocales() {
    limpiarDatosLocalesTrabajos();
    limpiarDatosLocalesDispositivos();
    limpiarAvisosLocales();
    borrado = true;
  }
</script>

<div class="trab-hoja priv-hoja">
  <span class="mono">Transparencia total</span>
  <h2 class="trab-h2">Privacidad</h2>

  <div class="promesa">
    <Icono nombre="candado" />
    <strong>Sin analíticas. Tu audio no se comparte.</strong>
  </div>

  <ol class="puntos">
    <li>
      <h3>1. Qué se guarda</h3>
      <p>
        Solo el estado reciente de tus trabajos, tus avisos pendientes y la lista de equipos vinculados para que puedas decidir rápido desde el celular.
      </p>
    </li>
    <li>
      <h3>2. Qué se comparte</h3>
      <p>
        Nada sin tu permiso. No usamos rastreadores ni analíticas, y el dictado por voz corre en tu navegador sin enviar audio a servicios de pago.
      </p>
    </li>
    <li>
      <h3>3. Cómo borrar</h3>
      <p>
        Puedes desvincular este celular en cualquier momento o limpiar los datos guardados en este dispositivo con el botón de abajo.
      </p>
    </li>
  </ol>

  <div class="acciones-priv">
    <button type="button" class="btn-borrar" onclick={borrarDatosLocales}>
      Borrar mis datos de este celular
    </button>
    <button type="button" class="trab-link" onclick={() => irVistaTrabajos('inicio')}>
      Volver al inicio
    </button>
  </div>

  {#if borrado || trabajos.datosBorrados}
    <p class="trab-ok" role="status" aria-live="polite">
      Listo (simulado). Se limpiaron los filtros, avisos temporales y celulares vinculados en este dispositivo.
    </p>
  {/if}
</div>

<style>
  .priv-hoja { display: grid; gap: 14px; }
  .promesa {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    font-size: 14px;
  }
  .puntos {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 10px;
  }
  .puntos li {
    padding: 14px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
  }
  .puntos h3 { margin: 0 0 4px; font-size: 14.5px; font-weight: 700; }
  .puntos p { margin: 0; font-size: 13.5px; color: var(--tx-2); line-height: 1.45; }
  .acciones-priv { display: grid; gap: 6px; margin-top: 4px; }
  .btn-borrar {
    width: 100%;
    min-height: 46px;
    padding: 0 18px;
    border-radius: 13px;
    background: var(--t-peligro-bg);
    color: var(--t-peligro);
    border: 1px solid var(--t-peligro);
    font-weight: 600;
    font-size: 14px;
  }
</style>
