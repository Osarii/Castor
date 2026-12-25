<script lang="ts">
  import { rondas } from '../tablero/tableroModelo';
  import { contarTareasPendientes, estadoProyecto, ordenarProyectos, fasesDeLaTira } from './listaPaginaModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { abrirDesdeFila, abrirDesdeIcono } from './movimientoProyecto';
  import { apertura, desde, flip, fundirSeleccion, relleno, superficieTarjeta, type Movimiento } from '$lib/ui/movimiento';
  import { getContext, tick, untrack } from 'svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  import { ultimoIntegrado } from './cierre/recorridoModelo';
  const { nav, irTarea, irProyecto, irRecorrido } = usarNavegacion();
  const agregarProyecto = getContext<(() => void) | undefined>('quimera:agregar-proyecto');
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);

  import { chats, proyectos, tareasUI, tareasVisibles, abrirPestanaTarea, cargarProyectos } from '$lib/estado';
  // Si la carga falló (p. ej. el llavero no respondió con la Mac en reposo), se reintenta al volver a la app.
  function reintentarSiFallo() { if (proyectos.error && !proyectos.cargando && document.visibilityState === 'visible') void cargarProyectos(); }
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import TiraFasesProyecto from './TiraFasesProyecto.svelte';
  import AccionAbrirWeb from './cierre/AccionAbrirWeb.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { activarDesdeTexto } from '$lib/ui/tarjetaAccion';
  import { escalonarTarjetas } from '$lib/ui/movimiento/vista.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { agruparTareas } from '../hoy/hoyModelo';
  import { numeroCR } from '$lib/shell/navegacionModelo';

  type Tarea = ReturnType<typeof tareasVisibles>[number];
  let modalProyecto = $state(false), modalTarea = $state(false), sel = $state(0);
  let modalApp = $state(false);
  let busqueda = $state('');
  const todas = $derived(tareasVisibles());
  const grupos = $derived(agruparTareas(todas));
  const consulta = $derived(busqueda.trim().toLocaleLowerCase('es-CR'));
  const filas = $derived(consulta
    ? todas.filter((t) => `${t.titulo} ${t.proyecto.nombre}`.toLocaleLowerCase('es-CR').includes(consulta))
    : todas.filter((t) => t.estado === 'necesita' || t.estado === 'error'));
  const pendientes = $derived(contarTareasPendientes(todas));
  const fichas = $derived(proyectos.lista.map(p => {
    const tareas = rondas(grupos.get(p.id) ?? []);
    const cierre = ultimoIntegrado(tareas);
    return { p, tareas, cierre, estado: estadoProyecto(tareas, !!cierre) };
  }));
  const proyectosFiltrados = $derived(ordenarProyectos(fichas.filter(({ p, tareas }) => !consulta ||
    [p.nombre, ...tareas.map(t => t.titulo)].some(texto => texto.toLocaleLowerCase('es-CR').includes(consulta))), ficha => ficha.estado));
  $effect(() => { sel = Math.min(sel, Math.max(0, filas.length - 1)); });

  let lista = $state<HTMLElement>();
  let idsPrevios: string[] = [];
  let busquedaPrevia = '';
  let listaCargada = false;
  let reordenando: Movimiento | undefined;
  let entradas: Movimiento | undefined;
  $effect.pre(() => {
    const ids = filas.map(t => t.id), buscando = consulta;
    const cargada = proyectos.cargado && tareasUI.cargado;
    const nuevos = new Set(ids.filter(id => !idsPrevios.includes(id)));
    const cambio = ids.length !== idsPrevios.length || ids.some((id, i) => id !== idsPrevios[i]);
    const animar = cambio && cargada && listaCargada && !buscando && !busquedaPrevia;
    listaCargada = cargada; idsPrevios = ids; busquedaPrevia = buscando;
    if (!cambio) return;
    const anteriores = untrack(() => [...(lista?.querySelectorAll<HTMLElement>('[data-fila-atencion]') ?? [])]);
    if (!animar) { reordenando?.matar(); entradas?.matar(); return; }
    // FLIP mide la presentación que todavía ve el usuario antes del parche de Svelte.
    const movimiento = flip(anteriores, tick, { dur: .128 });
    const previo = reordenando;
    reordenando = movimiento;
    void tick().then(() => {
      previo?.matar();
      if (reordenando !== movimiento || nuevos.size > 3) return;
      const agregadas = [...(lista?.querySelectorAll<HTMLElement>('[data-fila-atencion]') ?? [])]
        .filter(el => nuevos.has(el.dataset.filaAtencion ?? ''));
      entradas = desde(agregadas, apertura.vars, { dur: .128 });
    });
  });
  $effect(() => () => { reordenando?.matar(); entradas?.matar(); });
  let menu = $state<DatosMenuTarea | null>(null);
  function abrirMenu(e: MouseEvent | KeyboardEvent, t: Tarea, el = e.currentTarget as HTMLElement) {
    const r = el.getBoundingClientRect(), m = e.type === 'contextmenu';
    e.preventDefault(); e.stopPropagation(); menu = { id: t.id, proyecto: t.proyecto.id, fijada: t.fijada, titulo: t.titulo, x: m ? (e as MouseEvent).clientX : r.left + 28, y: m ? (e as MouseEvent).clientY : r.bottom, origen: el };
  }
  function menuProyecto(e: MouseEvent | KeyboardEvent, proyecto: (typeof proyectos.lista)[number]) {
    e.preventDefault();
    const origen = e.currentTarget as HTMLElement;
    const rect = origen.getBoundingClientRect();
    const contextual = e instanceof MouseEvent && e.type === 'contextmenu';
    menu = { tipo: 'proyecto', id: '', proyecto: proyecto.id, titulo: proyecto.nombre, fijada: false,
      tareas: (grupos.get(proyecto.id) ?? []).map(t => t.id), origen,
      x: contextual ? e.clientX : rect.left, y: contextual ? e.clientY : rect.bottom };
  }
  function abrir(t: Tarea, pestana: 'chat' | 'fases' | 'diff' | 'diseno' = tareasUI.pestanas[t.id] ?? 'chat', evento?: MouseEvent) {
    abrirDesdeFila(nav, t.id, evento, true, 'lista-proyectos');
    abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, pestana);
  }
  function teclas(e: KeyboardEvent) {
    if (!visible() || e.defaultPrevented) return;
    if (menu || modalProyecto || modalTarea || tareasUI.buscarAbierto || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.closest('input, textarea, select, [contenteditable], button:not(.fila), a')) return;
    if (!filas.length) return;
    const botones = lista?.querySelectorAll<HTMLButtonElement>('.fila');
    if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
      const fila = botones?.[sel];
      if (fila) { fila.focus(); abrirMenu(e, filas[sel], fila); }
      return;
    }
    if (e.key === 'j' || e.key === 'ArrowDown') sel = Math.min(sel + 1, filas.length - 1);
    else if (e.key === 'k' || e.key === 'ArrowUp') sel = Math.max(sel - 1, 0);
    else if (e.key === 'Enter') { abrir(filas[sel]); e.preventDefault(); return; }
    else return;
    e.preventDefault();
    botones?.[sel]?.focus();
  }
</script>

<svelte:window onkeydown={teclas} onfocus={reintentarSiFallo} />
<svelte:document onvisibilitychange={reintentarSiFallo} />

<section class="trabajo vista-escritorio" aria-label="Proyectos"
  use:escalonarTarjetas={{ pantalla: 'lista-proyectos', lista: proyectos.cargado && (proyectos.lista.length > 0 || tareasUI.cargado), visible: visible() }}>
  <PaginaHerramienta titulo="Proyectos" soloBarra>
    {#snippet principal()}
    <button class="control-vista primaria-vista" use:relleno onclick={() => modalProyecto = true}><EtiquetaRodante>Nuevo proyecto</EtiquetaRodante></button>
    {/snippet}
  </PaginaHerramienta>
  <PaginaHerramienta sinEntrada expandir ocupado={proyectos.cargando || tareasUI.cargando} medirDesplazamiento="Desplazar Todos los proyectos">
    <div class="acciones-lista">
    {#if agregarProyecto}<button class="control-vista" onclick={agregarProyecto}>Agregar proyecto existente…</button>{/if}
    {#if proyectos.lista.length}
      <label class="entrada buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar proyectos y tareas" placeholder="Buscar proyectos y tareas" bind:value={busqueda} /></label>
      <button class="control-vista agregar" title="Nueva tarea" onclick={() => modalTarea = true}><Icono nombre="mas" /><span>Nueva tarea</span></button>
    {/if}
    <button class="control-vista" onclick={() => modalApp = true}>Nueva app</button>
    </div>
    {#snippet metricas()}
      {#if pendientes}<TarjetaMetrica etiqueta="Tareas que te necesitan" valor={pendientes} />{/if}
    {/snippet}
    {#if tareasUI.error}<EstadoVacio tipo="error" titulo="No se pudo actualizar el estado" detalle="Se muestra lo último que se cargó." />{/if}
    {#if !proyectos.lista.length || proyectos.error || (consulta && !filas.length && !proyectosFiltrados.length)}
    <Tarjeta>
    {#if proyectos.error}
      <EstadoVacio tipo="error" titulo="No se pudieron cargar los proyectos" detalle={proyectos.error.mensaje}>
        <button class="control-vista" disabled={proyectos.cargando} onclick={() => void cargarProyectos()}>{proyectos.cargando ? 'Cargando…' : 'Reintentar'}</button>
      </EstadoVacio>
    {:else if !proyectos.cargado && !proyectos.lista.length}
      <EstadoVacio tipo="cargando" titulo="Cargando proyectos…" />
    {:else if !proyectos.lista.length}
      <EstadoVacio icono="maletin" titulo="Todavía no hay proyectos" detalle="Crea un proyecto para organizar las tareas de un repositorio.">
        <button class="control-vista" onclick={() => modalProyecto = true}>Crear proyecto</button>
      </EstadoVacio>
    {:else if consulta && !filas.length && !proyectosFiltrados.length}
      <EstadoVacio icono="buscar" titulo="Sin coincidencias">
        <button class="control-vista" onclick={() => busqueda = ''}>Limpiar búsqueda</button>
      </EstadoVacio>
    {/if}
    </Tarjeta>
    {/if}
    {#if proyectos.lista.length}
      {#if filas.length}
        <Tarjeta titulo={consulta ? 'Tareas' : 'Te necesita'}>
          <ul bind:this={lista}>
            {#each filas as t, i (t.id)}
              <li class="aviso tarjeta-accion" data-fila-atencion={t.id} data-origen-tarea={t.id} data-entrada-tarjeta class:activa-vista={i === sel} use:superficieTarjeta use:fundirSeleccion={i === sel}>
                <button class="fila abrir-tarjeta" onclick={(evento) => abrir(t, undefined, evento)} onfocus={() => (sel = i)} oncontextmenu={(e) => { sel = i; abrirMenu(e, t); }}>
                  <IconoEstado estado={t.estado} />
                  <strong title={t.titulo}>{t.titulo}</strong>
                  <small title={resumenTarea(t.objetivo, t.estado)}>{t.proyecto.nombre} · {resumenTarea(t.objetivo, t.estado)}</small>
                  <span class="flecha-tarjeta" aria-hidden="true">↗</span>
                </button>
                {#if t.estado === 'necesita'}<button class="control-vista revisar" onclick={(evento) => abrir(t, 'fases', evento)}>Revisar</button>{/if}
                <button class="control-vista icono-vista mas-acciones" aria-label="Acciones de {t.titulo}" aria-haspopup="menu" aria-expanded={menu?.id === t.id} onclick={(e) => { sel = i; abrirMenu(e, t); }}><Icono nombre="ordenar" /></button>
              </li>
            {/each}
          </ul>
        </Tarjeta>
      {/if}
      {#if proyectosFiltrados.length}
        <ul class="proyectos" aria-label="Todos los proyectos" use:navegarFilas>
          {#each proyectosFiltrados as { p, tareas, cierre, estado } (p.id)}
            {@const importado = chats.contextos[p.id]?.importacion}
            {@const cantidad = tareas.reduce((n, t) => n + t.objetivo.tareas.length, 0)}
            {@const detalle = [importado && (importado.origen.tipo === 'github' ? 'GitHub' : 'Carpeta'), gitProyecto[p.id]?.rama ?? importado?.rama, `${numeroCR.format(cantidad)} ${cantidad === 1 ? 'fase' : 'fases'} · ${tareas.length} ${tareas.length === 1 ? 'ronda' : 'rondas'}`].filter(Boolean).join(' · ')}
            <li class="proyecto tarjeta-accion" data-urgencia={estado.orden} data-entrada-tarjeta use:superficieTarjeta use:activarDesdeTexto>
              <div class="cabecera-proyecto">
                <button class="nombre abrir-tarjeta" data-fila data-proyecto-lista={p.id} onclick={e => {
                  abrirDesdeIcono(nav, p.id, e, `[data-proyecto-lista="${CSS.escape(p.id)}"]`, 'lista-proyectos');
                  irProyecto(p.id);
                }} oncontextmenu={e => menuProyecto(e, p)} onkeydown={e => {
                  if (e.key === 'ContextMenu' || e.shiftKey && e.key === 'F10') menuProyecto(e, p);
                }}><Icono nombre="maletin" tamano={16} /><strong>{p.nombre}</strong><span class="flecha-tarjeta" aria-hidden="true">↗</span></button>
                <span class="estado-proyecto">
                  {#if estado.orden === 1}<PuntoAgente estado="Trabajando" animar={visible()} />{/if}{estado.texto}
                </span>
                <button class="control-vista icono-vista" aria-label={`Opciones de ${p.nombre}`} aria-haspopup="menu"
                  aria-expanded={menu?.tipo === 'proyecto' && menu.proyecto === p.id} onclick={e => menuProyecto(e, p)}><Icono nombre="ordenar" /></button>
              </div>
              <small class="detalle-proyecto seleccionable">{detalle}</small>
              <TiraFasesProyecto proyecto={p.id} multiple={tareas.length > 1} fases={fasesDeLaTira(tareas)} />
              {#if cierre}
                <div class="acciones-proyecto">
                  <button class="control-vista" onclick={() => irRecorrido(p.id)}>Ver recorrido</button>
                  {#key cierre.id}<AccionAbrirWeb objetivo={cierre.id} proyecto={p.id} />{/key}
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
    <ComoFunciona><p>La lista muestra las tareas que requieren revisión y el avance de cada proyecto.</p></ComoFunciona>
  </PaginaHerramienta>
</section>

<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => (modalProyecto = false)} />
<MenuTarea {menu} alCerrar={() => (menu = null)} />
{#if modalApp}<NuevaTarea abierto appEscritorio alCerrar={() => modalApp = false} />{/if}
<NuevaTarea abierto={modalTarea} alCerrar={() => (modalTarea = false)} />

<style>
  ul.proyectos { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,255px),1fr)); gap:10px; border:0; background:none; overflow:visible; }
  .proyecto { display:grid; align-content:start; gap:7px; min-width:0; padding:10px; border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:var(--r-md); }
  .cabecera-proyecto,.acciones-proyecto { display:flex; align-items:center; flex-wrap:wrap; gap:6px; }
  .nombre { display:flex; align-items:center; justify-content:start; flex:1; gap:7px; min-width:0; min-height:28px; text-align:start; }
  .nombre :global(svg) { flex:none; }
  .nombre strong { overflow-wrap:anywhere; }
  .estado-proyecto,.detalle-proyecto { color:var(--txt2); font-size:var(--f-sec); }
  [data-urgencia='0'] .estado-proyecto { color:var(--atn); }
  [data-urgencia='1'] .estado-proyecto { display:flex; align-items:center; color:var(--txt2); }
  .acciones-lista { display:flex; align-items:center; flex-wrap:wrap; gap:6px; }
  .trabajo { display:flex; flex-direction:column; height:100%; container:trabajo / inline-size; }
  .buscar { flex:0 1 260px; height:28px; min-width:60px; border-radius:7px; background:var(--segmento-fondo); border-color:transparent; }
  .buscar :global(.ic) { width:14px; height:14px; flex:none; }
  ul { list-style:none; margin:0; padding:0; border:1px solid var(--linea); border-radius:12px; background:color-mix(in srgb, var(--panel) 45%, transparent); overflow:hidden; }
  .aviso { display:flex; align-items:center; gap:6px; min-width:0; padding-inline-end:6px; }
  .aviso + .aviso { border-top:1px solid var(--linea); }
  .fila { display:grid; grid-template-columns:auto minmax(0, auto) minmax(0, 1fr) auto; align-items:center; gap:10px; flex:1; min-width:0; min-height:40px; padding:0 12px; border:0; border-radius:0; background:transparent; color:var(--txt); text-align:left; translate:none!important; }
  .fila :global(.estado) { width:14px; height:14px; }
  .fila strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:var(--f-base); font-weight:600; }
  .fila small { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; color:var(--txt3); font-size:var(--f-sec); }
  .revisar { flex:none; min-height:26px; padding:0 12px; }
  .mas-acciones { flex:none; min-height:26px!important; width:26px!important; opacity:0;  }
  .aviso:hover .mas-acciones, .aviso:focus-within .mas-acciones, .mas-acciones[aria-expanded='true'] { opacity:1; }
  @media (hover:none) { .mas-acciones { opacity:1; } }
  @container trabajo (max-width:560px) {
    .fila { grid-template-columns:auto minmax(0, 1fr) auto; }
    .fila small { display:none; }
    .agregar span { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
  }
  @media (any-pointer:coarse) { .buscar { height:44px; } .fila { min-height:44px; } }
</style>
