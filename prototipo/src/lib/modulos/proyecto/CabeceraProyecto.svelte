<script module lang="ts">
  // Elegir otra tarea vuelve a montar la vista: el foco regresa al selector que se estaba usando.
  let devolverFoco = false;
</script>

<script lang="ts">
  import { tituloRonda } from '../tablero/tableroModelo';
  import { onMount } from 'svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ladosDeTareas } from '$lib/modulos/hoy/portadaHoyModelo';
  import type { TareaVisible } from '$lib/estado/tareas.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { MAX_FIJADOS } from '$lib/shell/navegacionModelo';
  import { fijarProyecto, preferenciasNavegacion } from '$lib/shell/preferenciasNavegacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { cambio } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { herramientasTarea, type HerramientaTarea } from './tareaInterior';
  import { senalTarea } from './cabeceraProyectoModelo';

  let { id, nombre, ayuda, volver, alVolver, tareas, elegida, principal, conTodas, conSenal, alElegir, terminal, alTerminal, informe, alInforme, alHerramienta, alNueva }: {
    id: string;
    nombre: string;
    ayuda?: string;
    volver: string;
    alVolver: (evento: MouseEvent) => void;
    tareas: readonly TareaVisible[];
    elegida: string | null;
    /** La tarea de la que habla la señal. */
    principal?: TareaVisible;
    /** Ofrece volver a ver el proyecto entero. */
    conTodas: boolean;
    conSenal: boolean;
    alElegir: (tarea: string) => void;
    terminal: boolean;
    alTerminal: (evento: MouseEvent) => void;
    informe?: boolean;
    alInforme?: () => void;
    alHerramienta?: (herramienta: HerramientaTarea, evento: MouseEvent) => void;
    alNueva?: () => void;
  } = $props();

  let selector = $state<HTMLSelectElement>();
  const senal = $derived(conSenal && principal ? senalTarea(principal.objetivo) : undefined);
  const lados = $derived(principal && ladosDeTareas([principal]));
  const fijado = $derived(preferenciasNavegacion.fijados.includes(id));
  const lleno = $derived(!fijado && preferenciasNavegacion.fijados.length >= MAX_FIJADOS);
  onMount(() => {
    if (devolverFoco) selector?.focus({ preventScroll: true });
    devolverFoco = false;
  });
  function elegir(tarea: string) {
    devolverFoco = true;
    alElegir(tarea);
  }
</script>

<header class="cabecera-proyecto" data-momento-cabecera>
  <button type="button" class="volver" onclick={alVolver} aria-label={volver} title={volver}><Icono nombre="atras" tamano={18} /></button>
  <h2 title={ayuda}><span data-texto-titulo>{nombre}</span></h2>
  {#if tareas.length > 1}
    <span class="elige">
      <select bind:this={selector} aria-label="Elegir ronda" value={elegida ?? ''} onchange={e => elegir(e.currentTarget.value)}>
        {#if conTodas || !elegida}<option value="">Todo el proyecto</option>{/if}
        {#each tareas as opcion (opcion.id)}<option value={opcion.id}>{tituloRonda(opcion)}</option>{/each}
      </select>
      <Icono nombre="abajo" tamano={14} />
    </span>
  {/if}
  <span class="hueco"></span>
  {#if senal && lados}
    <span class="senal" data-tono={senal.tono}>
      <FiguraProyecto {lados} tamano={26} gruesa cambia />
      <span use:cambio={{ valor: senal.texto }}>{senal.texto}</span>
    </span>
  {/if}
  <details class="popover-vista" use:plegable={{ popover: true }}>
    <summary class="control-vista fantasma" data-opciones-proyecto aria-label={`Opciones de ${nombre}`}>Opciones</summary>
    <div class="contenido-popover-vista opciones">
      <button type="button" class="control-vista" data-cierra-popover disabled={!terminal} onclick={alTerminal}>Abrir terminal</button>
      <button type="button" class="control-vista" data-cierra-popover onclick={() => irSeccion('automatizaciones', id)}>Abrir automatizaciones</button>
      <button type="button" class="control-vista" data-cierra-popover disabled={lleno} onclick={() => fijarProyecto(id)}>{fijado ? 'Quitar de Fijados' : 'Fijar proyecto'}</button>
      {#if lleno}<p class="estado-escritorio">Podés fijar hasta cinco proyectos.</p>{/if}
      {#if alInforme}<button type="button" class="control-vista" data-cierra-popover onclick={alInforme}>{informe ? 'Ver tareas' : 'Ver informe'}</button>{/if}
      {#if alHerramienta}
        <div class="grupo" role="group" aria-label="Opciones de la tarea">
          {#each Object.entries(herramientasTarea) as [herramienta, texto] (herramienta)}
            <button type="button" class="control-vista" data-cierra-popover onclick={e => alHerramienta(herramienta as HerramientaTarea, e)}>{texto}</button>
          {/each}
        </div>
      {/if}
    </div>
  </details>
  {#if alNueva}<button type="button" class="control-vista" title="Nueva tarea (⌘N)" onclick={alNueva}>Nueva tarea</button>{/if}
</header>

<style>
  .cabecera-proyecto { position:relative; z-index:6; display:flex; flex:none; align-items:center; gap:8px; min-height:44px; padding:4px 24px 0 16px; }
  .volver { display:grid; place-items:center; flex:none; inline-size:32px; block-size:32px; border-radius:9px; color:var(--txt2); }
  .volver:hover { background:var(--hoy-fila); color:var(--hoy-titulo); }
  h2 { min-width:0; margin:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--hoy-titulo); font-size:23px; font-weight:600; line-height:1.2; }
  .elige { position:relative; display:flex; align-items:center; min-width:0; color:var(--txt2); }
  .elige select { appearance:none; min-width:0; max-width:min(270px, 26cqi); block-size:32px; padding:0 30px 0 12px; border:0; border-radius:9px; background:none; color:inherit; font-size:15px; font-weight:500; text-overflow:ellipsis; }
  .elige:hover select { background:var(--hoy-fila); color:var(--hoy-titulo); }
  .elige :global(.ic) { position:absolute; inset-inline-end:9px; pointer-events:none; }
  .hueco { flex:1; }
  .senal { display:flex; align-items:center; gap:9px; flex:none; margin-inline-end:8px; color:var(--txt2); font-size:14px; font-weight:600; white-space:nowrap; }
  .senal[data-tono='curso'] { color:var(--hoy-verde); }
  .senal[data-tono='atencion'] { color:var(--hoy-rojo-texto); }
  .opciones { inline-size:max-content; min-inline-size:14rem; padding:7px; }
  .grupo { margin-block-start:7px; }
  .volver:focus-visible, .elige select:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  @container proyecto (max-width:620px) {
    .cabecera-proyecto { flex-wrap:wrap; padding-inline-end:12px; }
    .senal > span { display:none; }
  }
</style>
