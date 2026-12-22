<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { chats, proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, recordarPestana } from '$lib/estado';
  import { irSeccion, navegacionPrincipal } from '$lib/estado/navegacion.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { memoriaHoy } from '$lib/modulos/hoy/memoriaHoy';
  import { observarPortadaHoy } from '$lib/modulos/hoy/observarPortada.svelte';
  import type { PortadaHoy } from '$lib/servicios/planVivo';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import Icono from '$lib/ui/Icono.svelte';
  import DetalleFases from './DetalleFases.svelte';
  import { candidatosTablero, filtrosConTareas, ladosTarea } from './fasesModelo';
  import ListaFases from './ListaFases.svelte';
  import { armarTablero, filtrarTablero, type FiltroTablero } from './tableroModelo';

  let { filtro: filtroInicial = 'todas', reintentar, crear }: { filtro?: FiltroTablero; reintentar?: () => void; crear?: (evento: MouseEvent) => void } = $props();
  let filtro = $derived(filtroInicial);
  let busqueda = $state('');
  let plegados = $state<string[]>([]);
  let avisoGuardado = $state('');
  const clave = 'quimera-tablero-plegados-v1';
  const cargando = $derived(proyectos.cargando || tareasUI.cargando);

  // El mismo resumen de Hoy: qué pasó, quién trabaja y qué acciones admite el motor.
  const lecturas = observarPortadaHoy(() => candidatosTablero(tareasVisibles()),
    () => tareasVisibles().map(t => `${t.id}:${t.firma}`).sort().join('\n'), () => tareasUI.cargado, memoriaFases);
  const resumidos = $derived(new Map(lecturas.datos?.proyectos.map(p => [p.id, p])));
  const tablero = $derived(armarTablero(proyectos.lista, tareasVisibles(), resumidos));
  const vista = $derived(filtrarTablero(tablero, filtro, busqueda));

  /** Id de la tarea elegida, o del proyecto si no tiene tareas. */
  let elegida = $state<string>();
  const abierta = $derived.by(() => {
    for (const { proyecto, filas } of tablero.grupos) {
      const fila = filas.find(f => f.tarea.id === elegida);
      if (fila) return { proyecto, fila };
      if (proyecto.id === elegida && !filas.length) return { proyecto };
    }
  });
  // Se queda en el proyecto que se está viendo aunque cambie de estado y de lugar en la lista.
  $effect(() => {
    if (abierta || !tareasUI.cargado) return;
    elegida = vista.grupos[0]?.filas[0].tarea.id ?? vista.sinTareas[0]?.id;
  });
  let primera = $state(true);
  $effect(() => { if (elegida) untrack(() => { queueMicrotask(() => { primera = false; }); }); });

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
  function abrir(proyecto: string, tarea: string, fase: string | null = null) {
    abrirPestanaTarea(tarea);
    recordarPestana(tarea, 'fases');
    abrirTareaTablero(proyecto, tarea, fase);
  }
  const abrirProyecto = (id: string) => navegacionPrincipal.irProyecto(id);
  function menu(id: string, evento: MouseEvent) {
    void menuEntidad(evento, {
      tipo: 'proyecto', abrir: () => abrirProyecto(id), ruta: proyectos.lista.find(p => p.id === id)?.repo,
      urlGithub: chats.contextos[id]?.importacion?.url,
    });
  }
  function limpiar() { filtro = 'todas'; busqueda = ''; }
</script>

<script lang="ts" module>
  const memoriaFases = memoriaHoy<PortadaHoy>();
</script>

<div class="fases-escritorio" aria-busy={cargando}>
  {#if proyectos.error || tareasUI.error}<p class="aviso-fases" role="alert">No se pudo actualizar el tablero.{proyectos.lista.length ? ' Se muestran los últimos datos disponibles.' : ''}</p>{/if}
  {#if cargando}<p class={proyectos.lista.length ? 'sr-only' : 'aviso-fases'} role="status">Actualizando proyectos y tareas…</p>{/if}
  {#if avisoGuardado}<p class="aviso-fases" role="status">{avisoGuardado}</p>{/if}
  {#if !proyectos.lista.length}
    {#if !cargando}
      <section class="sin-proyectos" role="status">
        <FiguraProyecto lados={ladosTarea([])} tamano={220} />
        <h2>{proyectos.error ? 'No se pudo confirmar si hay proyectos.' : proyectos.cargado ? 'Todavía no hay proyectos.' : 'Los proyectos aún no se han cargado.'}</h2>
        {#if proyectos.error && !reintentar}<p>Reintenta la carga desde Proyectos.</p>
        {:else if proyectos.cargado && !proyectos.error}<p>Contale a Quimera qué querés construir y acá vas a ver cada fase.</p>{/if}
        {#if proyectos.error && reintentar}<button type="button" onclick={reintentar}>Reintentar</button>
        {:else if !proyectos.cargado}<button type="button" onclick={() => irSeccion('lista-proyectos')}>Abrir lista de proyectos</button>
        {:else if !proyectos.error && crear}<button type="button" onclick={crear}>Crear proyecto</button>{/if}
      </section>
    {/if}
  {:else}
    <div class="columnas-fases">
      <aside class="lista-fases" aria-label="Proyectos">
        <label class="busqueda-fases"><Icono nombre="buscar" tamano={16} /><span class="sr-only">Buscar por proyecto o tarea</span><input type="search" placeholder="Buscar proyecto o tarea" bind:value={busqueda} /></label>
        <div class="filtros-fases" role="group" aria-label="Filtrar tareas por estado">
          {#each filtrosConTareas(vista.resumen, filtro) as opcion (opcion.id)}
            <button type="button" aria-pressed={filtro === opcion.id} onclick={() => filtro = opcion.id}>{opcion.texto} {tareasUI.cargado ? vista.resumen[opcion.id] : ''}</button>
          {/each}
        </div>
        <div class="filas-fases" use:navegarFilas>
          {#if vista.grupos.length || vista.sinTareas.length}
            <ListaFases {vista} {resumidos} {elegida} {plegados} cargadas={tareasUI.cargado} alElegir={id => elegida = id} alPlegar={plegar} alAbrirProyecto={abrirProyecto} alMenu={menu} />
          {:else}
            <p class="sin-resultados" role="status">Sin tareas que coincidan. <button type="button" onclick={limpiar}>Limpiar filtros</button></p>
          {/if}
        </div>
      </aside>
      {#key elegida}
        <div class="detalle-fases">
          {#if abierta?.fila}
            {@const { fila, proyecto } = abierta}
            <DetalleFases {fila} nombre={proyecto.nombre} resumen={resumidos.get(fila.tarea.id)} entra={primera}
              alAbrirProyecto={() => abrirProyecto(proyecto.id)} alAbrirTarea={() => abrir(proyecto.id, fila.tarea.id)}
              alAbrirFase={fase => abrir(proyecto.id, fila.tarea.id, fase)} />
          {:else if abierta}
            <section class="sin-proyectos">
              <FiguraProyecto lados={ladosTarea([])} tamano={220} />
              <h2>{abierta.proyecto.nombre}</h2>
              <p>Este proyecto todavía no tiene fases.</p>
              <button type="button" onclick={() => abrirProyecto(abierta.proyecto.id)}>Abrir proyecto</button>
            </section>
          {/if}
        </div>
      {/key}
    </div>
  {/if}
</div>

<style>
  .fases-escritorio { container:fases / inline-size; display:flex; flex-direction:column; flex:1; min-height:0; block-size:100%; background:var(--hoy-fondo); color:var(--txt); }
  .aviso-fases { flex:none; margin:0; padding:10px 28px; color:var(--txt2); font-size:14px; }
  .columnas-fases { display:grid; grid-template-columns:clamp(280px, 30cqi, 400px) minmax(0, 1fr); flex:1; min-height:0; }
  .lista-fases { display:flex; flex-direction:column; min-width:0; min-height:0; padding:8px clamp(8px, 1.3cqi, 16px) 0; }
  .busqueda-fases { display:flex; align-items:center; gap:10px; flex:none; block-size:40px; padding:0 14px; border-radius:12px; background:var(--hoy-fila); color:var(--txt2); }
  .busqueda-fases:focus-within { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .busqueda-fases input { inline-size:100%; min-width:0; block-size:100%; padding:0; border:0; outline:none; background:transparent; box-shadow:none; color:var(--txt); font:inherit; font-size:15px; }
  .busqueda-fases input::placeholder { color:var(--txt2); opacity:1; }
  .filtros-fases { display:flex; flex-wrap:wrap; flex:none; gap:2px; padding:10px 0 8px; }
  .filtros-fases button { block-size:30px; min-height:30px; padding:0 9px; border-radius:15px; color:var(--txt2); font-size:13px; font-weight:600; font-variant-numeric:tabular-nums; white-space:nowrap; }
  .filtros-fases button:hover { color:var(--hoy-titulo); }
  .filtros-fases button[aria-pressed='true'] { background:var(--hoy-suave); color:var(--hoy-titulo); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .filas-fases { flex:1; min-height:0; overflow:auto; }
  .detalle-fases { container:detalle / inline-size; min-width:0; min-height:0; overflow:auto; }
  .sin-resultados { margin:0; padding:20px 12px; color:var(--txt2); font-size:15px; }
  .sin-resultados button { display:block; margin-top:8px; color:var(--hoy-titulo); font-weight:600; }
  .sin-proyectos { display:grid; place-content:center; justify-items:center; flex:1; min-block-size:100%; padding:24px 24px 60px; text-align:center; }
  .sin-proyectos h2 { margin:24px 0 0; color:var(--hoy-titulo); font-size:clamp(32px, 5cqi, 52px); font-weight:700; line-height:1.05; text-wrap:balance; }
  .sin-proyectos p { max-width:34em; margin:10px 0 0; color:var(--txt2); font-size:17px; }
  .sin-proyectos button { block-size:46px; margin-top:22px; padding:0 24px; border-radius:23px; background:var(--hoy-lleno); color:var(--hoy-sobre-lleno); font-size:16px; font-weight:650; }
  .sin-proyectos button:hover { background:var(--hoy-lleno-hover); }
  @container fases (max-width: 640px) {
    .columnas-fases { grid-template-columns:minmax(0, 1fr); grid-template-rows:minmax(150px, 40%) minmax(0, 1fr); }
  }
</style>
