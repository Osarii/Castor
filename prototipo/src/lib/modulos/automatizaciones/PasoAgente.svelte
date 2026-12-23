<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import type { Paso } from './motor/modelo';

  let { paso = $bindable(), indice, cuentas }: { paso: Paso; indice: number; cuentas: CuentaCodex[] } = $props();
  let eligiendo = $state(false);
  let error = $state('');
  const elegida = $derived(cuentas.find(c => c.elegida));

  async function elegirCarpeta() {
    error = '';
    eligiendo = true;
    try {
      const carpeta = await open({ directory: true, title: 'Elegir carpeta', defaultPath: paso.carpeta || undefined });
      if (typeof carpeta === 'string') paso.carpeta = carpeta;
    } catch (e) { error = String(e); }
    finally { eligiendo = false; }
  }
</script>

<label class="auto-campo">Cuenta de Codex
  <select bind:value={paso.cuenta}>
    <option value={null}>{elegida ? `Usar cuenta elegida · ${elegida.nombre}` : 'Usar cuenta predeterminada'}</option>
    {#if paso.cuenta && !cuentas.some(c => c.id === paso.cuenta)}
      <option value={paso.cuenta}>Cuenta guardada · {paso.cuenta}</option>
    {/if}
    {#each cuentas as cuenta (cuenta.id)}
      <option value={cuenta.id}>{cuenta.nombre}</option>
    {/each}
  </select>
</label>
<label class="auto-campo">Instrucción
  <textarea rows="3" bind:value={paso.instruccion}></textarea>
</label>
<div class="auto-controles">
  <button type="button" class="control-vista" disabled={eligiendo} onclick={elegirCarpeta}>Elegir carpeta</button>
  {#if paso.carpeta}<code class="seleccionable ruta">{paso.carpeta}</code>
  {:else}<small>Sin carpeta</small>{/if}
</div>
{#if error}<p class="auto-error seleccionable" role="alert">{error}</p>{/if}
{#if indice > 0}<p class="auto-meta">Sin referencias, recibe el resultado del paso anterior.</p>{/if}
<p class="auto-meta seleccionable">Referencias: {'{{pasos.identificador.salida}}'}, {'{{pasos.identificador.salida.campo}}'}, {'{{disparador.archivos}}'} y {'{{fecha}}'}.</p>


<style>
  .ruta { min-width:0; flex:1 1 125px; overflow-wrap:anywhere; user-select:text; -webkit-user-select:text; }
</style>
