<script lang="ts">
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { cargarDatosFde, desvincularDispositivoFde, fde } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';
  import YoFdeMovil from './YoFdeMovil.svelte';

  let desvinculando = $state<string | null>(null);
  const enLinea = $derived(estaEnLinea());

  async function actualizar() {
    if (sesion.perfil?.id && enLinea) await cargarDatosFde(sesion.perfil.id);
  }

  async function desvincular(id: string, nombre: string) {
    if (!enLinea || desvinculando || !confirm(`¿Desvincular ${nombre} de tu cuenta?`)) return;
    desvinculando = id;
    await desvincularDispositivoFde(id);
    desvinculando = null;
  }
</script>

<div class="computadoras">
  <header>
    <h1>Dispositivos</h1>
    <p>Iniciá sesión en Castor con la misma cuenta para vincular un dispositivo.</p>
  </header>

  <section class="lista" aria-label="Dispositivos vinculados">
    {#if fde.cargando && fde.dispositivos.length === 0}
      <p class="vacio">Cargando dispositivos…</p>
    {:else if fde.dispositivos.length === 0}
      <p class="vacio">Todavía no hay dispositivos vinculados a tu cuenta.</p>
    {:else}
      {#each fde.dispositivos as dispositivo (dispositivo.id)}
        <div class="fila">
          <span class="icono"><Icono nombre="monitor" /></span>
          <span class="datos">
            <strong>{dispositivo.nombre}</strong>
            <small>Vinculada el {new Date(dispositivo.vinculado).toLocaleDateString('es')}</small>
          </span>
          <button
            type="button"
            class="desvincular"
            disabled={!enLinea || desvinculando !== null}
            aria-label={`Desvincular ${dispositivo.nombre}`}
            onclick={() => void desvincular(dispositivo.id, dispositivo.nombre)}
          >{desvinculando === dispositivo.id ? 'Desvinculando…' : 'Desvincular'}</button>
        </div>
      {/each}
    {/if}
  </section>

  <button type="button" class="actualizar" disabled={!enLinea || fde.cargando} onclick={() => void actualizar()}>
    {fde.cargando ? 'Actualizando…' : 'Actualizar dispositivos'}
  </button>
  <YoFdeMovil />
</div>

<style>
  .computadoras { display: grid; gap: 16px; color: var(--m-texto, var(--txt)); }
  h1 { margin: 0 0 6px; font-size: 26px; letter-spacing: -.02em; }
  p { margin: 0; color: var(--m-suave, var(--txt2)); font-size: 13px; line-height: 1.45; }
  .lista { background: var(--m-caja, var(--panel)); border-radius: 18px; overflow: hidden; }
  .fila { display: flex; align-items: center; gap: 12px; padding: 13px 14px; border-top: 1px solid var(--m-linea, var(--linea)); }
  .fila:first-child { border-top: 0; }
  .icono { width: 38px; height: 38px; flex: none; display: grid; place-items: center; border-radius: 11px; background: var(--m-elevado, var(--panel-2)); }
  .datos { display: grid; gap: 3px; flex: 1; min-width: 0; }
  strong { font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
  small { color: var(--m-suave, var(--txt2)); font-size: 12px; }
  .desvincular { min-height: 44px; padding: 0 8px; color: var(--m-suave, var(--txt2)); font-size: 12px; }
  .desvincular:disabled, .actualizar:disabled { opacity: .55; }
  .vacio { padding: 16px; }
  .actualizar { min-height: 48px; border-radius: 99px; background: var(--m-elevado, var(--panel-2)); color: var(--m-texto, var(--txt)); font-weight: 600; }
</style>
