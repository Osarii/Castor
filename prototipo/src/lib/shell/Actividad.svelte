<script lang="ts">
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import { onMount } from 'svelte';
  import { abrirPestanaTarea, cargarProyectos, cargarTareas, proyectos, tareasUI, tareasVisibles } from '$lib/estado';
  import { abrirTareaTablero } from './accionesSeccion';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { enTauri } from '$lib/util/tauri';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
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
  <BarraHerramientas titulo="Actividad" subtitulo={eventos.length ? `${numeroCR.format(eventos.length)} eventos · ${numeroCR.format(diasPortada.length)} días registrados` : undefined}>
    <div class="segmentado-vista filtros" role="group" aria-label="Tipo de evento" use:segmentado={filtro}>
      {#each filtrosActividad as opcion (opcion.id)}
        <button aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.nombre}</button>
      {/each}
    </div>
    <button class="control-vista" onclick={actualizar} disabled={cargando || !enTauri()}><Icono nombre="girando" />{error ? 'Reintentar' : 'Actualizar'}</button>
  </BarraHerramientas>


  <div class="registro inspector-escritorio" data-momento-contenido use:navegarFilas aria-busy={cargando}>
    {#if error}<p class="estado-escritorio" role="alert">No se pudo actualizar toda la actividad.{dias.length ? ' Se muestran los eventos disponibles.' : ''}</p>{/if}
    {#if cargando && !dias.length}<CargaEscritorio mensaje="Cargando la bitácora de tareas…" />{/if}
    {#each dias as grupo (grupo.dia)}
      <section class="dia" aria-label={grupo.dia}>
        <h3>{grupo.dia}</h3>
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
      </section>
    {:else}
      {#if !cargando && !error}
        <EstadoVacio icono="campana" titulo={filtro === 'todos' ? 'Sin actividad registrada' : 'Sin eventos de este tipo'}
          detalle={!enTauri() ? 'La bitácora de Fiber está disponible en la app de escritorio.' : filtro === 'todos' ? 'Aquí aparecerán los eventos que Fiber registre para las tareas de tus proyectos.' : undefined} />
      {/if}
    {/each}
  </div>
</section>

<style>
  .registro { flex:1; }
  .filtros { flex-wrap:wrap; }
  .dia + .dia { margin-top:16px; }
  h3 { margin:0 0 5px; color:var(--txt2); font-size:var(--f-sec); }
  ol { margin:0; padding:0; list-style:none; }
  li + li { border-top:1px solid var(--linea); }
  .evento .fila-principal { display:flex; flex-wrap:wrap; align-items:baseline; gap:2px 10px; }
  .hora { width:7ch; flex:none; color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
</style>
