<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { terminalesUI } from '$lib/modulos/terminal/estado.svelte';
  import { usarBitacora } from './bitacora.svelte';
  import { ultimaVerificacion } from './actividadModelo';
  import { cargarSeccion } from './cargadoresSecciones';
  import SuperficieSeccion from './SuperficieSeccion.svelte';
  import SeccionDiferida from './SeccionDiferida.svelte';
  import type { Seccion } from '$lib/estado/navegacion.svelte';
  import { abrirPaletaDesde, proyectos, tareasVisibles, usarNavegacion } from '$lib/estado';
  import { acordeonesIniciales, grupoDe, gruposEspacio, gruposNavegacion, pestanaRecordada, seccionDeHoy, seccionFijada, ubicacionEspacio,
    type GrupoEspacio, type GrupoNavegacion, type VistaNavegacion } from './navegacionModelo';
  import { guardarAcordeon, preferenciasNavegacion } from './preferenciasNavegacion.svelte';
  import BarraPestanas from '$lib/ui/BarraPestanas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { abrirTerminal } from './accionesSeccion';
  import { abrirDesdeIcono } from '$lib/modulos/proyecto/movimientoProyecto';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import BarraLateral, { type FilaLateral, type SeccionLateral } from '$lib/ui/BarraLateral.svelte';
  import Hoy from '$lib/modulos/hoy/Hoy.svelte';
  import { agruparTareas, progresoProyecto } from '$lib/modulos/hoy/hoyModelo';
  import { observarAgentes } from '$lib/modulos/hoy/agentesActivos.svelte';
  import Lienzo from '$lib/modulos/lienzo/Lienzo.svelte';

  const navegacion = usarNavegacion();
  const { nav } = navegacion;
  const tareas = $derived(tareasVisibles());
  const grupos = $derived(agruparTareas(tareas));
  const avances = $derived(new Map([...grupos].map(([id, tareas]) => [id, progresoProyecto(tareas)])));
  const necesitan = $derived(tareas.filter(t => t.estado === 'necesita').length);
  const misiones = $derived([...new Set(tareas.flatMap(t => t.objetivo.tareas.flatMap(f => f.estado === 'en_curso' && f.mision ? [f.mision] : [])))].sort().join('\n'));
  const agentes = observarAgentes(() => !nav.proyecto && (mostrarHoy || nav.seccion === 'lienzo') && misiones ? misiones.split('\n') : []);
  const cantidadAgentes = $derived([...agentes.porMision.values()].reduce((total, activos) => total + activos.size, 0));

  let creando = $state(false);
  let creandoApp = $state(false);
  let cabecera = $state<HTMLElement>();
  const grupo = $derived(grupoDe(nav.seccion));
  const espacio = $derived(ubicacionEspacio(nav.seccion));
  const opcionAdicional = $derived(grupo.mas.find(p => p.id === nav.seccion));
  const pestanas = $derived(opcionAdicional ? [...grupo.pestanas, opcionAdicional] : grupo.pestanas);
  let puntero = false;
  let contenido: HTMLElement;
  const animar = () => puntero;
  const persistentes = ['bot-quimera', 'apps', 'notas', 'navegador', 'concentracion'] as const;
  let visitadas = $state<Seccion[]>([]);
  const destino = $derived(nav.proyecto ? `proyecto:${nav.proyecto}:${nav.tarea ?? ''}` : nav.seccion);
  const mostrarHoy = $derived(!nav.proyecto && (nav.seccion === 'hoy' || !!seccionDeHoy(nav.seccion)));
  const verificadas = $derived(tareas.filter(tarea => tarea.objetivo.estado === 'verificado'));
  const bitacora = usarBitacora(() => mostrarHoy ? verificadas : [], ultimaVerificacion);
  $effect(() => {
    const seccion = nav.seccion;
    untrack(() => {
      if (persistentes.some(id => id === seccion) && !visitadas.includes(seccion)) visitadas.push(seccion);
    });
  });
  $effect(() => {
    if (nav.seccion === 'terminal' && !terminalesUI.activa) untrack(() => abrirTerminal());
  });
  $effect(() => {
    void destino;
    void tick().then(() => {
      if (document.activeElement === document.body) contenido?.focus({ preventScroll: true });
    });
  });
  const nuevo = () => creando = true;
  const nuevaApp = () => creandoApp = true;
  const activa = $derived(nav.proyecto && preferenciasNavegacion.fijados.includes(nav.proyecto)
    ? `proyecto:${nav.proyecto}` : espacio?.hijo.id ?? grupo.id);
  const abiertos = $derived(acordeonesIniciales(preferenciasNavegacion.acordeones, nav.seccion));
  const filasEspacio = gruposEspacio.map(({ id, titulo, icono, pestanas, mas }) => ({ id, titulo, icono, hijos: [...pestanas, ...mas] }));
  const filasGrupo = (ids: GrupoNavegacion[]): FilaLateral[] => ids.map(id => {
    const fila = gruposNavegacion.find(g => g.id === id)!;
    return id === 'hoy' ? { ...fila, cantidad: necesitan, atencion: true } : fila;
  });
  const fijados = $derived(preferenciasNavegacion.fijados.flatMap<FilaLateral>(id => {
    const proyecto = proyectos.lista.find(p => p.id === id);
    if (proyecto) return [{ id: `proyecto:${id}`, titulo: proyecto.nombre,
      icono: 'maletin', avance: avances.get(id) ?? { hechas: 0, total: 0 } }];
    const opcion = seccionFijada(id);
    return opcion ? [{ ...opcion, id: `seccion:${id}`, destino: opcion.id }] : [];
  }));
  const secciones = $derived<SeccionLateral[]>([
    { filas: filasGrupo(['hoy', 'proyectos', 'bot-quimera']) },
    ...(fijados.length ? [{ titulo: 'Fijados', filas: fijados }] : []),
    { titulo: 'Espacio', filas: filasEspacio },
  ]);

  function seleccionar(id: string, evento: MouseEvent) {
    if (id.startsWith('seccion:')) {
      const opcion = seccionFijada(id.slice('seccion:'.length));
      if (opcion) navegacion.irSeccion(opcion.id);
      return;
    }
    if (id.startsWith('proyecto:')) {
      const proyecto = id.slice('proyecto:'.length);
      if (nav.proyecto !== proyecto || nav.tarea) {
        abrirDesdeIcono(nav, proyecto, evento, `[data-lateral-id="${CSS.escape(id)}"]`);
        navegacion.irProyecto(proyecto);
      } else navegacion.cerrarMenuMovil();
      return;
    }
    const grupo = gruposNavegacion.find(g => g.id === id);
    navegacion.irSeccion(grupo && !gruposEspacio.some(g => g.id === id)
      ? grupo.id === 'hoy' ? 'hoy' : pestanaRecordada(grupo.id, preferenciasNavegacion.pestanas) : id as VistaNavegacion);
  }

  function irPestana(id: string) { navegacion.irSeccion(id as VistaNavegacion); }
  function cambiarGrupo(id: string, abierto: boolean) { guardarAcordeon(id as GrupoEspacio, abierto, nav.seccion); }
</script>

<svelte:window onclickcapture={e => { puntero = e.detail > 0; }} onkeydowncapture={() => { puntero = false; }} />

{#snippet tituloCabecera()}
  {#if espacio}<span class="grupo-ruta">{grupo.titulo} / </span><span class="hijo-ruta">{espacio.hijo.titulo}</span>{:else}{grupo.titulo}{/if}
{/snippet}

{#snippet seccion(id: Seccion, visible: boolean, sesion?: string)}
  {@const vista = cargarSeccion(id)}
  {#if vista}
    <SuperficieSeccion {visible} {animar} {cabecera} titulo={grupo.titulo} ruta={espacio ? tituloCabecera : undefined}>
      {#if vista.soloFde && !authFde.usuario?.esFde}
        <p role="status" class="estado-escritorio">{AVISO_CONSULTOR}</p>
      {:else}
        <SeccionDiferida cargar={vista.cargar} mensajes={vista.mensajes} {visible} id={sesion} />
      {/if}
    </SuperficieSeccion>
  {/if}
{/snippet}

<BarraLateral {activa} {secciones} {seleccionar} {abiertos} {cambiarGrupo} alBuscar={abrirPaletaDesde} cuenta={authFde.usuario?.nombre}>
  <main id="seccion-activa" class="contenido" tabindex="-1" bind:this={contenido}>
    {#if !nav.proyecto && grupo.pestanas.length}
      {#key grupo.id}
        <div class="cabecera-grupo vista-escritorio">
          <div class="barra-grupo" bind:this={cabecera}>
            <header class="herramientas-escritorio titulo-respaldo"><h2>{@render tituloCabecera()}</h2></header>
          </div>
          {#if !espacio}
          <div class="navegacion-grupo">
            <BarraPestanas etiqueta={`Pestañas de ${grupo.titulo}`} filas={pestanas} activa={nav.seccion} seleccionar={irPestana} panel="panel-seccion" />
            {#if grupo.mas.length}
              <details class="popover-vista" use:plegable={{ popover: true }}>
                <summary class="control-vista icono-vista" aria-label={`Más opciones de ${grupo.titulo}`} title="Más opciones"><Icono nombre="ordenar" /></summary>
                <div class="contenido-popover-vista">
                  {#each grupo.mas as item (item.id)}
                    <button class="control-vista" data-cierra-popover aria-pressed={nav.seccion === item.id} onclick={() => irPestana(item.id)}>{item.titulo}</button>
                  {/each}
                </div>
              </details>
            {/if}
          </div>
          {/if}
        </div>
      {/key}
    {/if}
    <div class="cuerpo-seccion" id="panel-seccion" role={!nav.proyecto && !espacio && pestanas.some(p => p.id === nav.seccion) ? 'tabpanel' : undefined}
      aria-labelledby={!nav.proyecto && !espacio && pestanas.some(p => p.id === nav.seccion) ? `panel-seccion-${nav.seccion}` : undefined}>
      {#each visitadas as id (id)}
        {@render seccion(id, !nav.proyecto && nav.seccion === id)}
      {/each}
      {#each terminalesUI.solicitudes as sesion (sesion.clave)}
        {@render seccion('terminal', nav.seccion === 'terminal' && terminalesUI.activa === sesion.clave, sesion.clave)}
      {/each}
      {#if nav.proyecto}
        {#key destino}
          <SuperficieSeccion visible {animar}>
            <SeccionDiferida cargar={() => import('$lib/modulos/proyecto/Proyecto.svelte')}
              mensajes={['Abriendo proyecto…', 'No se pudo abrir el proyecto.']} visible />
          </SuperficieSeccion>
        {/key}
      {:else if mostrarHoy}
        <SuperficieSeccion visible {animar}>
          <Hoy {tareas} {avances} {verificadas} {bitacora} {nuevo} agentes={cantidadAgentes} cargandoAgentes={agentes.cargando}
            sinActualizar={agentes.sinActualizar} />
        </SuperficieSeccion>
      {:else if nav.seccion === 'lienzo' || nav.seccion === 'lista-proyectos'}
        {#key nav.seccion}
          <SuperficieSeccion visible {animar} {cabecera} titulo={grupo.titulo}>
            {#if nav.seccion === 'lienzo'}
              <Lienzo {grupos} {avances} agentes={agentes.porMision} {nuevo} {nuevaApp} />
            {:else}
              <SeccionDiferida cargar={() => import('$lib/modulos/proyecto/Lista.svelte')}
                mensajes={['Abriendo proyectos…', 'No se pudieron abrir los proyectos.']} visible />
            {/if}
          </SuperficieSeccion>
        {/key}
      {:else if nav.seccion !== 'terminal' && !persistentes.some(id => id === nav.seccion)}
        {#key nav.seccion}{@render seccion(nav.seccion, true)}{/key}
      {/if}
    </div>
  </main>
</BarraLateral>

<ModalCrearProyecto abierto={creando} alCerrar={() => creando = false} />
{#if creandoApp}<NuevaTarea abierto appEscritorio alCerrar={() => creandoApp = false} />{/if}

<style>
  .contenido { display:flex; flex-direction:column; flex:1; min-width:0; min-height:0; overflow:hidden; background:var(--fondo-degradado, var(--centro)); container:ventana / inline-size; }
  .cuerpo-seccion { flex:1; min-height:0; min-width:0; overflow:hidden; }
  .cabecera-grupo { flex:none; min-width:0; }
  .grupo-ruta { color:var(--txt3); }
  .hijo-ruta { color:var(--txt); }
  .barra-grupo:has(> :global(header:not(.titulo-respaldo))) .titulo-respaldo { display:none; }
  .navegacion-grupo { display:flex; align-items:center; padding-inline-end:6px; border-bottom:1px solid var(--linea); }
  .navegacion-grupo > :global([role='tablist']) { flex:1; min-width:0; border-bottom:0; }
</style>
