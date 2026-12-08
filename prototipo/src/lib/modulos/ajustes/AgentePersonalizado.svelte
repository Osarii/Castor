<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { relleno } from '$lib/ui/movimiento';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';

  let { alGuardar, cancelar, guardando = $bindable(false) }: { alGuardar: () => void; cancelar: () => void; guardando?: boolean } = $props();

  type Perfil = { ejecutable: string; argumentos: string[]; salida: string | null };
  let perfil = $state<Perfil | null>(null);
  let ejecutable = $state('');
  let argumentos = $state('');
  let salida = $state('');
  let automatico = $state(false);
  let error = $state('');
  let cargando = $state(true);

  async function cargar() {
    try {
      perfil = await invoke<Perfil | null>('agente_personalizado_leer');
      ejecutable = perfil?.ejecutable ?? '';
      argumentos = perfil?.argumentos.join('\n') ?? '';
      salida = perfil?.salida ?? '';
      automatico = perfil?.salida != null;
    } catch (e) { error = String(e); }
    finally { cargando = false; }
  }
  $effect(() => { void cargar(); });

  async function elegir() {
    try {
      const ruta = await open({ title: 'Elige un ejecutable' });
      if (typeof ruta === 'string') ejecutable = ruta;
    } catch (e) { error = String(e); }
  }

  async function guardar() {
    if (guardando || cargando) return;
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

<form onsubmit={e => { e.preventDefault(); void guardar(); }}>
    {#if cargando}<p role="status">Leyendo el perfil…</p>{/if}
    <label>Ejecutable <input class="control-vista" bind:value={ejecutable} disabled={cargando || guardando} required autocomplete="off" /></label>
    <button type="button" class="control-vista" onclick={elegir} disabled={cargando || guardando}>Elegir…</button>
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
      <button class="control-vista primaria-vista" use:relleno disabled={cargando || guardando}>{guardando ? 'Guardando…' : 'Guardar agente'}</button>
      <button type="button" class="control-vista" disabled={guardando} onclick={cancelar}>Cancelar</button>
      {#if perfil && perfil.salida === null}<button type="button" class="control-vista"
        onclick={e => abrirTerminalHumana(e, { proveedor: 'personalizado' })}>Abrir terminal</button>{/if}
    </div>
    {#if error}<p role="alert" class="seleccionable">{error}</p>{/if}
</form>

<style>
  form { display:grid; align-items:start; gap:8px; padding:8px 0; max-width:42rem; }
  label { display:grid; gap:4px; font-size:.8125rem; }
  p { margin:0; color:var(--txt2); font-size:.8125rem; }
  form > button { justify-self:start; }
</style>
