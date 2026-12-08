<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { tick } from 'svelte';
  import { relleno } from '$lib/ui/movimiento';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';

  const nombres = {
    anthropic: 'Anthropic / Claude', openai: 'OpenAI / Codex',
    deepseek: 'DeepSeek', google: 'Google / Gemini', openrouter: 'OpenRouter',
  };
  const estados = { valida: 'Válida', invalida: 'Inválida', sin_probar: 'Sin probar' };
  type Proveedor = keyof typeof nombres;
  type Fila = {
    proveedor: Proveedor; ultimos: string; estado: keyof typeof estados;
    modo: 'suscripcion' | 'api_key' | 'automatico';
  };
  type Prueba = { fila: Fila; error?: string };
  let filas = $state<Fila[]>([]);
  let proveedor = $state<Proveedor>('anthropic');
  let llave = $state('');
  let editar = $state(false);
  let reemplazo = $state(false);
  let confirmar = $state<Proveedor>();
  let ocupado = $state(false);
  let cargado = $state(false);
  let aviso = $state('');
  let error = $state('');
  let boton = $state<HTMLButtonElement>();
  let campo = $state<HTMLInputElement>();

  async function operar(accion: () => Promise<void>) {
    ocupado = true;
    error = ''; aviso = '';
    try { await accion(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }

  const cargar = () => operar(async () => {
    filas = await invoke<Fila[]>('api_keys_listar');
    cargado = true;
  });
  $effect(() => { void cargar(); });

  async function abrir(p?: Proveedor) {
    reemplazo = !!p;
    proveedor = p ?? (Object.keys(nombres) as Proveedor[]).find(id => !filas.some(f => f.proveedor === id)) ?? 'anthropic';
    llave = ''; editar = true;
    await tick();
    campo?.focus();
  }

  async function cerrar() {
    editar = false; llave = '';
    await tick();
    boton?.focus();
  }

  function actualizar(fila: Fila) {
    filas = [...filas.filter(f => f.proveedor !== fila.proveedor), fila];
  }

  function probar(p: Proveedor) {
    return operar(async () => {
      const r = await invoke<Prueba>('api_key_probar', { proveedor: p });
      actualizar(r.fila);
      error = r.error ?? '';
      if (!error) aviso = `API key de ${nombres[p]} válida.`;
    });
  }

  function guardar() {
    return operar(async () => {
      const r = await invoke<Prueba>('api_key_guardar', { proveedor, llave });
      actualizar(r.fila);
      await cerrar();
      error = r.error ?? '';
      if (!error) aviso = 'API key guardada y válida.';
    });
  }

  function eliminar(p: Proveedor) {
    return operar(async () => {
      await invoke('api_key_eliminar', { proveedor: p });
      filas = filas.filter(f => f.proveedor !== p);
      confirmar = undefined;
      aviso = 'API key eliminada.';
      boton?.focus();
    });
  }
</script>

<Tarjeta>
  <div class="acciones">
    <button bind:this={boton} type="button" class="control-vista primaria-vista" use:relleno onclick={() => abrir()} disabled={ocupado || !cargado || editar || filas.length === 5}>Agregar API key</button>
  </div>
  {#if editar}
    <form class="fila-editor" onsubmit={e => { e.preventDefault(); void guardar(); }}
      >
      <label>Proveedor<select class="control-vista" bind:value={proveedor} disabled={ocupado || reemplazo}>
        {#each Object.entries(nombres) as [id, nombre] (id)}
          {#if reemplazo ? id === proveedor : !filas.some(f => f.proveedor === id)}<option value={id}>{nombre}</option>{/if}
        {/each}
      </select></label>
      <label>API key<input bind:this={campo} class="control-vista" type="password" onkeydown={e => { if (e.key === 'Escape' && !ocupado) { e.stopPropagation(); void cerrar(); } }} bind:value={llave} autocomplete="off" spellcheck={false} required disabled={ocupado} /></label>
      <button type="submit" class="control-vista" disabled={ocupado || !llave.trim()}>Guardar y probar</button>
      <button type="button" class="control-vista" onclick={cerrar} disabled={ocupado}>Cancelar</button>
    </form>
  {/if}
  {#if !cargado && ocupado}<p role="status">Consultando el llavero…</p>{/if}
  {#if cargado && !filas.length && !editar}<p>Las API keys son opcionales y se guardan en el llavero del sistema.</p>{/if}
  {#each filas as fila (fila.proveedor)}
    <div class="fila">
      <div><strong>{nombres[fila.proveedor]}</strong><div class="dato">•••• {fila.ultimos} · {estados[fila.estado]}</div></div>
        <select class="control-vista" aria-label={`Autenticación de ${nombres[fila.proveedor]}`} value={fila.modo} disabled={ocupado}
          onchange={e => { const modo = e.currentTarget.value; void operar(async () => {
            actualizar(await invoke<Fila>('api_key_modo', { proveedor: fila.proveedor, modo }));
          }); }}>
          {#if fila.proveedor === 'anthropic' || fila.proveedor === 'openai'}<option value="suscripcion">Suscripción</option>
          {:else}<option value="suscripcion">Desactivada</option>{/if}
          <option value="api_key">API key</option>
          {#if fila.proveedor === 'anthropic' || fila.proveedor === 'openai'}<option value="automatico">Automático</option>{/if}
        </select>
      <div class="acciones">
        {#if confirmar === fila.proveedor}
          <button type="button" class="control-vista" onclick={() => eliminar(fila.proveedor)} disabled={ocupado}>Confirmar eliminación</button>
          <button type="button" class="control-vista" onclick={() => { confirmar = undefined; }} disabled={ocupado}>Cancelar</button>
        {:else}
          <button type="button" class="control-vista" onclick={() => probar(fila.proveedor)} disabled={ocupado || editar}>Probar</button>
          <button type="button" class="control-vista" onclick={() => abrir(fila.proveedor)} disabled={ocupado || editar}>Reemplazar</button>
          <button type="button" class="control-vista" onclick={() => { confirmar = fila.proveedor; }} disabled={ocupado || editar}>Eliminar</button>
        {/if}
      </div>
    </div>
  {/each}
  {#if ocupado && cargado}<p role="status">Procesando la solicitud…</p>{/if}
  {#if aviso}<p role="status">{aviso}</p>{/if}
  {#if error}<p role="alert">{error} {#if !cargado}<button class="control-vista" onclick={cargar}>Reintentar</button>{/if}</p>{/if}
</Tarjeta>

<style>
  .fila, .fila-editor { display:flex; align-items:center; flex-wrap:wrap; gap:8px; padding:8px 0; border-top:1px solid var(--linea); }
  .fila > :first-child { flex:1; min-width:135px; }
  .acciones { display:flex; flex-wrap:wrap; gap:5px; }
  .fila-editor { align-items:end; }
  .fila-editor label { display:grid; gap:4px; }
  .dato, p { color:var(--txt2); font-size:.8125rem; }
  [role=alert] { color:var(--rojo); overflow-wrap:anywhere; }
</style>
