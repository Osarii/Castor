<script lang="ts">
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { crearTrabajoDesdeHojaFde, fde } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let { oncreado }: { oncreado: () => void } = $props();

  let cliente = $state('');
  let nombre = $state('');
  let guardando = $state(false);
  const enLinea = $derived(estaEnLinea());

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!sesion.perfil?.id || !enLinea || guardando) return;
    guardando = true;
    const res = await crearTrabajoDesdeHojaFde(sesion.perfil.id, cliente, nombre);
    guardando = false;
    if (res) {
      cliente = '';
      nombre = '';
      oncreado();
    }
  }
</script>

{#if fde.hojaNuevoAbierta}
  <div class="hoja-fondo" role="presentation" onclick={() => (fde.hojaNuevoAbierta = false)}></div>
  <div class="hoja-panel" role="dialog" aria-modal="true" aria-labelledby="hoja-fde-titulo">
    <div class="asa" aria-hidden="true"></div>
    <div class="hoja-cab">
      <div>
        <span class="mono">Se guardará en Supabase</span>
        <h2 id="hoja-fde-titulo">Nuevo trabajo</h2>
      </div>
      <button
        type="button"
        class="btn-x"
        aria-label="Cerrar hoja"
        onclick={() => (fde.hojaNuevoAbierta = false)}
      >
        <Icono nombre="cerrar" />
      </button>
    </div>

    <form class="form" onsubmit={enviar}>
      <label class="campo">
        <span>Cliente</span>
        <input type="text" placeholder="Ej. Panadería El Trigo" bind:value={cliente} required />
      </label>

      <label class="campo">
        <span>Nombre del trabajo <small>(opcional)</small></span>
        <input type="text" placeholder="Ej. Control de pedidos diarios" bind:value={nombre} />
      </label>

      <button type="submit" class="movil-cta" disabled={guardando || !enLinea}>
        {guardando ? 'Creando…' : 'Crear trabajo'}
      </button>
    </form>
  </div>
{/if}

<style>
  .hoja-fondo {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: color-mix(in srgb, var(--txt) 45%, transparent);
  }
  .hoja-panel {
    position: fixed;
    left: 50%;
    bottom: 0;
    transform: translateX(-50%);
    z-index: 41;
    width: min(480px, 100%);
    background: var(--m-caja, var(--panel));
    color: var(--m-texto, var(--txt));
    border-radius: 24px 24px 0 0;
    padding: 12px 18px calc(24px + env(safe-area-inset-bottom));
    box-shadow: var(--sombra-panel);
  }
  .asa { width: 40px; height: 4px; border-radius: 99px; background: var(--linea2); margin: 0 auto 12px; }
  .hoja-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; margin-bottom: 12px; }
  .hoja-cab h2 { font-size: 1.1875rem; margin: 2px 0 0; }
  .btn-x {
    width: 44px; height: 44px; border-radius: 12px;
    background: var(--m-elevado, var(--panel-2)); color: var(--m-texto, var(--txt2)); display: grid; place-items: center;
  }
  .form { display: grid; gap: 12px; }
  .campo { display: grid; gap: 5px; font-size: 0.84375rem; font-weight: 600; }
  .campo small { font-weight: 400; color: var(--txt3); }
  .campo input {
    min-height: 44px;
    padding: 0 13px;
    border-radius: 12px;
    border: 1px solid var(--linea2);
    background: var(--panel-2);
    color: var(--txt);
    font-weight: 400;
  }
</style>
