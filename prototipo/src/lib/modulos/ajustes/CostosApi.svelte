<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { proyectos } from '$lib/estado';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { editarTope, type ConfigCostosApi, type TarifaApi } from './costosApiModelo';

  let cfg = $state<ConfigCostosApi>();
  let error = $state('');
  let guardando = $state(false);
  let aviso = $state('');
  let modelo = $state('');
  let fecha = $state('');
  let entrada = $state<number>();
  let salida = $state<number>();
  let lectura = $state<number>();
  let escritura = $state<number>();
  let proyecto = $state('');
  let tope = $state<number>();

  async function cargar() {
    error = '';
    try {
      cfg = await invoke<ConfigCostosApi>('api_costos_config');
    } catch (e) { error = String(e); }
  }
  $effect(() => { void cargar(); });

  async function guardar(configuracion: ConfigCostosApi) {
    guardando = true; error = ''; aviso = '';
    try {
      await invoke('api_costos_guardar', { configuracion });
      cfg = configuracion;
      aviso = 'Configuración de costos guardada.';
    } catch (e) { error = String(e); }
    finally { guardando = false; }
  }

  function editar(m: string, tarifa: TarifaApi) {
    modelo = m; fecha = tarifa.fecha;
    entrada = tarifa.entrada; salida = tarifa.salida;
    lectura = tarifa.cache_lectura ?? undefined; escritura = tarifa.cache_escritura ?? undefined;
  }

  function guardarTarifa() {
    if (!cfg || !modelo.trim() || !fecha || entrada == null || salida == null) return;
    const tarifa = { fecha, entrada, salida, cache_lectura: lectura ?? null, cache_escritura: escritura ?? null };
    void guardar({ ...cfg, tarifas: { ...cfg.tarifas, [modelo.trim()]: tarifa } });
  }

  function guardarTope() {
    if (!cfg || !proyecto) return;
    try { void guardar({ ...cfg, topes: editarTope(cfg.topes, proyecto, String(tope ?? '')) }); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
  }
</script>

<Tarjeta titulo="Costos de API por proyecto">
  {#if cfg}
    <details use:plegable>
      <summary>Tarifas por modelo</summary>
      <p>USD por millón de tokens. Ingresa el identificador exacto del modelo y la fecha de vigencia.</p>
      {#each Object.entries(cfg.tarifas) as [id, tarifa] (id)}
        <div class="fila"><strong>{id}</strong><span>{tarifa.fecha}</span><span>Entrada {tarifa.entrada} · Salida {tarifa.salida}</span>
          <button type="button" class="control-vista" onclick={() => editar(id, tarifa)} disabled={guardando}>Editar</button>
        </div>
      {/each}
      <form class="fila" onsubmit={e => { e.preventDefault(); guardarTarifa(); }}>
        <label>Modelo<input class="control-vista" bind:value={modelo} required autocomplete="off" /></label>
        <label>Vigencia<input class="control-vista" type="date" bind:value={fecha} required /></label>
        <label>Entrada<input class="control-vista" type="number" min="0" step="any" bind:value={entrada} required /></label>
        <label>Salida<input class="control-vista" type="number" min="0" step="any" bind:value={salida} required /></label>
        <label>Lectura de caché<input class="control-vista" type="number" min="0" step="any" bind:value={lectura} /></label>
        <label>Escritura de caché<input class="control-vista" type="number" min="0" step="any" bind:value={escritura} /></label>
        <button class="control-vista" disabled={guardando}>Guardar tarifa</button>
      </form>
    </details>
    <form class="fila" onsubmit={e => { e.preventDefault(); guardarTope(); }}>
      <label>Proyecto<select class="control-vista" bind:value={proyecto} required onchange={e => { tope = cfg?.topes[e.currentTarget.value]; }}>
        <option value="">Selecciona un proyecto</option>
        {#each proyectos.lista as p (p.id)}<option value={p.trabajo_id ?? p.id}>{p.nombre}</option>{/each}
      </select></label>
      <label>Tope en USD<input class="control-vista" type="number" min="0.000001" step="any" bind:value={tope} placeholder="Sin tope" /></label>
      <button class="control-vista" disabled={guardando || !proyecto}>Guardar tope</button>
    </form>
    <p>El tope se comprueba entre invocaciones. Si el costo de una llamada no se puede calcular, se detiene la corrida con tope activo.</p>
  {:else if !error}<p role="status">Leyendo tarifas y topes…</p>{/if}
  {#if aviso}<p role="status">{aviso}</p>{/if}
  {#if error}<p role="alert">{error} {#if !cfg}<button class="control-vista" onclick={cargar}>Reintentar</button>{/if}</p>{/if}
</Tarjeta>

<style>
  .fila { display:flex; flex-wrap:wrap; align-items:end; gap:8px; padding:7px 0; border-bottom:1px solid var(--linea); }
  label { display:grid; gap:4px; font-size:.8125rem; }
  input[type=number] { width:9rem; }
  p, summary { font-size:.8125rem; color:var(--txt2); }
</style>
