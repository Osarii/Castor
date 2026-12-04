<script lang="ts">
  import { tick } from 'svelte';
  import { cargarTareas, tareasUI, tareasVisibles } from '$lib/estado';
  import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Veredicto from './Veredicto.svelte';

  let { proyectoId }: { proyectoId: string } = $props();
  const fases = $derived(tareasVisibles().filter(t => t.proyecto.id === proyectoId).flatMap(({ objetivo }) =>
    objetivo.tareas.flatMap((fase, i) => puedeIntegrarFase(fase)
      ? [{ objetivo: objetivo.id, fase: fase.id, titulo: `${objetivo.titulo} · Fase ${i + 1}` }]
      : [])));
  let seleccion = $state('');
  let revision = $state<typeof fases[number]>();
  let boton = $state<HTMLButtonElement>();
  let contenido: HTMLDivElement;
  let ocupado = $state(false);
  let mensaje = $state('');
  const elegida = $derived(fases.find(f => clave(f) === seleccion) ?? fases[0]);

  function clave(f: typeof fases[number]) { return JSON.stringify([f.objetivo, f.fase]); }
  async function cerrar() {
    revision = undefined;
    await tick();
    if (boton && !boton.disabled) boton.focus();
    else contenido?.focus();
  }
  async function ejecutar(fn: () => Promise<unknown>, exito?: string) {
    if (ocupado) return;
    ocupado = true;
    try {
      await fn();
      mensaje = exito ?? '';
    } catch {
      // Veredicto muestra el error junto a la revisión.
    } finally {
      await cargarTareas(true);
      ocupado = false;
    }
  }
</script>

<div class="revision-fases" tabindex="-1" bind:this={contenido}>
  {#if mensaje}<p role="status">{mensaje}</p>{/if}
  {#if revision}
    <Veredicto objetivo={revision.objetivo} tarea={revision.fase} {ocupado} ejecutarAccion={(fn, exito) => void ejecutar(fn, exito)} cerrar={() => void cerrar()} />
  {:else if elegida}
    <div class="selector-fase">
      <label>Fase por integrar
        <select disabled={ocupado} value={clave(elegida)} onchange={e => seleccion = e.currentTarget.value}>
        {#each fases as f (clave(f))}<option value={clave(f)}>{f.titulo}</option>{/each}
        </select>
      </label>
      <button bind:this={boton} class="b primaria-vista" disabled={ocupado} onclick={() => { revision = elegida; mensaje = ''; }}>Revisar integración</button>
    </div>
  {:else if tareasUI.error}
    <EstadoVacio tipo="error" titulo="No se pudo actualizar el estado de las tareas.">
      <button class="b" onclick={() => void cargarTareas(true)}>Reintentar</button>
    </EstadoVacio>
  {:else if tareasUI.cargando}
    <EstadoVacio tipo="cargando" titulo="Cargando fases…" />
  {:else}
    <EstadoVacio icono="check" titulo="No hay fases pendientes de integración" />
  {/if}
</div>

<style>
  .revision-fases { display:grid; gap:6px; }
  .selector-fase { display:flex; flex-wrap:wrap; align-items:end; gap:8px; }
  label { flex:1 1 12rem; max-width:30rem; }
</style>
