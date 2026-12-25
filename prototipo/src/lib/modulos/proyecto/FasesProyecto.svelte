<script lang="ts">
  import Ronda from '../tablero/Ronda.svelte';
  import { manda } from '../tablero/tableroModelo';
  import { untrack } from 'svelte';
  import { tareasUI } from '$lib/estado';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import type { TareaVisible } from '$lib/estado/tareas.svelte';
  import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
  import type { Proyecto } from '$lib/tipos';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import { ejecucionAutomatica } from '../persistente/modelo';
  import { usarCuaderno } from './cuadernoProyecto.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import type { VistaTareas } from './tarjetasManualesModelo';
  import VacioProyecto from './VacioProyecto.svelte';
  import VistaTableroIAs from './VistaTableroIAs.svelte';

  let { proyecto, tarea, tareas, contexto, decision, nuevaTarea, abrir }: {
    proyecto: Proyecto;
    tarea?: ObjetivoPersistente;
    tareas: TareaVisible[];
    contexto: { repo: string; base_commit: string; archivos: string[]; pruebas: string[]; test_command: string } | null;
    decision?: string;
    nuevaTarea: (criterio?: string) => void;
    abrir: (objetivo: string, fase: string) => void;
  } = $props();
  const { nav, irTarea } = usarNavegacion();
  let plegada = $state<string>();
  const inicial = $derived(nav.fase && nav.tarea ? nav.tarea : tarea?.id ?? manda(tareas)?.id);
  const activa = $derived(plegada === inicial && !nav.fase ? undefined : inicial);
  const cuaderno = usarCuaderno(untrack(() => proyecto.id));
  const vista = $derived(cuaderno.preferencias.vistaTablero);
  const modos: [VistaTareas, string][] = [['lista', 'Por orden'], ['tablero', 'Por estado']];
  // Quien pide una fase concreta la ve en el plan.
  $effect(() => { if (nav.fase && vista === 'tablero') untrack(() => cuaderno.cambiarVista('lista')); });
  // Al cambiar de vista, el selector se vuelve a montar: el foco sigue en el mismo botón.
  let devolver = false;
  function elegir(id: VistaTareas) { devolver = true; cuaderno.cambiarVista(id); }
  function enfocar(nodo: HTMLElement) {
    if (devolver) nodo.querySelector<HTMLElement>('[aria-pressed="true"]')?.focus({ preventScroll: true });
    devolver = false;
  }
</script>

{#snippet selector()}
  <div class="modos" role="group" aria-label="Ver las fases" use:enfocar>
    {#each modos as [id, texto] (id)}<button type="button" aria-pressed={vista === id} onclick={() => elegir(id)}>{texto}</button>{/each}
  </div>
{/snippet}

{#if vista === 'tablero'}
  {@render selector()}
  <VistaTableroIAs proyectoId={proyecto.id} {tareas} manuales={cuaderno.preferencias.manuales} decisiones={cuaderno.preferencias.propuestasResueltas}
    error={cuaderno.error ? 'No se pudieron guardar los cambios en este equipo.' : ''}
    guardarManuales={cuaderno.guardarManuales} resolver={cuaderno.resolver} {nuevaTarea} {abrir} />
{:else if tareas.length}
  {#if tareas.length > 1}{@render selector()}{/if}
  {#each tareas as ronda (ronda.id)}
    {@const objetivo = ronda.objetivo}
    <Ronda tarea={ronda} multiple={tareas.length > 1} abierta={activa === ronda.id}
      cambiar={() => {
        if (activa === ronda.id) plegada = ronda.id;
        else {
          plegada = undefined;
          if (ronda.id !== nav.tarea) irTarea(proyecto.id, ronda.id, 'fases');
        }
      }}>
      {#if !ejecucionAutomatica(objetivo)}<div class="preparacion-fases"><PreparacionProyecto repo={contexto?.repo ?? ''} /></div>{/if}
      <LimiteVista mensaje="No se pudieron abrir las fases.">
        {#await import('../persistente/TrabajoPersistente.svelte')}<CargaEscritorio mensaje="Cargando fases…" />{:then modulo}
          <modulo.default trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={ronda.id} inicial={objetivo}
            {contexto} seguirNavegacion decisionCompartida={ronda.id === tarea?.id ? decision : undefined} modos={tareas.length === 1 ? selector : undefined} />
        {/await}
      </LimiteVista>
    </Ronda>
  {/each}
{:else}
  {@render selector()}
  {#if tareasUI.error}<EstadoVacio tipo="error" titulo="No se pudieron cargar las tareas" detalle={tareasUI.error} />
  {:else if !tareasUI.cargado}<CargaEscritorio mensaje="Cargando fases…" />
  {:else}
    <VacioProyecto titulo="Todavía no hay fases" detalle="Cuando crees una tarea, Quimera la divide en fases y las vas a ver acá.">
      <button type="button" class="control-vista primaria-vista" use:relleno onclick={() => nuevaTarea()}>Nueva tarea</button>
    </VacioProyecto>
  {/if}
{/if}

<style>
  .modos { display:flex; gap:2px; margin:0 0 14px -12px; }
  .modos button { height:30px; padding:0 12px; border-radius:15px; color:var(--txt2); font-size:14px; font-weight:600; white-space:nowrap; }
  .modos button:hover { color:var(--hoy-titulo); }
  .modos [aria-pressed='true'] { background:var(--hoy-suave); color:var(--hoy-titulo); }
  .modos button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .preparacion-fases:not(:empty) { margin-bottom:12px; }
</style>
