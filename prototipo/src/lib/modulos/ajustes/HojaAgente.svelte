<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { aparecer, relleno } from '$lib/ui/movimiento';
  import { modalNativo } from '$lib/ui/transicion';
  import AgentePersonalizado from './AgentePersonalizado.svelte';
  import type { LlaveAgente } from '$lib/servicios/registroAgentes';

  let { titulo, proveedor, cerrar, alGuardar }: {
    titulo: string; proveedor?: string; cerrar: () => void; alGuardar: () => void;
  } = $props();
  let llave = $state(''), error = $state(''), guardando = $state(false);
  async function guardar() {
    if (guardando || !llave.trim()) return;
    guardando = true; error = '';
    try {
      const resultado = await invoke<{ fila: LlaveAgente; error?: string }>('api_key_guardar', { proveedor, llave });
      llave = '';
      if (resultado.fila.estado !== 'valida') {
        error = resultado.error || 'No se pudo validar la llave.';
        return;
      }
      await invoke('api_key_modo', { proveedor, modo: 'api_key' });
      alGuardar();
    } catch (e) { error = String(e); }
    finally { guardando = false; }
  }
</script>

<dialog class="vista-escritorio" aria-labelledby="titulo-hoja-agente" use:modalNativo use:aparecer
  oncancel={e => { e.preventDefault(); if (!guardando) cerrar(); }}>
  <h2 id="titulo-hoja-agente">{titulo}</h2>
  {#if proveedor}
    <form onsubmit={e => { e.preventDefault(); void guardar(); }}>
      <label>Llave de API<input class="control-vista" type="password" bind:value={llave} required autocomplete="off" disabled={guardando} /></label>
      <p>Quimera guarda la llave en el llavero y la activa si el proveedor la valida.</p>
      {#if error}<p class="seleccionable error" role="alert">{error}</p>{/if}
      <div class="acciones">
        <button type="button" class="control-vista" onclick={cerrar} disabled={guardando}>Cancelar</button>
        <button class="control-vista primaria-vista" use:relleno disabled={guardando || !llave.trim()}>{guardando ? 'Comprobando…' : 'Guardar y activar'}</button>
      </div>
    </form>
  {:else}
    <AgentePersonalizado {alGuardar} cancelar={cerrar} bind:guardando />
  {/if}
</dialog>

<style>
  dialog { width:min(460px,calc(100% - 24px)); max-height:calc(100% - 48px); margin:50px auto auto;
    padding:16px; border:1px solid var(--linea2); border-radius:0 0 var(--r-sm) var(--r-sm); background:var(--panel); }
  h2 { font-size:16px; margin:0 0 10px; }
  form, label { display:grid; gap:6px; }
  label, p { font-size:var(--f-base); margin:0; }
  .acciones { display:flex; justify-content:flex-end; gap:6px; margin-top:8px; }
  .error { color:var(--rojo); }
</style>
