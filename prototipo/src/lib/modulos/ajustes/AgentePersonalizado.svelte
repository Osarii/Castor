<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
      const ruta = await open({ title: 'Elegí un ejecutable' });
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
    <label>Ejecutable <input bind:value={ejecutable} disabled={cargando || guardando} required autocomplete="off" /></label>
    <BotonPagina tamano="fila" variante="suave" onclick={elegir} disabled={cargando || guardando}>Elegir…</BotonPagina>
    <label>Un argumento por línea
      <textarea bind:value={argumentos} rows="3" aria-describedby="perfil-ayuda"></textarea>
    </label>
    <p id="perfil-ayuda">Usá {'{prompt}'} para el pedido y {'{cwd}'} para la carpeta de trabajo.</p>
    <label>Modo <select bind:value={automatico}>
      <option value={false}>Terminal interactiva</option><option value={true}>Sin interacción</option>
    </select></label>
    {#if automatico}<label>Ruta en la respuesta JSON
      <input bind:value={salida} placeholder="Toda la respuesta" autocomplete="off" />
    </label>{/if}
    <div class="acciones">
      <BotonPagina type="submit" disabled={cargando} ocupado={guardando} textoOcupado="Guardando…">Guardar agente</BotonPagina>
      <BotonPagina variante="suave" disabled={guardando} onclick={cancelar}>Cancelar</BotonPagina>
      {#if perfil && perfil.salida === null}<BotonPagina variante="discreto"
        onclick={e => abrirTerminalHumana(e, { proveedor: 'personalizado' })}>Abrir terminal</BotonPagina>{/if}
    </div>
    {#if error}<p role="alert" class="seleccionable">{error}</p>{/if}
</form>

<style>
  form { display:grid; justify-items:start; gap:10px; font:15px/1.4 var(--sans); }
  label { display:grid; width:100%; min-width:0; gap:4px; }
  :is(input, textarea, select) { box-sizing:border-box; width:100%; padding:8px 10px; border:0; border-radius:8px; background-color:var(--hoy-suave); }
  :is(input, textarea, select):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  textarea { resize:vertical; }
  p { margin:0; color:var(--txt2); overflow-wrap:anywhere; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
  .acciones { display:flex; flex-wrap:wrap; gap:8px; margin-top:10px; }
</style>
