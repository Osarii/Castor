<script lang="ts">
  import { proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, recordarPestana } from '$lib/estado';
  import { abrirTareaTablero, mostrarPrincipal } from '$lib/shell/escritorio.svelte';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { etiquetaEstadoTarea } from '$lib/servicios/objetivos';
  import { armarTablero } from './tableroModelo';

  const tablero = $derived(armarTablero(proyectos.lista, tareasVisibles()));
  function abrir(proyecto: string, tarea: string, fase: string | null = null) {
    abrirPestanaTarea(tarea);
    recordarPestana(tarea, 'fases');
    abrirTareaTablero(proyecto, tarea, fase);
  }
  function abrirProyecto(id: string) {
    mostrarPrincipal();
    navegacionPrincipal.irProyecto(id);
  }
</script>

<section aria-label="Tablero de fases">
  <header><h1>Tablero</h1><p>Fases reales de todos los proyectos, en el orden de cada plan.</p></header>
  {#if proyectos.error || tareasUI.error}<p role="alert">No se pudo actualizar el tablero. Se muestran los últimos datos disponibles.</p>{/if}
  {#if proyectos.cargando || tareasUI.cargando}<p role="status">Actualizando proyectos y tareas…</p>{/if}
  {#if !proyectos.lista.length}
    <p>{proyectos.cargado ? 'Todavía no hay proyectos.' : 'Los proyectos aún no se han cargado.'}</p>
  {:else}
    <p class="ayuda">Abre una fase para ver sus detalles. Desplaza la tabla para ver las siguientes.</p>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (La región desplazable necesita foco para recorrer fases con las flechas.) -->
    <div class="desplazamiento" role="region" aria-label="Tabla de fases, desplazamiento horizontal" tabindex="0">
      <table>
        <caption class="sr-only">Proyectos y tareas con sus fases en orden. El guion indica que no existe esa fase en el plan.</caption>
        <thead><tr><th scope="col" class="proyecto">Proyecto / tarea</th>{#each tablero.columnas as numero}<th scope="col">Fase {numero}</th>{:else}<th scope="col">Plan</th>{/each}</tr></thead>
        {#each tablero.grupos as grupo (grupo.proyecto.id)}
          <tbody>
            {#each grupo.filas as fila (fila.tarea.id)}
              <tr>
                <th scope="row" class="proyecto">
                  <button class="nombre-proyecto" onclick={() => abrirProyecto(grupo.proyecto.id)}>{grupo.proyecto.nombre}</button>
                  <button class="nombre-tarea" onclick={() => abrir(grupo.proyecto.id, fila.tarea.id)}>{fila.tarea.titulo}</button>
                </th>
                {#if !fila.tarea.objetivo.tareas.length}
                  <td colspan={Math.max(1, tablero.columnas.length)}>Esta tarea todavía no tiene fases.</td>
                {:else}{#each fila.celdas as fase, i}
                  <td>
                    {#if fase}
                      <button class="fase {fase.estado}" title={fase.criterio || 'Sin criterio definido'} aria-label={`${fila.tarea.titulo}, fase ${i + 1}: ${etiquetaEstadoTarea(fase.estado)}. ${fase.criterio || 'Sin criterio definido'}. Abrir fase.`} onclick={() => abrir(grupo.proyecto.id, fila.tarea.id, fase.id)}>{etiquetaEstadoTarea(fase.estado)}</button>
                    {:else}<span aria-label="Esta fase no existe en el plan">—</span>{/if}
                  </td>
                {/each}{/if}
              </tr>
            {:else}
              <tr><th scope="row" class="proyecto"><button class="nombre-proyecto" onclick={() => abrirProyecto(grupo.proyecto.id)}>{grupo.proyecto.nombre}</button></th><td colspan={Math.max(1, tablero.columnas.length)}>{tareasUI.cargado ? 'Este proyecto todavía no tiene tareas.' : 'Las tareas aún no se han cargado.'}</td></tr>
            {/each}
          </tbody>
        {/each}
      </table>
    </div>
  {/if}
</section>

<style>
  section { min-width:0; color:var(--txt); }
  h1 { margin:0; font-size:var(--f-dialogo); }
  p { color:var(--txt2); font-size:var(--f-base); line-height:1.5; }
  header p { margin:6px 0 16px; }
  .desplazamiento { max-width:100%; overflow:auto; border:1px solid var(--linea); border-radius:var(--r-panel); }
  table { width:100%; border-collapse:separate; border-spacing:0; font-size:var(--f-base); }
  th, td { padding:8px; border-bottom:1px solid var(--linea); text-align:left; vertical-align:middle; }
  thead th { color:var(--txt2); font-weight:600; white-space:nowrap; background:var(--panel); }
  tbody:last-child tr:last-child > * { border-bottom:0; }
  tbody + tbody tr:first-child > * { border-top:1px solid var(--linea2); }
  .proyecto { position:sticky; left:0; z-index:1; min-width:10rem; width:14rem; max-width:14rem; background:var(--panel); border-right:1px solid var(--linea2); }
  .nombre-proyecto, .nombre-tarea { display:block; width:100%; min-height:2rem; padding:4px; text-align:left; overflow-wrap:anywhere; }
  .nombre-tarea { color:var(--txt2); font-size:var(--f-sec); font-weight:400; }
  button:hover { background:var(--hover); }
  button:focus-visible, .desplazamiento:focus-visible { outline:2px solid var(--focus-line); outline-offset:-2px; }
  .fase { display:block; width:100%; min-width:9rem; min-height:2.75rem; padding:8px 10px; border-radius:var(--r-control); background:var(--hover); color:var(--txt2); text-align:left; }
  .fase.verificada { background:var(--okf); color:var(--ok); }
  .fase.en_curso { background:var(--prif); color:var(--pri-t); }
  .fase.esperando_aprobacion, .fase.bloqueada, .fase.parcial { background:var(--atnf); color:var(--atn); }
  .fase.fallida { background:var(--rojof); color:var(--rojo); }
  .fase:hover { box-shadow:inset 0 0 0 1px currentColor; }
  .sr-only { position:absolute; width:1px; height:1px; padding:0; margin:-1px; overflow:hidden; clip-path:inset(50%); white-space:nowrap; }
  @container ventana (max-width:540px) { .proyecto { min-width:8rem; width:8rem; max-width:8rem; } th, td { padding:6px; } .nombre-proyecto, .nombre-tarea { min-height:2.75rem; } }
</style>
