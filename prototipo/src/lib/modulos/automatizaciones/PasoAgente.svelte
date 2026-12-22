<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import PruebaPaso from './PruebaPaso.svelte';
  import type { EntradaAutomatizacion, Paso } from './motor/modelo';

  let { paso = $bindable(), indice, total, cuentas, ocupado, mover, quitar, automatizacion }: {
    automatizacion: EntradaAutomatizacion; paso: Paso; indice: number; total: number; cuentas: CuentaCodex[]; ocupado: boolean;
    mover: (desde: number, hasta: number) => void; quitar: () => void;
  } = $props();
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

<section class="auto-paso" aria-label={`Paso ${indice + 1}: Codex`}>
  <div class="auto-controles">
    <h4>Paso {indice + 1} · Codex</h4>
    <span class="auto-relleno"></span>
    <button type="button" class="control-vista" aria-label={`Subir paso ${indice + 1}`} disabled={ocupado || indice === 0} onclick={() => mover(indice, indice - 1)}>Subir</button>
    <button type="button" class="control-vista" aria-label={`Bajar paso ${indice + 1}`} disabled={ocupado || indice === total - 1} onclick={() => mover(indice, indice + 1)}>Bajar</button>
    <button type="button" class="control-vista" aria-label={`Quitar paso ${indice + 1}`} disabled={ocupado || total === 1} onclick={quitar}>Quitar</button>
  </div>
  <label class="auto-campo">Nombre del paso (opcional)<input bind:value={paso.nombre} maxlength="120" /></label>
  <p class="auto-meta seleccionable">Identificador: {paso.id || `paso_${indice + 1}`}</p>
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
  <PruebaPaso {automatizacion} pasoId={paso.id || `paso_${indice + 1}`} {ocupado} />
</section>

<style>
  h4 { margin:0; font-size:13px; }
  .ruta { min-width:0; flex:1 1 125px; overflow-wrap:anywhere; user-select:text; -webkit-user-select:text; }
</style>
