<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { tick } from 'svelte';
  import { cargarTareas, tareasUI, tareasVisibles } from '$lib/estado';
  import { puedeIntegrarFase } from '$lib/modulos/persistente/faseModelo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
  <TarjetaMetrica etiqueta="Fases por integrar" valor={tareasUI.cargado ? fases.length : undefined} />
  <TarjetaMetrica etiqueta="Tareas con fases por integrar" valor={tareasUI.cargado ? new Set(fases.map(f => f.objetivo)).size : undefined} />
  <TarjetaMetrica etiqueta="Tareas del proyecto" valor={tareasUI.cargado ? tareas.length : undefined} />
{/snippet}

{#snippet ayuda()}
  <ComoFunciona>
    <p>El veredicto cubre las comprobaciones habilitadas para el commit candidato y la rama de destino. Las pruebas y la auditoría corresponden a la verificación previa. La revisión de integración no vuelve a ejecutar esas pruebas ni arranca la app.</p>
  </ComoFunciona>
{/snippet}

<div tabindex="-1" bind:this={contenido}>
  {#if revision}
    <Veredicto objetivo={revision.objetivo} tarea={revision.fase} {ocupado} {controles} {metricas} {ayuda}
      ejecutarAccion={(fn, exito) => void ejecutar(fn, exito)} cerrar={() => void cerrar()} />
  {:else}
    <PaginaHerramienta titulo="Integración de fases" descripcion="Revisa las comprobaciones de una fase antes de integrarla." {controles} {ocupado} {metricas}>
      {#snippet principal()}
        {#if elegida}
          <button bind:this={boton} class="b primaria-vista" use:relleno disabled={ocupado} onclick={() => { revision = elegida; mensaje = ''; }}>
            <EtiquetaRodante>Revisar integración</EtiquetaRodante>
          </button>
        {/if}
      {/snippet}
      {#if mensaje}<Tarjeta><p role="status">{mensaje}</p></Tarjeta>{/if}
      <Tarjeta titulo="Fases por integrar">
        {#if elegida}
          <label>Fase por integrar
            <select disabled={ocupado} value={clave(elegida)} onchange={e => seleccion = e.currentTarget.value}>
              {#each fases as f (clave(f))}<option value={clave(f)}>{f.titulo}</option>{/each}
            </select>
          </label>
        {:else if tareasUI.error}
          <EstadoVacio tipo="error" titulo="No se pudo actualizar el estado de las tareas">
            <button class="b control-vista" onclick={() => void cargarTareas(true)}>Reintentar</button>
          </EstadoVacio>
        {:else if tareasUI.cargando}
          <EstadoVacio tipo="cargando" titulo="Cargando fases…" />
        {:else}
          <EstadoVacio icono="check" titulo="El proyecto no tiene fases pendientes de integración">
            <button class="b control-vista" onclick={() => void cargarTareas(true)}>Actualizar fases</button>
          </EstadoVacio>
        {/if}
      </Tarjeta>
      {@render ayuda()}
    </PaginaHerramienta>
  {/if}
</div>

<style>
  label { max-width:36rem; }
</style>
