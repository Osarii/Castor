<script lang="ts">
  import { contarValoresDistintos } from '$lib/ui/pagina/metricasHerramientasModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { onMount } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, tareasVisibles } from '$lib/estado';
  import { abrirTareaTablero } from './accionesSeccion';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { enTauri } from '$lib/util/tauri';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { segmentado } from '$lib/ui/movimiento';
  import { agruparActividad, extraerEventosActividad, filtrosActividad, type FiltroActividad } from './actividadModelo';
  import { usarBitacora } from './bitacora.svelte';

  let filtro = $state<FiltroActividad>('todos');
  const tareas = $derived(tareasVisibles());
  const bitacora = usarBitacora(() => tareas, extraerEventosActividad);
  const dias = $derived(agruparActividad(tareas, bitacora.datos, filtro));
  const diasPortada = $derived(agruparActividad(tareas, bitacora.datos, 'todos'));
  const eventos = $derived(diasPortada.flatMap(grupo => grupo.eventos));
  const cargando = $derived(proyectos.cargando || tareasUI.cargando || bitacora.cargando);
  const error = $derived(proyectos.error || tareasUI.error || bitacora.fallos.some(id => tareas.some(tarea => tarea.id === id)));
  const hora = new Intl.DateTimeFormat('es-CR', { hour: '2-digit', minute: '2-digit' });

  onMount(() => {
    if (enTauri() && !proyectos.cargado && !proyectos.cargando) void cargarProyectos();
    if (enTauri() && !tareasUI.cargado && !tareasUI.cargando) void cargarTareas();
  });

  async function actualizar() {
    if (proyectos.error || !proyectos.cargado) await cargarProyectos();
    await cargarTareas(true);
    bitacora.actualizar();
  }

  function abrir(tarea: (typeof tareas)[number]) {
    abrirPestanaTarea(tarea.id);
    if (tarea.estado === 'necesita') abrirTareaTablero(tarea.proyecto.id, tarea.id);
    else {

      navegacionPrincipal.irTarea(tarea.proyecto.id, tarea.id, 'chat');
    }
  }
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Actividad">
  <PaginaHerramienta titulo="Actividad" soloBarra>
    {#snippet controles()}
    <div class="segmentado-vista filtros" role="group" aria-label="Tipo de evento" use:segmentado={filtro}>
      {#each filtrosActividad as opcion (opcion.id)}
        <button aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.nombre}</button>
      {/each}
    </div>
    <button class="control-vista" onclick={actualizar} disabled={cargando || !enTauri()}><Icono nombre="girando" />{error ? 'Reintentar' : 'Actualizar'}</button>
    {/snippet}
  </PaginaHerramienta>


  <PaginaHerramienta expandir ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Eventos" valor={eventos.length || (!cargando && !error) ? eventos.length : null} />
      <TarjetaMetrica etiqueta="Días registrados" valor={diasPortada.length || (!cargando && !error) ? diasPortada.length : null} />
      <TarjetaMetrica etiqueta="Tareas con eventos" valor={eventos.length || (!cargando && !error) ? contarValoresDistintos(eventos.map(e => e.tarea.id)) : null} />
    {/snippet}
  <div class="registro" use:navegarFilas>
    {#if error}<p class="estado-escritorio" role="alert">No se pudo actualizar toda la actividad.{dias.length ? ' Se muestran los eventos disponibles.' : ''}</p>{/if}
    {#if cargando && !dias.length}<CargaEscritorio mensaje="Cargando la bitácora de tareas…" />{/if}
    {#each dias as grupo (grupo.dia)}
      <Tarjeta titulo={grupo.dia}>
        <ol>
          {#each grupo.eventos as evento (evento.id)}
            <li><button class="fila-escritorio evento" data-fila onclick={() => abrir(evento.tarea)}>
              <span class="hora">{Number.isFinite(evento.marca) ? hora.format(evento.marca) : '—'}</span>
              <span class="fila-principal"><strong>{evento.titulo}</strong><small>{evento.tarea.proyecto.nombre} · {evento.tarea.titulo}</small>
                {#if evento.detalle}<small>{evento.detalle}</small>{/if}</span>
              <code title={evento.tarea.id}>{evento.tarea.id.slice(0, 8)}</code>
              <Icono nombre="sig" />
            </button></li>
          {/each}
        </ol>
      </Tarjeta>
    {:else}
      {#if !cargando && !error}
        <Tarjeta><EstadoVacio icono="campana" titulo={filtro === 'todos' ? 'Sin actividad registrada' : 'Sin eventos de este tipo'}
          detalle={!enTauri() ? 'La bitácora de Fiber está disponible en la app de escritorio.' : filtro === 'todos' ? 'Aquí aparecerán los eventos que Fiber registre para las tareas de tus proyectos.' : undefined}>
          {#if filtro !== 'todos'}<button class="control-vista" onclick={() => filtro = 'todos'}>Ver todos</button>
          {:else}<button class="control-vista" disabled={!enTauri()} onclick={actualizar}>Actualizar</button>{/if}
        </EstadoVacio></Tarjeta>
      {/if}
    {/each}
  </div>
  <ComoFunciona><p>La bitácora reúne eventos de Fiber. Selecciona un evento para abrir su tarea.</p></ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  .registro { display:grid; gap:14px; }
  .filtros { flex-wrap:wrap; }
  ol { margin:0; padding:0; list-style:none; }
  li + li { border-top:1px solid var(--linea); }
  .evento .fila-principal { display:flex; flex-wrap:wrap; align-items:baseline; gap:2px 10px; }
  .hora { width:7ch; flex:none; color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
</style>
