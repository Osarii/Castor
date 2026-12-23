<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { tick } from 'svelte';
  import { cargarTareas, tareasUI, tareasVisibles } from '$lib/estado';
  import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';
  import Veredicto from './Veredicto.svelte';

  let { proyectoId, controles }: { proyectoId: string; controles?: Snippet } = $props();
  const tareas = $derived(tareasVisibles().filter(t => t.proyecto.id === proyectoId));
  const fases = $derived(tareas.flatMap(({ objetivo }) =>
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

{#snippet metricas()}
  {#if tareasUI.cargado}
    <p class="resumen-callado">
      {fases.length} {fases.length === 1 ? 'fase por integrar' : 'fases por integrar'} · {new Set(fases.map(f => f.objetivo)).size} tareas con pendientes · {tareas.length} tareas del proyecto
    </p>
  {/if}
{/snippet}

{#snippet ayuda()}
  <p class="nota-pie">El veredicto cubre las comprobaciones habilitadas para el commit candidato y la rama de destino. No vuelve a ejecutar pruebas ni arranca la app.</p>
{/snippet}

{#snippet foco()}
  <FocoPagina tamano="compacto" titulo="Integración de fases" detalle="Revisá las comprobaciones de una fase antes de integrarla.">
    {#snippet acciones()}
      {#if controles}{@render controles()}{/if}
      {#if elegida}
        <button bind:this={boton} type="button" class="boton-revisar" disabled={ocupado} onclick={() => { revision = elegida; mensaje = ''; }}>
          Revisar integración
        </button>
      {/if}
    {/snippet}
  </FocoPagina>
{/snippet}

<div tabindex="-1" bind:this={contenido}>
  {#if revision}
    <Veredicto objetivo={revision.objetivo} tarea={revision.fase} {ocupado} {controles} {metricas} {ayuda}
      ejecutarAccion={(fn, exito) => void ejecutar(fn, exito)} cerrar={() => void cerrar()} />
  {:else}
    <PaginaQuimera etiqueta="Integración de fases" {foco}>
      {@render metricas()}
      {#if mensaje}<p class="aviso-estado" role="status">{mensaje}</p>{/if}
      <SeccionPagina titulo="Fases por integrar">
        {#if elegida}
          <label class="campo-select">
            <span>Fase por integrar</span>
            <select disabled={ocupado} value={clave(elegida)} onchange={e => seleccion = e.currentTarget.value}>
              {#each fases as f (clave(f))}<option value={clave(f)}>{f.titulo}</option>{/each}
            </select>
          </label>
        {:else if tareasUI.error}
          <VacioPagina frase="No se pudo actualizar el estado de las tareas">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => void cargarTareas(true)}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if tareasUI.cargando}
          <CargaEscritorio mensaje="Cargando fases…" />
        {:else}
          <VacioPagina frase="El proyecto no tiene fases pendientes de integración">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => void cargarTareas(true)}>Actualizar fases</BotonPagina>{/snippet}
          </VacioPagina>
        {/if}
      </SeccionPagina>
      {@render ayuda()}
    </PaginaQuimera>
  {/if}
</div>

<style>
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .aviso-estado { margin: 0; color: var(--hoy-verde); font-size: 15px; font-weight: 500; }
  .campo-select { display: grid; gap: 6px; max-width: 36rem; color: var(--txt2); font-size: 14px; }
  .boton-revisar {
    min-height: 34px;
    padding: 7px 15px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-lleno);
    color: var(--hoy-sobre-lleno);
    font: 600 14px var(--sans);
  }
  .boton-revisar:hover:not(:disabled) { background: var(--hoy-lleno-hover); }
  .nota-pie { margin: 8px 0 0; max-width: 65ch; color: var(--txt3); font-size: 13px; }
</style>
