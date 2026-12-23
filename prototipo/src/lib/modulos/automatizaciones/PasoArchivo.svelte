<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import type { Paso } from './motor/modelo';
  let { paso = $bindable() }: { paso: Paso } = $props();
  let error = $state('');
  let eligiendo = $state(false);
  async function elegir() {
    eligiendo = true;
    error = '';
    try {
      const carpeta = await open({ directory: true, title: 'Elegir carpeta', defaultPath: paso.carpeta || undefined });
      if (typeof carpeta === 'string') paso.carpeta = carpeta;
    } catch (e) { error = String(e); }
    finally { eligiendo = false; }
  }
</script>
<div class="auto-controles">
  <button type="button" class="control-vista" disabled={eligiendo} onclick={elegir}>Elegir carpeta</button>
  <span class="seleccionable ruta">{paso.carpeta || 'Sin carpeta'}</span>
</div>
{#if error}<p role="alert" class="auto-error">{error}</p>{/if}
<label class="auto-campo">Nombre del archivo<input bind:value={paso.nombre} /></label>
<label class="auto-campo">Contenido<textarea rows="5" bind:value={paso.contenido}></textarea></label>
<label><input type="checkbox" bind:checked={paso.reemplazar} /> Permitir reemplazar un archivo existente</label>
<p class="auto-meta">La corrida espera tu aprobación antes de escribir.</p>
<style>
  .ruta { overflow-wrap:anywhere; min-width:0; }
</style>
