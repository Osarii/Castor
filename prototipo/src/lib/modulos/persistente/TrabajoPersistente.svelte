<script lang="ts">
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    etiquetaEstadoObjetivo,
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
  import { nav } from '$lib/estado/navegacion.svelte';

  let {
    trabajoId,
    trabajoTitulo,
    objetivoId,
    inicial = null,
    contexto = null,
    alCerrar,
  }: {
    trabajoId?: string;
    trabajoTitulo?: string;
    objetivoId?: string | null;
    /** Copia ya cargada del objetivo; se usa mientras el motor no responde. */
    inicial?: ObjetivoPersistente | null;
    /** Repositorio, commit base y archivos reales del proyecto para el manifiesto. */
    contexto?: { repo: string; base_commit: string; archivos: string[]; pruebas: string[]; test_command: string } | null;
    alCerrar?: () => void;
  } = $props();

  // Estados principales de la vista
  let objetivos = $state<ObjetivoPersistente[]>([]);
  let cargando = $state(true);
  let ocupado = $state(false);
  let errorGeneral = $state<string | null>(null);
  let avisoExito = $state<string | null>(null);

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

  async function actualizarObjetivos(nuevos: ObjetivoPersistente[]) {
    const anteriorSeleccionado = objetivoAnterior;
    const seleccionadoNuevo = nuevos.find((o) => o.id === (seleccionadoId ?? nuevos[0]?.id));
    for (const objetivo of nuevos) {
      const prev = anteriorSeleccionado?.id === objetivo.id ? anteriorSeleccionado : null;
      if (prev) {
        const transiciones = transicionesCaptura(prev, objetivo);
        const avisos = await capturarTransiciones(transiciones, leerSesionDiseno(nav.proyecto ?? trabajoId ?? ''), capturasHechas, capturasEnCurso);
        if (avisos.length) avisosCaptura[objetivo.id] = [...(avisosCaptura[objetivo.id] ?? []), ...avisos];
      }
    }
    objetivos = nuevos;
    if (seleccionadoNuevo) objetivoAnterior = seleccionadoNuevo;
  }

  $effect(() => {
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
    void cargarObjetivos();
  });
  sondearVisible(async () => {
    if (!ocupado && !cargando && !modalCrear && !modalDivisionParams) await recargarSilencioso();
  }, 5000, undefined, false);

  async function cargarObjetivos() {
    cargando = true;
    errorGeneral = null;
    try {
      await actualizarObjetivos(await servicioObjetivos.listar());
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
      const res = await servicioObjetivos.listar();
      await actualizarObjetivos(res);
    } catch {
      // Ignorar errores transitorios en recarga periódica silenciosa
    }
  }

  async function ejecutarAccion(fn: () => Promise<unknown>, mensajeExito?: string) {
    if (ocupado) return;
    ocupado = true;
    errorGeneral = null;
    avisoExito = null;
    try {
      await fn();
      await recargarSilencioso();
      if (mensajeExito) {
        avisoExito = mensajeExito;
      }
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : String(err);
    } finally {
      ocupado = false;
    }
  }

  // Acciones de alto nivel sobre objetivos
  function autorizarYContinuar(obj: ObjetivoPersistente) {
    const confirmar = window.confirm(
      `¿Autorizas continuar «${obj.titulo}»? Esta acción puede iniciar agentes reales y consumir cuota.`,
    );
    if (!confirmar) return;
    void ejecutarAccion(
      () => servicioObjetivos.continuar(obj.id, true),
      `Objetivo «${obj.titulo}» autorizado y en marcha.`,
    );
  }

  function pausarObjetivo(obj: ObjetivoPersistente) {
    void ejecutarAccion(
      () => servicioObjetivos.pausar(obj.id),
      `Nuevos intentos pausados para «${obj.titulo}». La misión activa continúa hasta terminar.`,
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
    );
  }

  // Acciones por tarea
  function aprobarIntentoTarea(objId: string, tareaId: string, origen = 'boton:DetalleObjetivo') {
    if (!window.confirm('Esta fase usará cuota de los agentes. ¿Continuar?')) return;
    void ejecutarAccion(
      () => servicioObjetivos.aprobarTarea(objId, tareaId, origen),
      `Intento autorizado para la tarea «${tareaId}».`,
    );
  }

  function descartarTarea(objId: string, tareaId: string) {
    const confirmar = window.confirm(
      `¿Deseas descartar la tarea «${tareaId}»? Se conservará su historial previo.`,
    );
    if (!confirmar) return;
    void ejecutarAccion(
      () => servicioObjetivos.descartarTarea(objId, tareaId),
      `Tarea «${tareaId}» descartada.`,
    );
  }

  function revisarRecuperacion(objId: string, tareaId: string) {
    void ejecutarAccion(
      () => servicioObjetivos.revisarRecuperacion(objId, tareaId),
      `Tarea «${tareaId}» desbloqueada tras revisión de recuperación.`,
    );
  }

  function confirmarIntegracionBase(objId: string, tareaId: string, base: string) {
    void ejecutarAccion(
      () => servicioObjetivos.confirmarIntegracion(objId, tareaId, base),
      `Base commit integrada y autorizada para la tarea «${tareaId}».`,
    );
  }

  function prepararReversionTarea(objId: string, tareaId: string, candidato: string) {
    void ejecutarAccion(
      () => servicioObjetivos.prepararReversion(objId, tareaId, candidato),
      `Reversión preparada para la tarea «${tareaId}» en refs/castor/reversiones.`,
    );
  }

  function recuperarUltima(objId: string, tareaId: string) {
    if (!window.confirm('Se comprobarán el checkpoint, HEAD y la auditoría sin iniciar agentes. ¿Recuperar última entrega?')) return;
    void ejecutarAccion(
      () => servicioObjetivos.recuperarUltima(objId, tareaId),
      `Entrega recuperada para la fase «${tareaId}».`,
    );
  }

  function reordenarPlan(obj: ObjetivoPersistente, orden: string[]) {
    void ejecutarAccion(
      () => servicioObjetivos.reordenarPlan(obj.id, obj.revision_plan, orden),
      'Orden de tareas actualizado en el plan persistente.',
    );
  }

  function guardarComoPlantilla(obj: ObjetivoPersistente, nombre: string) {
    void ejecutarAccion(
      () => servicioObjetivos.guardarPlantilla(obj.id, nombre),
      `Plantilla «${nombre}» guardada con éxito.`,
    );
  }

  async function crearObjetivoPorFases(plantilla: Record<string, unknown>, opciones: { concurrenciaMaximaFases: number; repartirCuentas: boolean; cuentasFases: Record<string, string>; cuentasReparto?: Record<string, string[]> }) {
    ocupado = true;
    try {
      const { crearObjetivoPorFases: crear } = await import('$lib/servicios/vistaFases');
      const tarea = (plantilla.tareas as Array<{ criterio: string }>)[0];
      await crear((tarea?.criterio || seleccionado?.titulo || '').trim(), contexto?.repo ?? '', plantilla, opciones);
      await cargarObjetivos();
      avisoExito = 'Objetivo por fases creado en pausa.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : String(err);
      throw err;
    } finally { ocupado = false; }
  }
</script>

<div class="modulo-persistente">
  <!-- Cabecera principal -->
  <header class="cabecera">
    <div class="cab-info">
      <div class="meta-fila">
        <span class="mono">QUIMERA · AUTONOMÍA PERSISTENTE S0</span>
        {#if alCerrar}
          <button type="button" class="btn-volver" onclick={alCerrar}>
            <Icono nombre="atras" />
            <span>Volver al trabajo</span>
          </button>
        {/if}
      </div>
      <h1 class="titulo">Trabajo persistente</h1>
      <p class="sub">
        Objetivos de larga duración que sobreviven a reinicios, con políticas de intentos, recuperación automática, ventanas UTC, división por archivos y auditoría.
        {#if trabajoTitulo}
          <strong class="contexto-trabajo">En contexto: {trabajoTitulo}</strong>
        {/if}
      </p>
    </div>

    <div class="cab-acciones">
      <button
        type="button"
        class="btn-sec"
        disabled={ocupado}
        onclick={() => (modalProveedores = true)}
      >
        <Icono nombre="escudo" />
        <span>Proveedores y host</span>
      </button>

      <button
        type="button"
        class="btn-sec"
        disabled={ocupado}
        onclick={() => (modalMemoria = true)}
      >
        <Icono nombre="libro" />
        <span>Memoria de soluciones</span>
      </button>

      {#if !objetivoId}<button
        type="button"
        class="btn-pri"
        disabled={ocupado}
        onclick={() => (modalCrear = true)}
      >
        <Icono nombre="mas" />
        <span>Nuevo objetivo</span>
      </button>{/if}
    </div>
  </header>

  <!-- Banner de operador humano cuando se exige intervención -->
  {#if objetivosRequierenOperador.length > 0}
    <div class="banner-operador" role="alert">
      <div class="banner-icono">
        <Icono nombre="alerta" />
      </div>
      <div class="banner-texto">
        <strong>Atención del operador requerida ({objetivosRequierenOperador.length})</strong>
        <p>
          Hay objetivos o tareas esperando autorización explícita, revisión de recuperación tras reinicio, o confirmación de integración Git.
        </p>
      </div>
      <button
        type="button"
        class="btn-banner"
        onclick={() => (filtro = 'requiere_operador')}
      >
        Ver tareas pendientes
      </button>
    </div>
  {/if}

  {#if avisoExito}
    <div class="alerta exito" role="status">
      <Icono nombre="check" />
      <span>{avisoExito}</span>
      <button type="button" class="btn-cerrar-alerta" onclick={() => (avisoExito = null)}>✕</button>
    </div>
  {/if}

  {#if errorGeneral}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo hablar con el motor de Quimera</strong>
        <span>{objetivosDelProyecto.length ? 'Se muestra lo último que se cargó.' : 'Revisa que la app de escritorio esté abierta y vuelve a intentar.'}</span>
        <details><summary>Ver detalle</summary><pre>{errorGeneral}</pre></details>
      </div>
      <button type="button" class="b" disabled={cargando || ocupado} onclick={cargarObjetivos}>Reintentar</button>
      <button type="button" class="b fantasma solo-icono" aria-label="Cerrar aviso" onclick={() => (errorGeneral = null)}><Icono nombre="cerrar" /></button>
    </div>
  {/if}

  <!-- Barra de herramientas y filtros -->
  <div class="herramientas">
    <div class="buscador">
      <Icono nombre="buscar" />
      <input
        type="search"
        placeholder="Buscar por título, ID de objetivo o tarea…"
        bind:value={consulta}
        aria-label="Buscar objetivos persistentes"
      />
      {#if consulta}
        <button type="button" class="btn-limpiar" onclick={() => (consulta = '')}>✕</button>
      {/if}
    </div>

    <div class="filtros">
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'todos'}
        onclick={() => (filtro = 'todos')}
      >
        Todos ({objetivosDelProyecto.length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'activos'}
        onclick={() => (filtro = 'activos')}
      >
        En ejecución ({objetivosDelProyecto.filter((o) => o.estado === 'en_curso').length})
      </button>
      <button
        type="button"
        class="btn-filtro urgente"
        class:activo={filtro === 'requiere_operador'}
        onclick={() => (filtro = 'requiere_operador')}
      >
        Requiere operador ({objetivosRequierenOperador.length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'pausados'}
        onclick={() => (filtro = 'pausados')}
      >
        En pausa ({objetivosDelProyecto.filter((o) => o.estado === 'pausado').length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'verificados'}
        onclick={() => (filtro = 'verificados')}
      >
        Verificados ({objetivosDelProyecto.filter((o) => o.estado === 'verificado').length})
      </button>

      <button
        type="button"
        class="btn-sec btn-sm"
        disabled={cargando || ocupado}
        onclick={cargarObjetivos}
        title="Actualizar lista desde el motor"
      >
        <Icono nombre="girando" clase={cargando ? "gira" : ""} />
      </button>
    </div>
  </div>

  <!-- Vista Maestro-Detalle -->
  {#if cargando && !objetivosDelProyecto.length}
    <div class="estado-vacio">
      <Icono nombre="girando" clase="gira" />
      <p>Cargando objetivos persistentes…</p>
    </div>
  {:else if objetivosDelProyecto.length === 0 && objetivoId}
    <div class="vacio">
      <span class="circ"><Icono nombre="escudo" /></span>
      <strong>No se encontraron las fases de esta tarea</strong>
      <p>El motor no devolvió esta tarea. Puede que todavía no se haya guardado o que el motor no esté disponible.</p>
    </div>
  {:else if objetivosDelProyecto.length === 0}
    <div class="estado-vacio blq">
      <Icono nombre="escudo" />
      <h2>No hay objetivos persistentes guardados</h2>
      <p>
        El trabajo persistente mantiene los objetivos entre reinicios y administra reintentos y sustitución de agentes según la política definida.
      </p>
      <button
        type="button"
        class="btn-pri"
        onclick={() => (modalCrear = true)}
      >
        <Icono nombre="mas" />
        <span>Crear primer objetivo</span>
      </button>
    </div>
  {:else if objetivosFiltrados.length === 0}
    <div class="estado-vacio blq">
      <Icono nombre="buscar" />
      <h2>Sin coincidencias con el filtro</h2>
      <p>No se encontraron objetivos que coincidan con la búsqueda o el estado seleccionado.</p>
      <button type="button" class="btn-sec" onclick={() => { filtro = 'todos'; consulta = ''; }}>
        Restablecer filtros
      </button>
    </div>
  {:else}
    <div class="panel-contenido">
      <!-- Columna izquierda: Lista de objetivos -->
      <aside class="col-lista">
        <ul class="lista-tarjetas">
          {#each objetivosFiltrados as o (o.id)}
            {@const urgente = requiereAtencionOperador(o)}
            {@const verificadas = o.tareas.filter((t) => t.estado === 'verificada').length}
            <li>
              <button
                type="button"
                class="tarjeta-obj"
                class:seleccionada={seleccionado?.id === o.id}
                class:urgente
                onclick={() => (seleccionadoId = o.id)}
              >
                <div class="cab-tarjeta">
                  <span class="mono id-corto">{o.id.slice(0, 8)}</span>
                  <span
                    class="badge-est"
                    class:curso={o.estado === 'en_curso'}
                    class:espera={urgente || o.estado === 'esperando_operador' || o.estado === 'bloqueado'}
                    class:verif={o.estado === 'verificado'}
                  >
                    {etiquetaEstadoObjetivo(o.estado)}
                  </span>
                </div>

                <strong class="titulo-obj">{o.titulo}</strong>

                <div class="pie-tarjeta">
                  <span class="progreso-txt">
                    {verificadas}/{o.tareas.length} tareas verificadas
                  </span>
                  <span class="modo-txt mono">{o.politica.modo}</span>
                </div>

                {#if urgente}
                  <div class="aviso-urgente">
                    <Icono nombre="alerta" />
                    <span>Requiere atención del operador</span>
                  </div>
                {/if}
              </button>
            </li>
          {/each}
        </ul>
      </aside>

      <!-- Columna derecha: Detalle del objetivo seleccionado -->
      {#if seleccionado}
        <FasesResumen objetivo={seleccionado} avisos={avisosCaptura[seleccionado.id] ?? []} {ocupado} ejecutarAccion={ejecutarAccion} />
        <DetalleObjetivo
          objetivo={seleccionado}
          repo={contexto?.repo ?? ''}
          alCrearObjetivoPorFases={(plantilla, opciones) => crearObjetivoPorFases(plantilla, opciones)}
          {ocupado}
          alContinuar={autorizarYContinuar}
          alPausar={pausarObjetivo}
          alCancelar={cancelarObjetivo}
          alVerEventos={(id) => (modalEventosId = id)}
          alReordenarPlan={reordenarPlan}
          alGuardarPlantilla={guardarComoPlantilla}
          alAprobarTarea={aprobarIntentoTarea}
          alDescartarTarea={descartarTarea}
          alRevisarRecuperacion={revisarRecuperacion}
          alConfirmarBase={confirmarIntegracionBase}
          alPrepararReversion={prepararReversionTarea}
          alRecuperarUltima={recuperarUltima}
          alAbrirDivision={(objId, tareaId, revision) => (modalDivisionParams = { objId, tareaId, revision })}
        />
      {/if}
    </div>
  {/if}
</div>

<!-- Modales -->
{#if modalCrear}
  <CrearObjetivo
    proyectoId={trabajoId}
    repoPath={contexto?.repo ?? ''}
    baseCommit={contexto?.base_commit ?? ''}
    archivos={contexto?.archivos ?? []}
    pruebas={contexto?.pruebas ?? []}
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
  <ModalDivision
    objetivoId={modalDivisionParams.objId}
    tareaId={modalDivisionParams.tareaId}
    revision={modalDivisionParams.revision}
    alCerrar={() => (modalDivisionParams = null)}
    alAplicar={() => {
      void cargarObjetivos();
      avisoExito = 'División aplicada al plan con éxito.';
    }}
  />
{/if}

<style>
  .modulo-persistente {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-height: 100vh;
  }
  .cabecera {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    flex-wrap: wrap;
  }
  .meta-fila {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 4px;
  }
  .btn-volver {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--txt2);
    font-size: 0.78125rem;
    font-weight: 600;
  }
  .btn-volver:hover {
    color: var(--txt);
  }
  .titulo {
    font-size: 2rem;
    font-weight: 700;
    margin: 0;
    letter-spacing: -0.02em;
    color: var(--txt);
  }
  .sub {
    margin: 6px 0 0;
    font-size: 0.875rem;
    color: var(--txt2);
    line-height: 1.45;
    max-width: 800px;
  }
  .contexto-trabajo {
    display: block;
    margin-top: 4px;
    color: var(--pri);
    font-weight: 600;
  }
  .cab-acciones {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  /* Banner de Operador Humano */
  .banner-operador {
    background: var(--atnf);
    border: 1px solid rgba(185, 121, 30, 0.35);
    border-radius: var(--r-md);
    padding: 12px 16px;
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--txt);
  }
  .banner-icono {
    color: var(--atn);
    flex: none;
  }
  .banner-texto {
    flex: 1;
    font-size: 0.84375rem;
  }
  .banner-texto strong {
    color: var(--atn);
  }
  .banner-texto p {
    margin: 2px 0 0;
    color: var(--txt2);
    font-size: 0.78125rem;
  }
  .btn-banner {
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--atn);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.78125rem;
    flex: none;
  }

  .alerta {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
  }
  .alerta.exito {
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    color: var(--ok);
    border: 1px solid var(--ok);
  }
  .btn-cerrar-alerta {
    margin-left: auto;
    font-size: 0.875rem;
    color: inherit;
    opacity: 0.7;
  }

  /* Herramientas y Filtros */
  .herramientas {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .buscador {
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-md);
    padding: 0 12px;
    height: 38px;
    min-width: 280px;
    flex: 1;
    max-width: 480px;
  }
  .buscador input {
    border: none;
    background: transparent;
    width: 100%;
    outline: none;
    font-size: 0.84375rem;
    color: var(--txt);
  }
  .btn-limpiar {
    color: var(--txt3);
    font-size: 0.75rem;
  }
  .filtros {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .btn-filtro {
    padding: 6px 12px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font-size: 0.78125rem;
    font-weight: 600;
  }
  .btn-filtro.activo {
    background: var(--panel);
    color: var(--txt);
    border-color: var(--linea2);
  }
  .btn-filtro.urgente {
    color: var(--atn);
  }
  .btn-filtro.urgente.activo {
    background: var(--atnf);
  }

  /* Maestro Detalle */
  .panel-contenido {
    display: grid;
    grid-template-columns: minmax(320px, 380px) 1fr;
    gap: 16px;
    align-items: start;
  }
  .col-lista {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .lista-tarjetas {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 10px;
  }
  .tarjeta-obj {
    width: 100%;
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 14px;
    display: grid;
    gap: 8px;
    text-align: left;
    transition: border-color 0.15s, background-color 0.15s;
  }
  .tarjeta-obj:hover {
    border-color: var(--linea2);
    background: var(--panel);
  }
  .tarjeta-obj.seleccionada {
    border-color: var(--pri);
    box-shadow: 0 0 0 1px var(--pri);
  }
  .tarjeta-obj.urgente {
    border-left: 3px solid var(--atn);
  }
  .cab-tarjeta {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .id-corto {
    font-size: 0.6875rem;
    color: var(--txt3);
  }
  .titulo-obj {
    font-size: 0.90625rem;
    color: var(--txt);
    line-height: 1.35;
  }
  .pie-tarjeta {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    color: var(--txt2);
  }
  .aviso-urgente {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.71875rem;
    color: var(--atn);
    font-weight: 600;
  }

  .badge-est {
    padding: 3px 8px;
    border-radius: 99px;
    font: 600 0.6875rem var(--mono);
    background: var(--panel);
    color: var(--txt2);
  }
  .badge-est.curso {
    background: var(--sel);
    color: var(--pri);
  }
  .badge-est.espera {
    background: var(--atnf);
    color: var(--atn);
  }
  .badge-est.verif {
    background: color-mix(in srgb, var(--ok) 20%, transparent);
    color: var(--ok);
  }

  .btn-pri {
    height: 36px;
    padding: 0 16px;
    border-radius: 9px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.8125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-sec {
    height: 36px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .btn-sm {
    height: 32px;
    padding: 0 10px;
  }

  .estado-vacio {
    padding: 48px 24px;
    text-align: center;
    display: grid;
    place-items: center;
    gap: 12px;
    color: var(--txt2);
  }
  .estado-vacio h2 {
    margin: 0;
    font-size: 1.125rem;
    color: var(--txt);
  }
  .estado-vacio p {
    margin: 0;
    max-width: 440px;
    font-size: 0.84375rem;
    line-height: 1.45;
  }

  @media (max-width: 860px) {
    .panel-contenido {
      grid-template-columns: 1fr;
    }
  }
</style>
