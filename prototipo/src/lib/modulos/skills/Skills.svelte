<script lang="ts">
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { tick, untrack } from 'svelte';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { desde, duraciones } from '$lib/ui/movimiento';
  import { nav, proyectos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import CabeceraBiblioteca from './CabeceraBiblioteca.svelte';
  import InstaladosBiblioteca from './InstaladosBiblioteca.svelte';
  import ModalActivarReforzado from './ModalActivarReforzado.svelte';
  import ModalAprobacionInstalacion from './ModalAprobacionInstalacion.svelte';
  import ModalAprobacionReforzada from './ModalAprobacionReforzada.svelte';
  import SkillsLocalesBiblioteca from './SkillsLocalesBiblioteca.svelte';
  import ReforzadosBiblioteca from './ReforzadosBiblioteca.svelte';
  import EstadoPapeleraBiblioteca from './EstadoPapeleraBiblioteca.svelte';
  import PortadaBiblioteca from './PortadaBiblioteca.svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { resolverProyectoDestino, type ContextoInstalacionUi, type ElementoInstalado, type PropuestaInstalacion, type ProyectoDestino, type RespuestaInstalados } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import { respuestaDelProyecto } from './proyectoRespuesta';
  import type { ContextoReforzadoUi, ElementoReforzado, PropuestaReforzada, RespuestaReforzados } from './reforzadoModelo';
  import { servicioReforzado } from './reforzadoServicio';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import { estadoPapeleraBiblioteca } from './papeleraBiblioteca.svelte';
  import type { OrigenCopia } from './seguridadBibliotecaModelo';

  type SeccionPanel = 'portada' | 'catalogo' | 'rankings' | 'empresas' | 'instalados' | 'reforzados' | 'github' | 'locales';
  const enTauri = esEntornoTauri();
  let seccion = $state<SeccionPanel>('portada');
  let cuerpoBiblioteca: HTMLElement;
  $effect(() => { if (interfaz.skill) seccion = 'catalogo'; });
  let visitadas = $state<SeccionPanel[]>([]);
  $effect(() => {
    const activa = seccion;
    return despuesDePintar(() => { if (!visitadas.includes(activa)) visitadas = [...visitadas, activa]; });
  });
  let totalLocales = $state<number>();
  const papelera = estadoPapeleraBiblioteca();
  let seleccionManualId = $state<string | null>(null);

  let respuestaInstalados = $state<RespuestaInstalados | null>(null);
  let cargandoInstalados = $state(false);
  let errorInstalados = $state('');
  let preparandoId = $state<string | null>(null);
  let propuestaActiva = $state<PropuestaInstalacion | null>(null);
  let focoInstaladoId = $state<string | null>(null);
  let respuestaReforzados = $state<RespuestaReforzados | null>(null);
  let cargandoReforzados = $state(false);
  let errorReforzados = $state('');
  let preparandoRefId = $state<string | null>(null);
  let propuestaRefActiva = $state<PropuestaReforzada | null>(null);
  let activarObjetivo = $state<ElementoReforzado | null>(null);
  let focoRefId = $state<string | null>(null);

  let errorInstalacion = $state('');
  let avisoInstalacion = $state('');
  let desactivandoId = $state<string | null>(null);
  let turnoInstalados = 0;
  let turnoReforzados = 0;
  const listaProyectos = $derived<ProyectoDestino[]>(
    proyectos.lista.map(p => ({ id: p.id, nombre: p.nombre })),
  );
  const proyectoActivo = $derived(
    resolverProyectoDestino(listaProyectos, nav.proyecto, seleccionManualId),
  );
  /** Las skills se instalan una vez para todo Quimera y cada proyecto marca cuáles usa; MCPs y plugins siguen por proyecto. */
  const destinoSkills: ProyectoDestino = { id: 'equipo', nombre: 'todo Quimera' };
  const repoActivo = $derived(proyectos.lista.find(p => p.id === proyectoActivo?.id)?.repo ?? null);
  const instaladosActuales = $derived(respuestaDelProyecto(respuestaInstalados, destinoSkills));
  const bloqueadas = $derived([
    ...(instaladosActuales?.revisiones ?? []).filter(copia => copia.bloqueada).map(copia => ({ copia, origen: 'instalada' as const })),
    ...papelera.revisionesLocales.filter(copia => copia.bloqueada).map(copia => ({ copia, origen: 'local' as const })),
  ]);
  const reforzadosActuales = $derived(respuestaDelProyecto(respuestaReforzados, proyectoActivo));
  const instaladosPorId = $derived(
    Object.fromEntries(
      (instaladosActuales?.elementos ?? []).map(el => [el.id, el]),
    ) as Record<string, ElementoInstalado>,
  );
  const reforzadosPorId = $derived(
    Object.fromEntries(
      (reforzadosActuales?.elementos ?? []).map(el => [el.id, el]),
    ) as Record<string, ElementoReforzado>,
  );

  async function cargarInstalados(proyectoId: string = destinoSkills.id) {
    const actual = ++turnoInstalados;
    cargandoInstalados = true; errorInstalados = '';
    try {
      const datos = await servicioInstalacion().listarInstalados(proyectoId);
      if (actual === turnoInstalados) respuestaInstalados = datos;
    } catch (e) {
      if (actual === turnoInstalados) {
        respuestaInstalados = null;
        errorInstalados = limpiarErrorBiblioteca(e, 'No se pudo cargar «Mis instalados».');
      }
    } finally {
      if (actual === turnoInstalados) cargandoInstalados = false;
    }
  }

  function desinstalar(origen: OrigenCopia, id: string) {
    const destino = origen === 'instalada' ? destinoSkills.id : proyectoActivo?.id ?? null;
    void papelera.desinstalar(origen, id, destino, repoActivo, async () => {
      await cargarInstalados();
    });
  }

  async function cargarReforzados(proyectoId: string | null = proyectoActivo?.id ?? null) {
    const actual = ++turnoReforzados;
    if (!proyectoId) {
      respuestaReforzados = null; errorReforzados = ''; cargandoReforzados = false;
      return;
    }
    cargandoReforzados = true; errorReforzados = '';
    try {
      const datos = await servicioReforzado().listarReforzados(proyectoId);
      if (actual === turnoReforzados && proyectoActivo?.id === proyectoId) respuestaReforzados = datos;
    } catch (e) {
      if (actual === turnoReforzados) {
        errorReforzados = limpiarErrorBiblioteca(e, 'No se pudo cargar «MCPs y plugins».');
      }
    } finally {
      if (actual === turnoReforzados) cargandoReforzados = false;
    }
  }

  $effect(() => {
    const proyectoId = proyectoActivo?.id ?? null;
    untrack(() => {
      errorInstalacion = ''; avisoInstalacion = '';
      activarObjetivo = null;
      if (enTauri) {
        void cargarInstalados();
        void cargarReforzados(proyectoId);
      }
    });
  });

  async function solicitarInstalacion(id: string, esActualizacion: boolean) {
    if (esActualizacion && !instaladosPorId[id]) return;
    if (preparandoId || preparandoRefId) return;
    preparandoId = id; errorInstalacion = ''; avisoInstalacion = '';
    try {
      propuestaActiva = await servicioInstalacion().prepararInstalacion(destinoSkills.id, id, {
        proyectoNombre: destinoSkills.nombre,
        forzarCatalogo: esActualizacion,
      });
    } catch (e) {
      errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudieron descargar los archivos para revisar la instalación.');
    } finally {
      preparandoId = null;
    }
  }

  async function solicitarReforzado(id: string, esActualizacion: boolean) {
    if (!proyectoActivo) { errorInstalacion = 'Crea o selecciona un proyecto antes de revisar MCPs o plugins.'; return; }
    if (esActualizacion && !reforzadosPorId[id]) return;
    if (preparandoId || preparandoRefId) return;
    preparandoRefId = id; errorInstalacion = ''; avisoInstalacion = '';
    try {
      propuestaRefActiva = await servicioReforzado().prepararReforzado(proyectoActivo.id, id, {
        proyectoNombre: proyectoActivo.nombre,
        forzarCatalogo: esActualizacion,
      });
    } catch (e) {
      errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudieron analizar los archivos del MCP o plugin.');
    } finally {
      preparandoRefId = null;
    }
  }

  function alAprobarInstalacion(instalado: ElementoInstalado) {
    const fueAct = propuestaActiva?.esActualizacion === true;
    propuestaActiva = null;
    avisoInstalacion = fueAct
      ? `Se actualizó «${instalado.name}» en ${destinoSkills.nombre}.`
      : `Se instaló «${instalado.name}» en ${destinoSkills.nombre}.`;
    if (seccion === 'instalados') focoInstaladoId = instalado.id;
    void cargarInstalados();
  }

  function alAprobarReforzado(instalado: ElementoReforzado) {
    const fueAct = propuestaRefActiva?.esActualizacion === true;
    propuestaRefActiva = null;
    avisoInstalacion = fueAct
      ? `Se actualizó «${instalado.name}» en estado apagado. Actívalo con segunda confirmación si deseas usarlo.`
      : `Se guardó «${instalado.name}» apagado por defecto en ${proyectoActivo?.nombre ?? 'el proyecto'}.`;
    if (seccion === 'reforzados') focoRefId = instalado.id;
    if (proyectoActivo) void cargarReforzados(proyectoActivo.id);
  }

  function alActivadoReforzado(activado: ElementoReforzado) {
    activarObjetivo = null;
    avisoInstalacion = `Se activó «${activado.name}» en ${proyectoActivo?.nombre ?? 'el proyecto'} (solo implementador de Claude dentro del aislamiento).`;
    if (proyectoActivo) void cargarReforzados(proyectoActivo.id);
  }

  async function desactivarReforzado(id: string) {
    const proyecto = proyectoActivo;
    if (!proyecto || !reforzadosPorId[id] || desactivandoId) return;
    desactivandoId = id;
    try {
      const el = await servicioReforzado().desactivarReforzado(proyecto.id, id);
      if (proyectoActivo?.id !== proyecto.id) return;
      avisoInstalacion = `Se desactivó «${el.name}» en ${proyecto.nombre}.`;
      await cargarReforzados(proyecto.id);
    } finally { desactivandoId = null; }
  }

  async function quitarElemento(id: string) {
    if (!instaladosPorId[id]) return;
    const quitado = await servicioInstalacion().quitarInstalado(destinoSkills.id, id);
    if (quitado) avisoInstalacion = `Se quitó el elemento de ${destinoSkills.nombre}.`;
    await cargarInstalados();
  }

  async function quitarReforzado(id: string) {
    const proyecto = proyectoActivo;
    if (!proyecto || !reforzadosPorId[id]) return;
    const quitado = await servicioReforzado().quitarReforzado(proyecto.id, id);
    if (proyectoActivo?.id !== proyecto.id) return;
    if (quitado) avisoInstalacion = `Se quitó el MCP o plugin de ${proyecto.nombre}.`;
    await cargarReforzados(proyecto.id);
  }

  function abrirEnInstalados(id: string) {
    focoInstaladoId = id; seccion = 'instalados';
    if (!respuestaInstalados && !cargandoInstalados) void cargarInstalados();
  }

  function abrirEnReforzados(id: string) {
    focoRefId = id; seccion = 'reforzados';
    if (proyectoActivo && !respuestaReforzados && !cargandoReforzados) void cargarReforzados(proyectoActivo.id);
  }

  function cambiarSeccion(nueva: SeccionPanel, evento: MouseEvent) {
    if (nueva === seccion) return;
    seccion = nueva;
    if (evento.detail) void tick().then(() => {
      if (seccion === nueva && cuerpoBiblioteca?.isConnected) desde(cuerpoBiblioteca, { opacidad: 0 }, { dur: duraciones.control, fundirReducido: true });
    });
    if (nueva === 'instalados' && !respuestaInstalados && !cargandoInstalados) void cargarInstalados();
    if (nueva === 'reforzados' && proyectoActivo && !respuestaReforzados && !cargandoReforzados) void cargarReforzados(proyectoActivo.id);
  }

  const contextoReforzado = $derived<ContextoReforzadoUi>({
    proyecto: proyectoActivo,
    reforzadosPorId,
    preparandoId: preparandoRefId,
    alSolicitarRevision: (id, esAct) => { void solicitarReforzado(id, esAct); },
    alSolicitarActivacion: (el) => { activarObjetivo = el; },
    alDesactivar: (id) => {
      void desactivarReforzado(id).catch((e) => {
        errorInstalacion = limpiarErrorBiblioteca(e, 'No se pudo desactivar el MCP o plugin.');
      });
    },
    alVerReforzado: abrirEnReforzados,
  });

  const contextoInstalacion = $derived<ContextoInstalacionUi>({
    proyecto: destinoSkills,
    instaladosPorId,
    preparandoId,
    alSolicitarInstalacion: (id, esAct) => { void solicitarInstalacion(id, esAct); },
    alVerInstalado: abrirEnInstalados,
    reforzado: contextoReforzado,
  });
</script>
<section class="panel-skills" aria-label="Skills y plugins">
  <CabeceraBiblioteca
    {seccion}
    {listaProyectos}
    {proyectoActivo}
    alCambiarSeccion={cambiarSeccion}
    alSeleccionarProyecto={(id) => { seleccionManualId = id; }}
  >
    {#snippet avisos()}
      {#if errorInstalacion}
        <div class="aviso-biblioteca error" role="alert">
          <Icono nombre="alerta" tamano={18} />
          <div class="aviso-texto"><strong>No se pudo preparar la revisión</strong><span>{errorInstalacion}</span></div>
          <BotonPagina variante="discreto" tamano="fila" onclick={() => { errorInstalacion = ''; }}>Cerrar</BotonPagina>
        </div>
      {/if}

      {#if avisoInstalacion}
        <div class="aviso-biblioteca exito" role="status">
          <Icono nombre="hecho" tamano={18} />
          <div class="aviso-texto"><strong>Biblioteca actualizada</strong><span>{avisoInstalacion}</span></div>
          <BotonPagina variante="discreto" tamano="fila" onclick={() => { avisoInstalacion = ''; }}>Cerrar</BotonPagina>
        </div>
      {/if}

      <EstadoPapeleraBiblioteca mensaje={papelera.mensaje} error={papelera.error} />
    {/snippet}
    {#snippet portada()}
      <PortadaBiblioteca {enTauri} instaladas={instaladosActuales?.elementos.length}
        reforzados={reforzadosActuales?.elementos.length} locales={totalLocales}
        errorInventario={errorInstalados || errorReforzados}
        alReintentarInventario={() => { void cargarInstalados(); void cargarReforzados(); }}
        alCatalogo={e => cambiarSeccion('catalogo', e)} alRankings={e => cambiarSeccion('rankings', e)}
        contexto={contextoInstalacion} {bloqueadas} desinstalando={papelera.ocupada}
        alDesinstalar={desinstalar}
        recientes={[...(instaladosActuales?.elementos ?? [])].sort((a, b) => b.actualizadoEn - a.actualizadoEn).slice(0, 6)}
        alVerInstalado={abrirEnInstalados} />
    {/snippet}
    <div class="biblioteca-seccion" bind:this={cuerpoBiblioteca}>
      <SkillsLocalesBiblioteca proyectoId={proyectoActivo?.id ?? null} repo={repoActivo}
        visible={seccion === 'locales'} {enTauri} desinstalando={papelera.ocupada} revisionLocales={papelera.revisionLocales}
        alDesinstalar={id => desinstalar('local', id)}
        bind:revisiones={papelera.revisionesLocales} bind:totalDetectadas={totalLocales} />

      {#if seccion !== 'portada' && !visitadas.includes(seccion)}
        <p role="status" class="estado-carga">Abriendo sección…</p>
      {/if}

      {#if visitadas.includes('catalogo')}
        <div class="panel-seccion" hidden={seccion !== 'catalogo'}>
          {#await import('./CatalogoBiblioteca.svelte')}<p role="status" class="estado-carga">Abriendo catálogo…</p>
          {:then modulo}<modulo.default alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion}
            alActualizar={() => { void cargarInstalados(); papelera.reescanear(); }} />
          {:catch}<p role="alert" class="estado-error">No se pudo abrir el catálogo.</p>{/await}
        </div>
      {/if}
      {#if visitadas.includes('rankings')}
        <div class="panel-seccion" hidden={seccion !== 'rankings'}>
          {#await import('./RankingsBiblioteca.svelte')}<p role="status" class="estado-carga">Abriendo rankings…</p>
          {:then modulo}<modulo.default alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion} />
          {:catch}<p role="alert" class="estado-error">No se pudieron abrir los rankings.</p>{/await}
        </div>
      {/if}
      {#if seccion === 'empresas' && visitadas.includes('empresas')}
        <div class="panel-seccion">
          {#await import('./EmpresasBiblioteca.svelte')}<p role="status" class="estado-carga">Abriendo empresas…</p>
          {:then modulo}<modulo.default alIrAGithub={() => { seccion = 'github'; }} {contextoInstalacion} />
          {:catch}<p role="alert" class="estado-error">No se pudieron abrir las empresas.</p>{/await}
        </div>
      {/if}
      {#if seccion === 'instalados' || visitadas.includes('instalados')}
        <div class="panel-seccion" hidden={seccion !== 'instalados'}>
          <InstaladosBiblioteca
            proyecto={destinoSkills}
            respuesta={instaladosActuales}
            cargando={cargandoInstalados}
            error={enTauri ? errorInstalados : 'Abre Quimera de escritorio para leer las instalaciones.'}
            {preparandoId} focoId={focoInstaladoId}
            alRecargar={() => { void cargarInstalados(); }}
            alSolicitarActualizacion={(id) => { void solicitarInstalacion(id, true); }}
            alQuitarElemento={quitarElemento}
            desinstalando={papelera.ocupada}
            alDesinstalar={id => desinstalar('instalada', id)}
            alIrACatalogo={() => { seccion = 'catalogo'; }}
            alLimpiarFoco={() => { focoInstaladoId = null; }}
          />
        </div>
      {/if}
      {#if seccion === 'reforzados' || visitadas.includes('reforzados')}
        <div class="panel-seccion" hidden={seccion !== 'reforzados'}>
          <ReforzadosBiblioteca
            proyecto={proyectoActivo}
            respuesta={reforzadosActuales}
            cargando={cargandoReforzados}
            error={enTauri ? errorReforzados : 'Abre Quimera de escritorio para leer los MCPs y plugins del proyecto.'}
            preparandoId={preparandoRefId} focoId={focoRefId}
            alRecargar={() => { void cargarReforzados(); }}
            alSolicitarActualizacion={(id) => { void solicitarReforzado(id, true); }}
            alSolicitarActivacion={(el) => { activarObjetivo = el; }}
            alDesactivar={desactivarReforzado}
            alQuitarElemento={quitarReforzado}
            alIrACatalogo={() => { seccion = 'catalogo'; }}
            alLimpiarFoco={() => { focoRefId = null; }}
          />
        </div>
      {/if}
      {#if seccion === 'github' && visitadas.includes('github')}
        <div class="panel-seccion">
          {#await import('./ExploradorGithub.svelte')}<p role="status" class="estado-carga">Abriendo GitHub…</p>
          {:then modulo}<modulo.default />
          {:catch}<p role="alert" class="estado-error">No se pudo abrir el explorador de GitHub.</p>{/await}
        </div>
      {/if}
    </div>
  </CabeceraBiblioteca>
  {#if propuestaActiva}
    <ModalAprobacionInstalacion propuesta={propuestaActiva} alAprobar={alAprobarInstalacion} alCancelar={() => { propuestaActiva = null; }} />
  {/if}
  {#if propuestaRefActiva}
    <ModalAprobacionReforzada propuesta={propuestaRefActiva} alAprobar={alAprobarReforzado} alCancelar={() => { propuestaRefActiva = null; }} />
  {/if}
  {#if activarObjetivo && proyectoActivo}
    <ModalActivarReforzado proyecto={proyectoActivo} elemento={activarObjetivo} alActivado={alActivadoReforzado} alCancelar={() => { activarObjetivo = null; }} />
  {/if}
</section>
<style>
  .panel-skills { display: flex; flex-direction: column; height: 100%; min-width: 0; min-height: 0; background: var(--hoy-fondo); color: var(--txt); font: 14px/1.4 var(--sans); } .biblioteca-seccion { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; } .panel-seccion { flex: 1; min-height: 0; min-width: 0; display: flex; flex-direction: column; } .panel-seccion[hidden] { display: none; } .estado-carga, .estado-error { margin: 0; padding: 24px clamp(20px, 3.6cqi, 48px); font-size: 14px; color: var(--txt2); } .estado-error { color: var(--hoy-rojo-texto); } .aviso-biblioteca { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 10px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; color: var(--txt); } .aviso-biblioteca.error { color: var(--hoy-rojo-texto); } .aviso-biblioteca.exito :global(.ic) { color: var(--hoy-verde); } .aviso-texto { flex: 1 1 16rem; display: flex; flex-wrap: wrap; gap: 4px 10px; min-width: 0; overflow-wrap: anywhere; } .aviso-texto strong { font-weight: 600; color: var(--txt); } .aviso-biblioteca.error .aviso-texto strong { color: var(--hoy-rojo-texto); } .aviso-texto span { color: var(--txt2); }
</style>
