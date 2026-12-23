<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy } from 'svelte';
  import DetalleArchivo from './DetalleArchivo.svelte';
  import { crearCliente } from './motor/servicio';
  import { nombresEstado, textoRuta, type ArchivoResuelto, type Corrida, type EntradaAutomatizacion } from './motor/modelo';
  let { automatizacion, pasoId, ocupado, usaCuota = true }: { automatizacion: EntradaAutomatizacion; pasoId: string; ocupado: boolean; usaCuota?: boolean } = $props();
  const cliente = crearCliente();
  let entrada = $state('');
  let corrida = $state<Corrida | null>(null);
  let iniciando = $state(false);
  let cancelando = $state(false);
  let error = $state('');
  let desescuchar: (() => void) | undefined;
  let destruido = false;
  const resultado = $derived(corrida?.pasos?.filter(p => p.id === pasoId).at(-1));
  function archivoResuelto(valor: unknown): valor is ArchivoResuelto {
    return !!valor && typeof valor === "object" && "destino" in valor && "contenido" in valor && "huella_anterior" in valor;
  }
  const activa = $derived(iniciando || corrida?.estado === 'corriendo');
  async function probar() {
    error = ''; iniciando = true;
    desescuchar?.();
    const recibidas = new Map<string, Corrida>();
    try {
      const quitar = await cliente.escuchar(({ corrida: c }) => {
        if (!c.prueba) return;
        if (corrida?.id === c.id) corrida = c;
        else if (iniciando) recibidas.set(c.id, c);
      });
      if (destruido) { quitar(); return; }
      desescuchar = quitar;
      const nueva = await cliente.probarPaso(automatizacion, pasoId, entrada);
      if (destruido) { await cliente.cancelar(nueva.id); return; }
      corrida = recibidas.get(nueva.id) ?? nueva;
    } catch (e) { error = String(e); }
    finally { iniciando = false; }
  }
  async function cancelar() {
    if (!corrida) return;
    cancelando = true;
    try { await cliente.cancelar(corrida.id); }
    catch (e) { error = String(e); }
    finally { cancelando = false; }
  }
  onDestroy(() => {
    destruido = true; desescuchar?.();
    if (corrida?.estado === 'corriendo') void cliente.cancelar(corrida.id).catch(() => {});
  });
</script>

<details use:plegable>
  <summary>Probar este paso</summary>
  <label class="auto-campo">Entrada de ejemplo<textarea rows="3" bind:value={entrada} disabled={activa}></textarea></label>
  <p class="auto-meta">{usaCuota ? "Usa cuota de Codex. " : ""}No se guarda en el historial ni cambia la próxima fecha.</p>
  <p class="auto-meta">El ejemplo reemplaza la salida de los pasos anteriores. Si escribís JSON, también sirve para los campos y los datos del disparador. Para pasos internos, incluí elemento e indice en el JSON.</p>
  <div class="auto-controles">
    <button type="button" class="control-vista" disabled={ocupado || activa} onclick={probar}>Probar paso</button>
    {#if corrida?.estado === 'corriendo'}<button type="button" class="control-vista" disabled={cancelando} onclick={cancelar}>{cancelando ? 'Cancelando…' : 'Cancelar prueba'}</button>{/if}
    {#if corrida}<span role="status">{nombresEstado[corrida.estado]}</span>{/if}
  </div>
  {#if resultado}
    <p>Entrada</p><pre class="seleccionable">{resultado.entrada}</pre>
    {#if archivoResuelto(resultado.salida_json)}
      <DetalleArchivo accion={resultado.salida_json} />
    {:else if resultado.salida}<p>Salida</p><pre class="seleccionable">{resultado.salida}</pre>{/if}
    {#if resultado.error}<p class="auto-error seleccionable" role="alert">{resultado.error}</p>{/if}
  {/if}
  {#if corrida?.pasos?.some(p => p.ruta)}
    <p>Recorrido</p>
    {#each corrida.pasos.filter(p => p.ruta) as p}
      <p class="auto-meta ruta">{textoRuta(p.ruta ?? '')} · {p.nombre || p.id} · {nombresEstado[p.estado]}{p.intento ? ` · Intento ${p.intento}` : ''}</p>
      {#if p.error}<p class="auto-error seleccionable">{p.error}</p>{/if}
    {/each}
  {/if}
  {#if corrida?.error}<p class="auto-error seleccionable" role="alert">{corrida.error}</p>{/if}
  {#if error}<p class="auto-error seleccionable" role="alert">{error}</p>{/if}
</details>
<style>
  details { margin-block:10px; }
  .ruta { overflow-wrap:anywhere; }
  pre { white-space:pre-wrap; overflow-wrap:anywhere; font-size:13px; }
</style>
