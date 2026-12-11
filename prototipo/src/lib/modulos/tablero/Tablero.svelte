<script lang="ts">
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';

  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { segmentado } from '$lib/ui/movimiento';
  import { onMount } from 'svelte';
  import { proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, recordarPestana } from '$lib/estado';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import { etiquetaEstadoTarea, type EstadoTarea } from '$lib/servicios/objetivos';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { armarTablero, filtrarTablero, type FiltroTablero } from './tableroModelo';

  let { filtro: filtroInicial = 'todas', subtitulo = true, reintentar }: { filtro?: FiltroTablero; subtitulo?: boolean; reintentar?: () => void } = $props();
  let filtro = $derived(filtroInicial);
  let busqueda = $state('');
  let plegados = $state<string[]>([]);
  let avisoGuardado = $state('');
  const clave = 'quimera-tablero-plegados-v1';
  const tablero = $derived(armarTablero(proyectos.lista, tareasVisibles()));
  const vista = $derived(filtrarTablero(tablero, filtro, busqueda));
  const filtros: { id: FiltroTablero; texto: string; icono: NombreIcono }[] = [
    { id: 'todas', texto: 'Todas', icono: 'maletin' },
    { id: 'necesitan', texto: 'Te necesitan', icono: 'mano' },
    { id: 'en_curso', texto: 'En curso', icono: 'girando' },
    { id: 'verificadas', texto: 'Verificadas', icono: 'hecho' },
    { id: 'fallidas', texto: 'Fallidas', icono: 'cerrar' },
  ];
  const iconos: Record<EstadoTarea, NombreIcono> = {
    pendiente: 'reloj', esperando_aprobacion: 'mano', en_curso: 'girando', verificada: 'hecho',
    fallida: 'cerrar', fallida_auditoria: 'cerrar', auditoria_incompleta: 'mano', descartada: 'menos', bloqueada: 'candado', parcial: 'alerta',
  };
  onMount(() => {
    try {
      const guardado: unknown = JSON.parse(localStorage.getItem(clave) ?? '[]');
      if (Array.isArray(guardado)) plegados = guardado.filter((id): id is string => typeof id === 'string');
    } catch { /* Una preferencia inválida no impide abrir el tablero. */ }
  });
  function plegar(id: string) {
    plegados = plegados.includes(id) ? plegados.filter(p => p !== id) : [...plegados, id];
    try { localStorage.setItem(clave, JSON.stringify(plegados)); avisoGuardado = ''; }
    catch { avisoGuardado = 'No se pudo guardar el plegado. Se conserva durante esta sesión.'; }
  }
  function abrir(_evento: MouseEvent, proyecto: string, tarea: string, fase: string | null = null) {
    abrirPestanaTarea(tarea);
    recordarPestana(tarea, 'fases');
    abrirTareaTablero(proyecto, tarea, fase);
  }
  function abrirProyecto(id: string) {

    navegacionPrincipal.irProyecto(id);
  }
</script>

<PaginaHerramienta expandir ocupado={proyectos.cargando || tareasUI.cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Tareas" valor={tareasUI.cargado ? vista.resumen.todas : null} />
      <TarjetaMetrica etiqueta="En curso" valor={tareasUI.cargado ? vista.resumen.en_curso : null} />
      <TarjetaMetrica etiqueta="Verificadas" valor={tareasUI.cargado ? vista.resumen.verificadas : null} />
      <TarjetaMetrica etiqueta="Te necesitan" valor={tareasUI.cargado ? vista.resumen.necesitan : null} />
    {/snippet}
<Tarjeta>
  {#if subtitulo}<header><h1>Tablero</h1><p>Fases reales, en el orden de cada plan. Primero, las tareas que te necesitan.</p></header>{/if}
  {#if proyectos.error || tareasUI.error}<p role="alert">No se pudo actualizar el tablero.{proyectos.lista.length ? ' Se muestran los últimos datos disponibles.' : ''}</p>{/if}
  {#if proyectos.cargando || tareasUI.cargando}<p role="status">Actualizando proyectos y tareas…</p>{/if}
  <label class="buscador"><Icono nombre="buscar" /><span class="sr-only">Buscar por proyecto o tarea</span><input type="search" placeholder="Buscar proyecto o tarea" bind:value={busqueda} /></label>
  <div class="filtros" role="group" use:segmentado={filtro} aria-label="Filtrar tareas por estado">
    {#each filtros as opcion}
      <button class:activo={filtro === opcion.id} aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>
        <Icono nombre={opcion.icono} />{opcion.texto}<strong>{vista.resumen[opcion.id]}</strong>
      </button>
    {/each}
  </div>
  {#if avisoGuardado}<p role="status">{avisoGuardado}</p>{/if}
  {#if !proyectos.lista.length}
    {#if !proyectos.cargando}
    <EstadoVacio titulo={proyectos.error ? 'No se pudo confirmar si hay proyectos.' : proyectos.cargado ? 'Todavía no hay proyectos.' : 'Los proyectos aún no se han cargado.'} icono="maletin" detalle={proyectos.error && !reintentar ? "Reintenta la carga desde Proyectos." : undefined}>
      {#if proyectos.error && reintentar}<button class="control-vista" onclick={reintentar}>Reintentar</button>
      {:else}<button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Abrir lista de proyectos</button>{/if}
    </EstadoVacio>
    {/if}
  {:else if !vista.grupos.length && !vista.sinTareas.length}
    <EstadoVacio titulo="Sin tareas que coincidan" icono="buscar">
      <button class="control-vista" onclick={() => { filtro = 'todas'; busqueda = ''; }}>Limpiar filtros</button>
    </EstadoVacio>
  {:else}
    {#if vista.grupos.length}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (La región desplazable necesita foco para recorrer fases con las flechas.) -->
    <div class="desplazamiento" role="region" aria-label="Fases por tarea" tabindex="0">
      <!-- svelte-ignore a11y_no_redundant_roles (El rol explícito conserva la semántica de tabla al usar display:block en WebKit.) -->
      <table role="table" style:--fases={Math.max(1, tablero.columnas.length)}>
        <caption class="sr-only">Una fila por tarea. Las columnas indican la posición de cada fase en su plan.</caption>
        <thead><tr><th scope="col" role="columnheader">Tarea y avance</th>{#each tablero.columnas as numero}<th scope="col" role="columnheader">Fase {numero}</th>{:else}<th scope="col" role="columnheader">Plan</th>{/each}</tr></thead>
        {#each vista.grupos as grupo (grupo.proyecto.id)}
          <tbody>
            <tr class="grupo"><th colspan={Math.max(1, tablero.columnas.length) + 1} role="rowheader" scope="rowgroup">
              <div class="cabecera-grupo">
                <button class="plegar" aria-expanded={!plegados.includes(grupo.proyecto.id)} aria-label={`${plegados.includes(grupo.proyecto.id) ? 'Desplegar' : 'Plegar'} ${grupo.proyecto.nombre}`} onclick={() => plegar(grupo.proyecto.id)}><span class:desplegado={!plegados.includes(grupo.proyecto.id)}><Icono nombre="sig" /></span></button>
                <button class="nombre-proyecto" onclick={() => abrirProyecto(grupo.proyecto.id)}>{grupo.proyecto.nombre}</button>
                <span class="cuenta">{grupo.cantidad} {grupo.cantidad === 1 ? 'tarea' : 'tareas'} · {grupo.verificadas}/{grupo.total} fases verificadas</span>
              </div>
            </th></tr>
            {#if !plegados.includes(grupo.proyecto.id)}
              {#each grupo.filas as fila (fila.tarea.id)}
                <tr class="tarea">
                  <th scope="row" class="identidad" role="rowheader">
                    <div class="titulo-fila">
                      <button class="nombre-tarea" title={fila.tarea.titulo} aria-label={fila.tarea.titulo} onclick={e => abrir(e, grupo.proyecto.id, fila.tarea.id)}><span class="dos-lineas">{tituloCorto(fila.tarea.titulo)}</span></button>
                    </div>
                    <div class="avance"><span>{fila.verificadas}/{fila.total} verificadas</span>{#if fila.filtros.necesitan}<span class="atencion"><Icono nombre="mano" />Te necesita</span>{/if}</div>
                    <progress max={fila.total || 1} value={fila.verificadas} aria-label={`Avance de ${fila.tarea.titulo}: ${fila.verificadas} de ${fila.total} fases verificadas`}></progress>
                  </th>
                  {#if !fila.total}
                    <td role="cell" colspan={Math.max(1, tablero.columnas.length)}>Esta tarea todavía no tiene fases.</td>
                  {:else}{#each tablero.columnas as numero, i}
                    {@const fase = fila.celdas[i]}
                    <td role="cell" class:ausente={!fase}>
                      {#if fase}
                        <button class="fase {fase.estado}" title={fase.criterio || 'Sin criterio definido'} aria-label={`${fila.tarea.titulo}, fase ${i + 1}: ${etiquetaEstadoTarea(fase.estado)}. ${fase.criterio || 'Sin criterio definido'}. Abrir fase.`} onclick={e => abrir(e, grupo.proyecto.id, fila.tarea.id, fase.id)}>
                          <span class="numero">Fase {i + 1}</span><span class="criterio dos-lineas">{fase.criterio || 'Sin criterio definido'}</span>
                          <PastillaEstado estado={fase.estado} texto={etiquetaEstadoTarea(fase.estado)} />
                        </button>
                      {:else}<span aria-label="Esta fase no existe en el plan">—</span>{/if}
                    </td>
                  {/each}{/if}
                </tr>
              {/each}
            {/if}
          </tbody>
        {/each}
      </table>
    </div>
    {/if}
    {#if vista.sinTareas.length}
      <div class="sin-tareas"><span>{vista.sinTareas.length} proyectos {tareasUI.cargado ? 'sin tareas' : 'con tareas aún sin cargar'}:</span>{#each vista.sinTareas as proyecto (proyecto.id)}<button onclick={() => abrirProyecto(proyecto.id)}>{proyecto.nombre}</button>{/each}</div>
    {/if}
  {/if}
</Tarjeta>
<ComoFunciona><p>Los contadores indican tareas. Una tarea puede tener fases en varios estados.</p></ComoFunciona>
</PaginaHerramienta>

<style>
  h1 { margin:0; font-size:1.5rem; }
  p { color:var(--txt2); font-size:var(--f-base); line-height:1.5; }
  header p { margin:.375rem 0 1rem; }
  button { cursor:default; border-radius:var(--r-control); }
  button:hover { background:var(--hover); }
  button:focus-visible, input:focus-visible, .desplazamiento:focus-visible { outline:2px solid var(--focus-line); outline-offset:-2px; }
  .buscador { display:flex; align-items:center; gap:.5rem; padding:0 .75rem; background:var(--campo); border:1px solid var(--linea2); border-radius:var(--r-control); color:var(--txt2); }
  input { width:100%; min-width:0; min-height:2.75rem; background:transparent; color:var(--txt); border:0; font:inherit; }
  input::placeholder { color:var(--txt2); }
  .filtros { display:flex; flex-wrap:wrap; gap:.375rem; margin-top:.75rem; }
  .filtros button { display:flex; align-items:center; gap:.375rem; min-height:2.75rem; padding:.5rem .625rem; border:1px solid transparent; color:var(--txt2); font-size:var(--f-sec); }
  .filtros .activo { background:var(--sel); color:var(--txt); border-color:var(--focus-line); }
  strong, .cuenta, .avance { font-variant-numeric:tabular-nums; }
  .desplazamiento { container:tablero / inline-size; max-width:100%; overflow:auto; border:1px solid var(--linea); border-radius:var(--r-panel); }
  table { table-layout:fixed; min-width:calc(19rem + var(--fases) * 12rem); width:100%; border-collapse:separate; border-spacing:0; font-size:var(--f-base); }
  th, td { padding:.5rem; border-bottom:1px solid var(--linea); text-align:left; vertical-align:middle; }
  thead th:first-child { width:19rem; }
  thead th { color:var(--txt2); font-weight:600; white-space:nowrap; background:var(--panel); }
  .grupo th { background:var(--panel); padding:.75rem .5rem; }
  .cabecera-grupo { display:flex; align-items:center; flex-wrap:wrap; gap:.375rem; }
  .plegar, .nueva { display:grid; place-items:center; flex-shrink:0; width:2.75rem; height:2.75rem; color:var(--txt2); }
  .plegar > span { display:flex; }
  .desplegado { transform:rotate(90deg); }
  .nombre-proyecto { text-align:left; padding:.5rem; min-height:2.75rem; overflow-wrap:anywhere; }
  .cuenta { color:var(--txt2); font-weight:400; font-size:var(--f-sec); }
  .identidad { position:sticky; left:0; z-index:1; min-width:15rem; width:19rem; max-width:19rem; background:var(--panel); border-right:1px solid var(--linea); }
  .titulo-fila { display:flex; align-items:start; }
  .nombre-tarea { flex:1; min-width:0; min-height:2.75rem; padding:.25rem; text-align:left; overflow-wrap:anywhere; }
  .dos-lineas { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; line-clamp:2; overflow:hidden; line-height:1.4; }
  .avance { display:flex; align-items:center; flex-wrap:wrap; justify-content:space-between; gap:.25rem; margin:.25rem .25rem .5rem; color:var(--txt2); font-size:var(--f-sec); font-weight:400; }
  .atencion { display:flex; align-items:center; gap:.25rem; color:var(--atn); }
  progress { display:block; width:100%; height:.25rem; border:0; border-radius:var(--r-control); background:var(--linea); accent-color:var(--ok); }
  progress::-webkit-progress-bar { background:var(--linea); border-radius:var(--r-control); }
  progress::-webkit-progress-value { background:var(--ok); border-radius:var(--r-control); }
  progress::-moz-progress-bar { background:var(--ok); }
  .fase { display:flex; flex-direction:column; justify-content:space-between; gap:.5rem; width:100%; min-width:11rem; min-height:7rem;height:auto;border:1px solid var(--linea);border-radius:var(--r-panel); padding:.625rem; background:var(--hover); color:var(--txt2); text-align:left; }
  .criterio { overflow-wrap:anywhere; color:var(--txt); font-weight:400; }
  .estado { display:flex; align-items:center; gap:.375rem; font-size:var(--f-sec); }
  .fase.verificada { background:var(--okf); color:var(--ok); }
  .fase.en_curso { color:var(--txt); }
  .fase.esperando_aprobacion, .fase.bloqueada, .fase.parcial { background:var(--atnf); color:var(--atn); }
  .fase.fallida, .fase.fallida_auditoria { background:var(--rojof); color:var(--rojo); }
  .fase:hover { outline:1px solid currentColor; outline-offset:-1px; }
  .numero { display:none; }
  .sin-tareas { display:flex; overflow:auto; white-space:nowrap; align-items:center; gap:.25rem .5rem; margin-top:.75rem; color:var(--txt2); font-size:var(--f-sec); }
  .sin-tareas > * { flex-shrink:0; }
  .sin-tareas button { min-height:2.75rem; padding:.375rem; text-decoration:underline; text-underline-offset:.2em; }
  @container tablero (max-width:44rem) {
    table, tbody, tr, th, td { display:block; }
    table { min-width:0; }
    thead { display:none; }
    .grupo th { border-bottom:1px solid var(--linea2); }
    .cuenta { flex-basis:100%; padding:0 .5rem .375rem; }
    .tarea { padding:.5rem; border-bottom:1px solid var(--linea2); }
    .identidad { position:static; min-width:0; width:auto; max-width:none; border:0; padding:.25rem; background:transparent; }
    td { border:0; padding:.25rem; }
    td.ausente { display:none; }
    .fase { min-width:0; height:auto; min-height:6rem; gap:.375rem; }
    .numero { display:block; color:var(--txt2); font-size:var(--f-sec); }
  }
</style>
