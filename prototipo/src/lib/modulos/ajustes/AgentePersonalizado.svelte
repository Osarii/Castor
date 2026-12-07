<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { plegable } from '$lib/ui/transicion';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';

  let { alGuardar }: { alGuardar: () => void } = $props();

  type Perfil = { ejecutable: string; argumentos: string[]; salida: string | null };
  let perfil = $state<Perfil | null>(null);
  let ejecutable = $state('');
  let argumentos = $state('');
  let salida = $state('');
  let automatico = $state(false);
  let error = $state('');
  let guardando = $state(false);

  async function cargar() {
    try {
      perfil = await invoke<Perfil | null>('agente_personalizado_leer');
      ejecutable = perfil?.ejecutable ?? '';
      argumentos = perfil?.argumentos.join('\n') ?? '';
      salida = perfil?.salida ?? '';
      automatico = perfil?.salida != null;
    } catch (e) { error = String(e); }
  }
  $effect(() => { void cargar(); });

  async function elegir() {
    try {
      const ruta = await open({ title: 'Elige un ejecutable' });
      if (typeof ruta === 'string') ejecutable = ruta;
    } catch (e) { error = String(e); }
  }

  async function guardar() {
    guardando = true; error = '';
    const nuevo = { ejecutable: ejecutable.trim(), argumentos: argumentos ? argumentos.split('\n') : [], salida: automatico ? salida.trim() : null };
    try {
      await invoke('agente_personalizado_guardar', { perfil: nuevo });
      perfil = nuevo;
      alGuardar();
    } catch (e) { error = String(e); }
    finally { guardando = false; }
  }
</script>

<details use:plegable>
  <summary>Agente personalizado</summary>
  <form onsubmit={e => { e.preventDefault(); void guardar(); }}>
    <label>Ejecutable <input class="control-vista" bind:value={ejecutable} required autocomplete="off" /></label>
    <button type="button" class="control-vista" onclick={elegir}>Elegir…</button>
    <label>Un argumento por línea
      <textarea bind:value={argumentos} rows="3" aria-describedby="perfil-ayuda"></textarea>
    </label>
    <p id="perfil-ayuda">Usa {'{prompt}'} para el pedido y {'{cwd}'} para la carpeta de trabajo.</p>
    <label>Modo <select class="control-vista" bind:value={automatico}>
      <option value={false}>Terminal interactiva</option><option value={true}>Sin interacción</option>
    </select></label>
    {#if automatico}<label>Ruta JSON de la respuesta
      <input class="control-vista" bind:value={salida} placeholder="Vacío para usar toda la salida estándar" autocomplete="off" />
    </label>{/if}
    <div>
      <button class="control-vista" disabled={guardando}>Guardar agente</button>
      {#if perfil && perfil.salida === null}<button type="button" class="control-vista"
        onclick={e => abrirTerminalHumana(e, { proveedor: 'personalizado' })}>Abrir terminal</button>{/if}
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
  </form>
</details>

<style>
  details { margin-top:10px; }
  form { display:grid; align-items:start; gap:8px; padding:8px 0; max-width:42rem; }
  label { display:grid; gap:4px; font-size:.8125rem; }
  p { margin:0; color:var(--txt2); font-size:.8125rem; }
  form > button { justify-self:start; }
</style>
