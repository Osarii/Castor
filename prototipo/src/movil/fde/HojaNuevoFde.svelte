<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import { crearTrabajoDesdeHojaFde, fde } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let { oncreado, oncerrar }: { oncreado: () => void; oncerrar: () => void } = $props();

  let cliente = $state('');
  let nombre = $state('');
  let guardando = $state(false);
  let primerCampo = $state<HTMLInputElement>();
  let panel = $state<HTMLDivElement>();
  const enLinea = $derived(estaEnLinea());

  function cerrar() { if (!guardando) oncerrar(); }

  $effect(() => {
    if (!fde.hojaNuevoAbierta) return;
    fde.error = null;
    const anterior = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    queueMicrotask(() => primerCampo?.focus());
    return () => anterior?.focus();
  });

  function tecla(e: KeyboardEvent) {
    if (!fde.hojaNuevoAbierta) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      cerrar();
    } else if (e.key === 'Tab' && panel) {
      const botones = [...panel.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled)')];
      const primero = botones[0];
      const ultimo = botones.at(-1);
      if (e.shiftKey && document.activeElement === primero) {
        e.preventDefault(); ultimo?.focus();
      } else if (!e.shiftKey && document.activeElement === ultimo) {
        e.preventDefault(); primero?.focus();
      }
    }
  }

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

<svelte:window onkeydown={tecla} />

{#if fde.hojaNuevoAbierta}
  <div transition:suave|global class="hoja-fondo" role="presentation" onclick={cerrar}></div>
  <div bind:this={panel} class="hoja-panel" transition:suave|global role="dialog" aria-modal="true" aria-labelledby="hoja-fde-titulo">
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
        onclick={cerrar}
      >
        <Icono nombre="cerrar" />
      </button>
    </div>

    <form class="form" onsubmit={enviar}>
      <label class="campo">
        <span>Cliente</span>
        <input bind:this={primerCampo} type="text" autocomplete="organization" placeholder="Ej. Panadería El Trigo" bind:value={cliente} required />
      </label>

      <label class="campo">
        <span>Nombre del trabajo <small>(opcional)</small></span>
        <input type="text" placeholder="Ej. Control de pedidos diarios" bind:value={nombre} />
      </label>

      {#if fde.error}<p class="hoja-error" role="alert">{fde.error}</p>{/if}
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
    background: rgba(0, 0, 0, 0.45);
  }
  .hoja-panel {
    position: fixed;
    left: 50%;
    bottom: var(--movil-teclado-inset, 0px);
    transform: translateX(-50%);
    z-index: 41;
    width: min(480px, 100%);
    background: var(--panel);
    border-radius: 24px 24px 0 0;
    padding: 12px calc(18px + env(safe-area-inset-right)) calc(24px + env(safe-area-inset-bottom)) calc(18px + env(safe-area-inset-left));
    max-height: min(calc(var(--movil-alto-visible, 100dvh) - 12px), calc(100dvh - env(safe-area-inset-top)));
    overflow-y: auto;
    box-shadow: var(--sombra-panel);
  }
  .asa { width: 40px; height: 4px; border-radius: 99px; background: var(--linea2); margin: 0 auto 12px; }
  .hoja-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; margin-bottom: 12px; }
  .hoja-cab h2 { font-size: 1.1875rem; margin: 2px 0 0; }
  .btn-x {
    width: 44px; height: 44px; border-radius: 12px;
    background: var(--panel-2); color: var(--txt2); display: grid; place-items: center;
  }
  .form { display: grid; gap: 12px; }
  .hoja-error { margin: 0; color: var(--atn); font-size: 0.8125rem; }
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
