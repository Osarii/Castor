<script lang="ts">
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import '$lib/ui/paginaPanel.css';
  import ListaObjetivos from './ListaObjetivos.svelte';
  import FiltrosObjetivos from './FiltrosObjetivos.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav } = usarNavegacion();

  import { onMount, getContext } from 'svelte';
  import { tareasUI, cargarTareas } from '$lib/estado/tareas.svelte';
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  import Icono from '$lib/ui/Icono.svelte';
  import {
    requiereAtencionOperador,
    servicioObjetivos,
    type ObjetivoPersistente,
  } from '$lib/servicios/objetivos';
  import CrearObjetivo from './CrearObjetivo.svelte';
  import DetalleObjetivo from './DetalleObjetivo.svelte';
  import FasesResumen from './FasesResumen.svelte';
  import ModalDivision from './ModalDivision.svelte';
  import ModalEventos from './ModalEventos.svelte';
  import DiagnosticoProveedores from './DiagnosticoProveedores.svelte';
  import MemoriaSemantica from './MemoriaSemantica.svelte';
  import { capturarTransiciones, leerSesionDiseno, transicionesCaptura } from '$lib/servicios/capturaFase';
  import { esConflictoIntegracion } from './faseModelo';
  import type { GestionFase, ResultadoAccion } from './accionesFaseModelo';

  import type { HerramientaTarea } from '../proyecto/tareaInterior';

  import { marcarConfirmacion } from '$lib/ui/Confirmacion.svelte';
  type DestinoAccion = { objId: string; fase?: string; confirmar?: boolean };

  let {
    trabajoId,
    trabajoTitulo,
    objetivoId,
    inicial = null,
    contexto = null,
    seguirNavegacion = false,
    herramienta,
    decisionCompartida,
    avances,
    alCerrar,
  }: {
    trabajoId?: string;
    trabajoTitulo?: string;
    objetivoId?: string | null;
    /** Copia ya cargada del objetivo; se usa mientras el motor no responde. */
    inicial?: ObjetivoPersistente | null;
    /** Repositorio, commit base y archivos reales del proyecto para el manifiesto. */
    contexto?: { repo: string; base_commit: string; archivos: string[]; pruebas: string[]; test_command: string } | null;
    seguirNavegacion?: boolean;
    herramienta?: HerramientaTarea;
    decisionCompartida?: string;
    avances?: Map<string, number>;
    alCerrar?: () => void;
  } = $props();

  // Estados principales de la vista
  const objetivos = $derived(tareasUI.objetivos);
  let cargando = $state(true);
  let ocupado = $state(false);
  let errorGeneral = $state<string | null>(null);
  let avisoExito = $state<string | null>(null);
  let resultadoContextual = $state.raw<(DestinoAccion & ResultadoAccion) | null>(null);

  // Filtros y selección
  let filtro = $state<'todos' | 'activos' | 'requiere_operador' | 'pausados' | 'verificados'>('todos');
  let consulta = $state('');
  let seleccionadoId = $state<string | null>(null);

  // Modales
  let modalCrear = $state(false);
  let modalProveedores = $state(false);
  let modalMemoria = $state(false);
  let modalEventosId = $state<string | null>(null);
  let modalDivisionParams = $state<{
    objId: string;
    tareaId: string;
    revision: number;
  } | null>(null);
  const capturasHechas = new Set<string>();
  const capturasEnCurso = new Set<string>();
  const avisosCaptura = $state<Record<string, string[]>>({});
  let objetivoAnterior: ObjetivoPersistente | null = null;

  $effect(() => {
    if (!visible() || herramienta) return;
    const actual = seleccionado;
    if (!actual) return;
    const anterior = objetivoAnterior?.id === actual.id ? objetivoAnterior : null;
    if (!anterior) { objetivoAnterior = actual; return; }
    const transiciones = transicionesCaptura(anterior, actual);
    if (transiciones.length) void capturarTransiciones(transiciones, leerSesionDiseno(nav.proyecto ?? trabajoId ?? ''), capturasHechas, capturasEnCurso)
      .then((avisos) => { if (avisos.length) avisosCaptura[actual.id] = [...(avisosCaptura[actual.id] ?? []), ...avisos]; });
    objetivoAnterior = actual;
  });

  const objetivosDelProyecto = $derived.by(() => {
    if (!objetivoId) return trabajoId ? [] : objetivos;
    const delMotor = objetivos.filter((o) => o.id === objetivoId);
    return delMotor.length ? delMotor : inicial && inicial.id === objetivoId ? [inicial] : [];
  });
  const seleccionado = $derived(
    objetivosDelProyecto.find((o) => o.id === seleccionadoId) || objetivosDelProyecto[0] || null,
  );

  const objetivosRequierenOperador = $derived(
    objetivosDelProyecto.filter((o) => requiereAtencionOperador(o)),
  );

  const objetivosFiltrados = $derived.by(() => {
    let lista = objetivosDelProyecto;
    const q = consulta.trim().toLowerCase();
    if (q) {
      lista = lista.filter(
        (o) =>
          o.titulo.toLowerCase().includes(q) ||
          o.id.toLowerCase().includes(q) ||
          o.tareas.some((t) => t.id.toLowerCase().includes(q) || t.criterio.toLowerCase().includes(q)),
      );
    }
    if (filtro === 'activos') {
      lista = lista.filter((o) => o.estado === 'en_curso');
    } else if (filtro === 'requiere_operador') {
      lista = lista.filter((o) => requiereAtencionOperador(o));
    } else if (filtro === 'pausados') {
      lista = lista.filter((o) => o.estado === 'pausado');
    } else if (filtro === 'verificados') {
      lista = lista.filter((o) => o.estado === 'verificado');
    }
    return lista;
  });

  onMount(() => {
    if (!tareasUI.cargado) void cargarObjetivos(); else cargando = false;
  });

  async function cargarObjetivos() {
    cargando = true;
    errorGeneral = null;
    try {
      await cargarTareas(true);
      if (tareasUI.error) throw new Error(tareasUI.error);
      if (objetivos.length > 0 && !seleccionadoId) {
        seleccionadoId = objetivos[0].id;
      }
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : String(err);
    } finally {
      cargando = false;
    }
  }

  async function recargarSilencioso() {
    try {
      await cargarTareas(true);
    } catch {
      // Ignorar errores transitorios en recarga periódica silenciosa
    }
  }

  async function ejecutarAccion(fn: () => Promise<unknown>, mensajeExito?: string, destino?: DestinoAccion) {
    if (ocupado) return;
    ocupado = true;
    errorGeneral = null;
    avisoExito = null;
    resultadoContextual = null;
    try {
      await fn();
      await recargarSilencioso();
      if (mensajeExito) {
        if (destino) resultadoContextual = { ...destino, texto: mensajeExito, confirmacion: destino.confirmar ? marcarConfirmacion() : undefined };
        else avisoExito = mensajeExito;
      }
    } catch (err) {
      if (destino?.fase && esConflictoIntegracion(err)) await recargarSilencioso();
      const texto = err instanceof Error ? err.message : String(err);
      if (destino) resultadoContextual = { ...destino, texto, error: true };
      else errorGeneral = texto;
    } finally {
      ocupado = false;
    }
  }

  // Acciones de alto nivel sobre objetivos
  function autorizarYContinuar(obj: ObjetivoPersistente) {
    const confirmar = obj.politica.permisos === 'completo' || window.confirm(
      `¿Autorizas continuar «${obj.titulo}»? Esta acción puede iniciar agentes reales y consumir cuota.`,
    );
    if (!confirmar) return;
    void ejecutarAccion(
      () => servicioObjetivos.continuar(obj.id, true),
      `Objetivo «${obj.titulo}» autorizado y en marcha.`,
      { objId: obj.id, confirmar: true },
    );
  }

  function pausarObjetivo(obj: ObjetivoPersistente) {
    void ejecutarAccion(
      () => servicioObjetivos.pausar(obj.id),
      `Nuevos intentos pausados para «${obj.titulo}». La misión activa continúa hasta terminar.`,
      { objId: obj.id },
    );
  }

  function cancelarObjetivo(obj: ObjetivoPersistente) {
    const confirmar = window.confirm(
      `¿Deseas cancelar el objetivo «${obj.titulo}»? Las tareas pendientes se descartarán y no se iniciarán nuevos intentos.`,
    );
    if (!confirmar) return;
    void ejecutarAccion(
      () => servicioObjetivos.cancelar(obj.id),
      `Objetivo «${obj.titulo}» cancelado por el operador.`,
      { objId: obj.id },
    );
  }

  // Acciones por tarea
  function aprobarIntentoTarea(objId: string, tareaId: string, origen: string) {
    const objetivo = objetivosDelProyecto.find(o => o.id === objId);
    if (objetivo?.politica.permisos !== 'completo' && !window.confirm('Esta fase usará cuota de los agentes. ¿Continuar?')) return;
    void ejecutarAccion(
      () => servicioObjetivos.aprobarTarea(objId, tareaId, origen),
      'Intento autorizado para esta fase.',
      { objId, fase: tareaId, confirmar: true },
    );
  }

  function descartarTarea(objId: string, tareaId: string) {
    const confirmar = window.confirm(
      `¿Deseas descartar la fase «${tareaId}»? Se conservará su historial previo.`,
    );
    if (!confirmar) return;
    void ejecutarAccion(
      () => servicioObjetivos.descartarTarea(objId, tareaId),
      'Fase descartada. Se conserva su historial.',
      { objId, fase: tareaId },
    );
  }

  function revisarRecuperacion(objId: string, tareaId: string) {
    void ejecutarAccion(
      () => servicioObjetivos.revisarRecuperacion(objId, tareaId),
      'Fase desbloqueada tras la revisión de recuperación.',
      { objId, fase: tareaId },
    );
  }

  function confirmarIntegracionBase(objId: string, tareaId: string, base: string) {
    void ejecutarAccion(
      () => servicioObjetivos.confirmarIntegracion(objId, tareaId, base),
      'Base Git integrada y autorizada para esta fase.',
      { objId, fase: tareaId, confirmar: true },
    );
  }

  function prepararReversionTarea(objId: string, tareaId: string, candidato: string) {
    void ejecutarAccion(
      () => servicioObjetivos.prepararReversion(objId, tareaId, candidato),
      'Reversión preparada para esta fase en refs/castor/reversiones.',
      { objId, fase: tareaId },
    );
  }

  function recuperarUltima(objId: string, tareaId: string) {
    if (!window.confirm('Se comprobarán el checkpoint, HEAD y la auditoría sin iniciar agentes. ¿Recuperar última entrega?')) return;
    void ejecutarAccion(
      () => servicioObjetivos.recuperarUltima(objId, tareaId),
      'Entrega recuperada para esta fase.',
      { objId, fase: tareaId },
    );
  }

  const gestionFase: GestionFase = {
    alAprobarTarea: aprobarIntentoTarea,
    alDescartarTarea: descartarTarea,
    alRevisarRecuperacion: revisarRecuperacion,
    alConfirmarBase: confirmarIntegracionBase,
    alPrepararReversion: prepararReversionTarea,
    alRecuperarUltima: recuperarUltima,
    alAbrirDivision: (objId, tareaId, revision) => (modalDivisionParams = { objId, tareaId, revision }),
  };

  function reordenarPlan(obj: ObjetivoPersistente, orden: string[]) {
    void ejecutarAccion(
      () => servicioObjetivos.reordenarPlan(obj.id, obj.revision_plan, orden),
      'Orden de tareas actualizado en el plan persistente.',
      { objId: obj.id },
    );
  }

  function guardarComoPlantilla(obj: ObjetivoPersistente, nombre: string) {
    void ejecutarAccion(
      () => servicioObjetivos.guardarPlantilla(obj.id, nombre),
      `Plantilla «${nombre}» guardada con éxito.`,
      { objId: obj.id },
    );
  }

  async function crearObjetivoPorFases(plantilla: Record<string, unknown>, opciones: { concurrenciaMaximaFases: number; repartirCuentas: boolean; cuentasFases: Record<string, string>; cuentasReparto?: Record<string, string[]> }) {
    ocupado = true;
    try {
      const { crearObjetivoPorFases: crear } = await import('$lib/servicios/vistaFases');
      const tarea = (plantilla.tareas as Array<{ criterio: string }>)[0];
      await crear((seleccionado?.tareas[0]?.objetivo_agente || tarea?.criterio || seleccionado?.titulo || '').trim(), contexto?.repo ?? '', plantilla, opciones);
      await cargarObjetivos();
      avisoExito = 'Objetivo por fases creado en pausa.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : String(err);
      throw err;
    } finally { ocupado = false; }
  }
</script>

<div class="modulo-persistente pagina-panel vista-escritorio" class:integrado={seguirNavegacion}>
  {#if !seguirNavegacion}
    <header class="barra-vista-app">
      {#if alCerrar}<button type="button" class="control-vista icono-vista" title="Volver al trabajo" aria-label="Volver al trabajo" onclick={alCerrar}><Icono nombre="atras" /></button>{/if}
      <h2 class="titulo-vista-app" title={trabajoTitulo}>Trabajo persistente</h2>
      <span class="relleno-vista"></span>
      <FiltrosObjetivos bind:consulta bind:filtro {objetivosDelProyecto} {objetivosRequierenOperador} {ocupado} {cargando} {cargarObjetivos} />
      {#if !objetivoId}<button type="button" class="control-vista icono-vista primaria-vista" use:relleno title="Nuevo objetivo" aria-label="Nuevo objetivo" disabled={ocupado} onclick={() => (modalCrear = true)}><EtiquetaRodante><Icono nombre="mas" /></EtiquetaRodante></button>{/if}
    </header>
  {/if}
  {#if !seguirNavegacion && objetivosRequierenOperador.length > 0}
    <div class="banner-operador">
      <div role="status">
        <strong>Atención del operador requerida ({objetivosRequierenOperador.length})</strong>
        <p>Hay objetivos o tareas esperando autorización explícita, revisión de recuperación tras reinicio, o confirmación de integración Git.</p>
      </div>
      <button type="button" class="b" onclick={() => (filtro = 'requiere_operador')}>Ver tareas pendientes</button>
    </div>
  {/if}

  {#if avisoExito}
    <div class="alerta exito" role="status">
      <Icono nombre="check" />
      <span>{avisoExito}</span>
      <button type="button" class="btn-cerrar-alerta b fantasma solo-icono" aria-label="Cerrar aviso" onclick={() => (avisoExito = null)}><Icono nombre="cerrar" /></button>
    </div>
  {/if}

  {#if errorGeneral}
    <EstadoVacio tipo="error" titulo="No se pudo hablar con el motor de Quimera"
      detalle={objetivosDelProyecto.length ? 'Se muestra lo último que se cargó.' : 'Revisa que la app de escritorio esté abierta y vuelve a intentar.'}>
      <button type="button" class="b" disabled={cargando || ocupado} onclick={cargarObjetivos}>Reintentar</button>
      <button type="button" class="b fantasma solo-icono" aria-label="Cerrar aviso" onclick={() => (errorGeneral = null)}><Icono nombre="cerrar" /></button>
      <details use:plegable><summary>Ver detalle</summary><pre>{errorGeneral}</pre></details>
    </EstadoVacio>
  {/if}

  {#if cargando && !objetivosDelProyecto.length}
    <EstadoVacio tipo="cargando" titulo="Cargando objetivos persistentes…" />
  {:else if objetivosDelProyecto.length === 0 && objetivoId}
    <EstadoVacio icono="escudo" titulo="No se encontraron las fases de esta tarea" detalle="El motor no devolvió esta tarea. Puede que todavía no se haya guardado o que el motor no esté disponible." />
  {:else if objetivosDelProyecto.length === 0}
    <EstadoVacio icono="escudo" titulo="No hay objetivos persistentes guardados" detalle="El trabajo persistente mantiene los objetivos entre reinicios y administra reintentos y sustitución de agentes según la política definida." />
  {:else if objetivosFiltrados.length === 0}
    <EstadoVacio icono="buscar" titulo="Sin coincidencias con el filtro" detalle="No se encontraron objetivos que coincidan con la búsqueda o el estado seleccionado.">
      <button type="button" class="b" onclick={() => { filtro = 'todos'; consulta = ''; }}>Restablecer filtros</button>
    </EstadoVacio>
  {:else}
    <div class="panel-contenido" class:solo-detalle={seguirNavegacion}>
      {#if !seguirNavegacion}
        <ListaObjetivos {objetivosFiltrados} {seleccionado} bind:seleccionadoId />
      {/if}
      {#if seleccionado}
        {@const resultado = resultadoContextual?.objId === seleccionado.id ? resultadoContextual : undefined}
        {@const objId = seleccionado.id}
        <DetalleObjetivo
            objetivo={seleccionado}
            repo={contexto?.repo ?? ''}
            alCrearObjetivoPorFases={(plantilla, opciones) => crearObjetivoPorFases(plantilla, opciones)}
            {ocupado}
            {ejecutarAccion}
            alContinuar={autorizarYContinuar}
            alPausar={pausarObjetivo}
            alCancelar={cancelarObjetivo}
            alVerEventos={(id) => (modalEventosId = id)}
            alReordenarPlan={reordenarPlan}
            alGuardarPlantilla={guardarComoPlantilla}
            resultado={resultado?.fase === undefined ? resultado : undefined}
            mostrarTitulo={!seguirNavegacion}
            herramientasEnMenu={seguirNavegacion}
            {herramienta}
        >
          {#snippet fases()}
            {#key objId}
            <FasesResumen objetivo={seleccionado} avisos={avisosCaptura[objId] ?? []} {ocupado} {seguirNavegacion} {decisionCompartida} {avances}
              gestion={gestionFase}
              ejecutarAccion={(fase, fn, mensaje) => void ejecutarAccion(fn, mensaje, { objId, fase })}
              resultado={resultado?.fase ? { ...resultado, fase: resultado.fase } : undefined} />
            {/key}
          {/snippet}
        </DetalleObjetivo>
      {/if}
    </div>
  {/if}
  {#if !seguirNavegacion}
    <details class="herramientas-objetivo" use:plegable>
      <summary>Herramientas del trabajo</summary>
      <p class="ayuda">Autonomía persistente S0</p>
      <p>Objetivos de larga duración que sobreviven a reinicios, con políticas de intentos, recuperación automática, ventanas UTC, división por archivos y auditoría.</p>
      <BarraAcciones etiqueta="Herramientas del trabajo">
        <button type="button" class="b" disabled={ocupado} onclick={() => (modalProveedores = true)}><Icono nombre="escudo" />Proveedores y host</button>
        <button type="button" class="b" disabled={ocupado} onclick={() => (modalMemoria = true)}><Icono nombre="libro" />Memoria de soluciones</button>
      </BarraAcciones>
    </details>
  {/if}
</div>

<!-- Modales -->
{#if modalCrear}
  <CrearObjetivo
    proyectoId={trabajoId}
    repoPath={contexto?.repo ?? ''}
    baseCommit={contexto?.base_commit ?? ''}
    comandoPruebas={contexto?.test_command ?? ''}
    alCerrar={() => (modalCrear = false)}
    alCrear={() => {
      void cargarObjetivos();
      avisoExito = 'Objetivo creado en pausa. Revise sus reglas y autorícelo cuando esté listo.';
    }}
  />
{/if}

{#if modalProveedores}
  <DiagnosticoProveedores
    objetivoId={seleccionado?.id}
    alCerrar={() => (modalProveedores = false)}
  />
{/if}

{#if modalMemoria}
  <MemoriaSemantica
    proyectoInicial={trabajoId || ''}
    alCerrar={() => (modalMemoria = false)}
  />
{/if}

{#if modalEventosId && seleccionado}
  <ModalEventos
    objetivoId={modalEventosId}
    titulo={seleccionado.titulo}
    alCerrar={() => (modalEventosId = null)}
  />
{/if}

{#if modalDivisionParams}
  {@const { objId, tareaId, revision } = modalDivisionParams}
  <ModalDivision
    objetivoId={objId}
    {tareaId}
    {revision}
    alCerrar={() => (modalDivisionParams = null)}
    alAplicar={() => {
      resultadoContextual = { objId, fase: tareaId, texto: 'División aplicada al plan.' };
      void recargarSilencioso();
    }}
  />
{/if}

<style>
  .modulo-persistente { display:grid; align-content:start; gap:8px; container:objetivos / inline-size; padding-block-end:8px; }
  .modulo-persistente.integrado { padding-block-end:0; }
  .barra-vista-app .titulo-vista-app { flex:none; max-width:30%; }
  .banner-operador { display:flex; flex-wrap:wrap; align-items:center; gap:var(--s2); padding:var(--s3); border-radius:var(--r-md); background:var(--atnf); color:var(--atn); }
  .banner-operador > div { flex:1 1 16rem; min-width:0; }
  p { color:var(--txt2); margin:var(--s1) 0; max-width:70ch; }
  pre { max-width:100%; white-space:pre-wrap; overflow-wrap:anywhere; }
  .btn-cerrar-alerta { margin-left:auto; color:inherit; }
  .panel-contenido { display:grid; grid-template-columns:minmax(13rem, 27%) minmax(0,1fr); gap:10px; align-items:start; }
  .panel-contenido.solo-detalle { grid-template-columns:minmax(0,1fr); }
  .herramientas-objetivo { border-block:1px solid var(--linea); }
  .herramientas-objetivo summary { font-weight:650; padding-inline:8px; min-height:32px; align-content:center; }
  @media (any-pointer:coarse) { .herramientas-objetivo summary { min-height:44px; } }
  @container objetivos (max-width:520px) {
    .panel-contenido { grid-template-columns:minmax(0,1fr); }
    .barra-vista-app .titulo-vista-app { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
    .barra-vista-app .relleno-vista { display:none; }
  }
</style>
