<script lang="ts">
  import { chats, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import Icono from '$lib/ui/Icono.svelte';
  import { fechaRelativa } from '$lib/modulos/asistente/conversarPaginaModelo';
  import type { proyectosHoy } from './panoramaHoyModelo';
  import AccionObjetivoHoy from './AccionObjetivoHoy.svelte';
  import AvanceHoy from './AvanceHoy.svelte';

  type ProyectoHoy = ReturnType<typeof proyectosHoy<TareaVisible>>[number];
  let { proyectos, ahora, errorCierres, abrirFase }: {
    proyectos: ProyectoHoy[]; ahora: number; errorCierres: boolean;
    abrirFase: (tarea: TareaVisible, e: MouseEvent, fase?: string) => void;
  } = $props();
  const nav = usarNavegacion();
  const terminados = $derived(proyectos.filter(p => p.terminada).sort((a, b) => (b.fechaCierre ?? 0) - (a.fechaCierre ?? 0)));
  function abrir(p: ProyectoHoy, e: MouseEvent) {
    if (p.accion === 'Ver recorrido') nav.irRecorrido(p.proyecto.id);
    else if (p.tarea && p.fase) abrirFase(p.tarea, e, p.fase.id);
    else nav.irProyecto(p.proyecto.id);
  }
</script>

<section aria-labelledby="hoy-proyectos">
  <div class="cabecera-seccion">
    <h3 id="hoy-proyectos">Proyectos recientes</h3>
    {#if proyectos.length > 8}<button class="control-vista" onclick={() => nav.irSeccion('lista-proyectos')}>Abrir Proyectos</button>{/if}
  </div>
  {#if proyectos.length}
    <ul class="proyectos">
      {#each proyectos.slice(0, 8) as p (p.proyecto.id)}
        {@const importacion = chats.contextos[p.proyecto.id]?.importacion}
        <li>
          <button class="nombre fila-escritorio" data-fila onclick={() => nav.irProyecto(p.proyecto.id)}
            oncontextmenu={e => void menuEntidad(e, { tipo: 'proyecto', abrir: () => nav.irProyecto(p.proyecto.id), ruta: p.proyecto.repo, urlGithub: importacion?.url })}>
            <Icono nombre="maletin" tamano={15} /><strong>{p.proyecto.nombre}</strong>
          </button>
          <small>{p.estado}{importacion?.origen.tipo === 'github' ? ' · GitHub' : ''}</small>
          <AvanceHoy avance={p.avance} />
          <div class="pie">
            <small>{p.fecha ? fechaRelativa(p.fecha, ahora) : 'Actividad sin fecha'}</small>
            {#if p.accion === 'Reanudar' && p.tarea}<AccionObjetivoHoy tarea={p.tarea} accion="Reanudar" />
            {:else}<button class="control-vista" onclick={e => abrir(p, e)}>{p.accion}</button>{/if}
          </div>
        </li>
      {/each}
    </ul>
  {:else}<p class="vacio">No hay proyectos registrados.</p>{/if}
</section>

{#if terminados.length || errorCierres}
  <section aria-labelledby="hoy-terminados">
    <h3 id="hoy-terminados">Proyectos terminados</h3>
    {#if errorCierres}<p class="vacio" role="status">Algunos cierres están sin actualizar.</p>{/if}
    <ul class="cierres">
      {#each terminados as p (p.proyecto.id)}
        <li>
          <button class="fila-escritorio" data-fila onclick={() => nav.irRecorrido(p.proyecto.id)}
            oncontextmenu={e => void menuEntidad(e, { tipo: 'proyecto', abrir: () => nav.irRecorrido(p.proyecto.id) })}>
            <Icono nombre="hecho" tamano={16} />
            <span><strong>{p.proyecto.nombre}</strong>{#if p.fechaCierre}<small>{fechaRelativa(p.fechaCierre, ahora)}</small>{/if}</span>
            <span class="enlace">Ver recorrido <Icono nombre="sig" tamano={13} /></span>
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section { border-top:1px solid var(--linea); padding-block:12px; }
  .cabecera-seccion,.pie { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  h3 { margin:0 0 7px; font-size:14px; }
  ul { margin:0; padding:0; list-style:none; }
  .proyectos { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,220px),1fr)); gap:1px; border:1px solid var(--linea); border-radius:var(--r-panel); overflow:hidden; background:var(--linea); }
  .proyectos li { display:grid; grid-template-rows:auto auto 1fr auto; align-content:start; gap:5px; padding:9px 10px; background:var(--campo); min-width:0; }
  .nombre,.cierres button { display:flex; align-items:center; gap:8px; text-align:start; min-width:0; width:100%; height:auto; }
  .nombre { padding:3px 0; }
  strong { font-size:13px; overflow-wrap:anywhere; }
  small,.vacio,.enlace { color:var(--txt3); font-size:12px; }
  .cierres li+li { border-top:1px solid var(--linea); }
  .cierres button { min-height:34px; padding-inline:6px; }
  .cierres button > span:first-of-type { flex:1; display:grid; gap:2px; }
  .cierres button :global(.ic) { flex:none; color:var(--ok); }
  .enlace { display:inline-flex; align-items:center; gap:3px; }
</style>
