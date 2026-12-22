<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { aparecer } from '$lib/ui/movimiento';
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

<dialog aria-labelledby="titulo-hoja-agente" use:modalNativo use:aparecer
  oncancel={e => { e.preventDefault(); if (!guardando) cerrar(); }}>
  <h2 id="titulo-hoja-agente">{titulo}</h2>
  {#if proveedor}
    <form onsubmit={e => { e.preventDefault(); void guardar(); }}>
      <label>Llave de API<input type="password" bind:value={llave} required autocomplete="off" disabled={guardando} /></label>
      <p>Quimera guarda la llave en el llavero y la activa si el proveedor la valida.</p>
      {#if error}<p class="seleccionable error" role="alert">{error}</p>{/if}
      <div class="acciones">
        <BotonPagina variante="suave" onclick={cerrar} disabled={guardando}>Cancelar</BotonPagina>
        <BotonPagina type="submit" ocupado={guardando} textoOcupado="Comprobando…" disabled={!llave.trim()}>Guardar y activar</BotonPagina>
      </div>
    </form>
  {:else}
    <AgentePersonalizado {alGuardar} cancelar={cerrar} bind:guardando />
  {/if}
</dialog>

<style>
  dialog { box-sizing:border-box; width:min(540px, calc(100% - 32px)); max-height:calc(100% - 48px); margin:24px auto auto;
    padding:clamp(18px, 4vw, 32px); border:0; border-radius:0 0 16px 16px; background:var(--hoy-fondo); color:var(--txt); overflow:auto; }
  h2 { font:700 clamp(28px, 4vw, 38px)/1.05 var(--titulo); color:var(--hoy-titulo); margin:0 0 22px; overflow-wrap:anywhere; }
  form, label { display:grid; gap:8px; }
  label, p { font:15px/1.4 var(--sans); margin:0; overflow-wrap:anywhere; }
  input { padding:9px 12px; border:0; border-radius:9px; background:var(--hoy-suave); }
  input:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  p { color:var(--txt2); }
  .acciones { display:flex; flex-wrap:wrap; justify-content:flex-end; gap:8px; margin-top:12px; }
  .error { color:var(--hoy-rojo-texto); }
</style>
