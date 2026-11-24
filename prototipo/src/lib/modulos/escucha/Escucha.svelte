<script lang="ts">
  import ModalAuditoria from './ModalAuditoria.svelte';
  import ModalSeguimiento from './ModalSeguimiento.svelte';
  import { filtrarReportes } from './filtros';
  import { onMount } from 'svelte';
  import { ir } from '$lib/estado/navegacion.svelte';
  import { abrirTrabajo, cargarTrabajos, trabajos } from '$lib/estado/trabajos.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    descargarArchivo,
    ETIQUETAS_ACCIONES,
    ETIQUETAS_ESTADO,
    ETIQUETAS_TIPO,
    parsearComprobante,
    servicioEscucha,
    type AdjuntoEscucha,
    type AuditoriaEscucha,
    type EstadoReporte,
    type PrioridadReporte,
    type ReporteEscucha,
    type TipoReporte,
  } from '$lib/servicios/escucha';

  // Estados principales de la vista
  let reportes = $state<ReporteEscucha[]>([]);
  let cargando = $state(true);
  let errorGeneral = $state<string | null>(null);
  let avisoExito = $state<string | null>(null);
  let ocupado = $state(false);

  // Filtros y búsqueda
  let consulta = $state('');
  let filtroEstado = $state<string>('todos');
  let filtroTipo = $state<string>('todos');
  let filtroPrioridad = $state<string>('todos');

  // Selección activa
  let seleccionadoId = $state<string | null>(null);
  const seleccionado = $derived(reportes.find((r) => r.id === seleccionadoId) || null);

  // Formulario de edición de seguimiento
  let estadoEditado = $state<EstadoReporte>('nuevo');
  let prioridadEditada = $state<PrioridadReporte>('media');
  let notasEditadas = $state('');
  let guardandoSeguimiento = $state(false);

  // Preparación para Fiber
  let objetivoFiber = $state('');
  let criteriosFiber = $state('');
  let guardandoFiber = $state(false);
  let creandoTrabajo = $state(false);

  // Modal / panel de auditoría
  let auditoria = $state<AuditoriaEscucha[]>([]);
  let cargandoAuditoria = $state(false);
  let pestanaAuditoria = $state(false);

  // Modal / panel de nuevo reporte manual (para recepción directa)
  let modalNuevo = $state(false);
  let nuevoTipo = $state<TipoReporte>('bug');
  let nuevoTitulo = $state('');
  let nuevaDescripcion = $state('');
  let nuevosPasos = $state('');
  let nuevoEsperado = $state('');
  let nuevaVersion = $state('');
  let nuevaPlataforma = $state('');
  let nuevoNombre = $state('');
  let nuevoEmail = $state('');
  let nuevoConsentimiento = $state(false);
  let nuevosArchivos = $state<AdjuntoEscucha[]>([]);
  let nuevoEnviando = $state(false);
  let nuevoError = $state<string | null>(null);

  // Consulta de seguimiento público con clave
  let modalSeguimiento = $state(false);
  let segId = $state('');
  let segToken = $state('');
  let segCargando = $state(false);
  let segResultado = $state<{
    id: string;
    title: string;
    kind: TipoReporte;
    status: EstadoReporte;
    history: Array<{ status: EstadoReporte; at: string }>;
    creado: string;
    actualizado: string;
  } | null>(null);
  let segError = $state<string | null>(null);

  // Detección de cambios sin guardar
  const cambiosPendientes = $derived.by(() => {
    if (!seleccionado) return false;
    return (
      seleccionado.status !== estadoEditado ||
      seleccionado.priority !== prioridadEditada ||
      (seleccionado.notes || '') !== notasEditadas
    );
  });

  // Lista filtrada reactiva
  const reportesFiltrados = $derived(filtrarReportes(
    reportes, consulta, filtroEstado, filtroTipo, filtroPrioridad,
  ));
  // Carga inicial
  onMount(() => {
    void cargarLista();
  });

  async function cargarLista() {
    cargando = true;
    errorGeneral = null;
    try {
      reportes = await servicioEscucha.listarReportes();
      if (reportes.length > 0 && !seleccionadoId) {
        seleccionarReporte(reportes[0]);
      }
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudieron cargar los reportes.';
    } finally {
      cargando = false;
    }
  }

  function seleccionarReporte(r: ReporteEscucha) {
    if (cambiosPendientes) {
      const confirmar = window.confirm(
        'Tienes cambios sin guardar en el reporte actual. ¿Deseas descartarlos?',
      );
      if (!confirmar) return;
    }
    seleccionadoId = r.id;
    estadoEditado = r.status;
    prioridadEditada = r.priority;
    notasEditadas = r.notes || '';

    // Inicializar campos de Fiber con la propuesta guardada o derivarlos del reporte
    if (r.mission) {
      objetivoFiber = r.mission.objective || '';
      criteriosFiber = r.mission.criteria || '';
    } else {
      const pasos = r.steps ? `\n\nPasos para reproducir:\n${r.steps}` : '';
      objetivoFiber = `${r.title}\n\n${r.description}${pasos}`.slice(0, 1200);
      criteriosFiber = r.expected || 'El software funciona correctamente según el comportamiento esperado.';
    }

    avisoExito = null;
    errorGeneral = null;
  }

  function limpiarFiltros() {
    consulta = '';
    filtroEstado = 'todos';
    filtroTipo = 'todos';
    filtroPrioridad = 'todos';
  }

  async function guardarSeguimiento() {
    if (!seleccionado || guardandoSeguimiento) return;
    guardandoSeguimiento = true;
    errorGeneral = null;
    avisoExito = null;

    try {
      const actualizado = await servicioEscucha.actualizarSeguimiento(
        seleccionado.id,
        {
          status: estadoEditado,
          priority: prioridadEditada,
          notes: notasEditadas.trim(),
        },
        seleccionado.history,
      );

      reportes = reportes.map((r) => (r.id === actualizado.id ? actualizado : r));
      avisoExito = 'Seguimiento guardado correctamente.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudo guardar el seguimiento.';
    } finally {
      guardandoSeguimiento = false;
    }
  }

  async function rotarClave() {
    if (!seleccionado || ocupado) return;
    const seguro = window.confirm(
      'La clave privada anterior dejará de funcionar de inmediato. ¿Deseas generar una nueva clave y descargar el nuevo comprobante?',
    );
    if (!seguro) return;

    ocupado = true;
    errorGeneral = null;
    try {
      const comp = await servicioEscucha.rotarClaveSeguimiento(seleccionado.id);
      descargarArchivo(`castor-seguimiento-${seleccionado.id.slice(0, 8)}.json`, comp);
      avisoExito = 'Clave de seguimiento reemplazada. El nuevo comprobante se descargó.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudo reemplazar la clave.';
    } finally {
      ocupado = false;
    }
  }

  async function guardarPropuestaFiber() {
    if (!seleccionado || guardandoFiber) return;
    const obj = objetivoFiber.trim();
    const crit = criteriosFiber.trim();
    if (!obj) {
      errorGeneral = 'Especifica el objetivo para la misión de Fiber.';
      return;
    }
    if (!crit) {
      errorGeneral = 'Especifica los criterios de aceptación para Fiber.';
      return;
    }

    guardandoFiber = true;
    errorGeneral = null;
    avisoExito = null;

    try {
      const mision = await servicioEscucha.guardarPropuestaMision(
        seleccionado.id,
        seleccionado.title,
        obj,
        crit,
      );
      seleccionado.mission = mision;
      reportes = reportes.map((r) => (r.id === seleccionado.id ? { ...r, mission: mision } : r));
      avisoExito = 'Propuesta de misión guardada. Puedes exportarla o crear el trabajo en Supabase.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudo guardar la propuesta.';
    } finally {
      guardandoFiber = false;
    }
  }

  function exportarJsonFiber() {
    if (!seleccionado?.mission) return;
    descargarArchivo(`castor-mision-${seleccionado.id.slice(0, 8)}.json`, seleccionado.mission);
    avisoExito = 'Archivo de propuesta JSON exportado para Fiber.';
  }

  /** Crea un trabajo real en la tabla `trabajos` de Supabase a partir del reporte revisado. */
  async function transferirATrabajoFiber() {
    if (!seleccionado || creandoTrabajo) return;
    const obj = objetivoFiber.trim();
    const crit = criteriosFiber.trim();
    if (!obj || !crit) {
      errorGeneral = 'Revisa y completa el objetivo y los criterios antes de crear el trabajo.';
      return;
    }

    creandoTrabajo = true;
    errorGeneral = null;
    avisoExito = null;

    try {
      const { trabajoId, titulo } = await servicioEscucha.crearTrabajoParaFiber(
        seleccionado,
        obj,
        crit,
      );

      seleccionado.trabajo_id = trabajoId;
      reportes = reportes.map((r) => (r.id === seleccionado.id ? { ...r, trabajo_id: trabajoId } : r));
      avisoExito = `Trabajo «${titulo}» creado en Supabase con éxito.`;

      // Actualizar la lista global de trabajos si está montada
      void cargarTrabajos();
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudo crear el trabajo en Supabase.';
    } finally {
      creandoTrabajo = false;
    }
  }

  function irAlTrabajoCreado() {
    if (!seleccionado?.trabajo_id) return;
    ir('trabajos');
    abrirTrabajo(seleccionado.trabajo_id);
  }

  async function verAuditoria() {
    pestanaAuditoria = true;
    cargandoAuditoria = true;
    try {
      auditoria = await servicioEscucha.listarAuditoria(seleccionado?.id);
    } catch (err) {
      console.error('Error al cargar auditoría:', err);
    } finally {
      cargandoAuditoria = false;
    }
  }

  // Carga de adjuntos en formulario nuevo
  async function alSeleccionarArchivos(e: Event) {
    const input = e.target as HTMLInputElement;
    const files = input.files;
    if (!files || files.length === 0) return;

    if (nuevosArchivos.length + files.length > 3) {
      nuevoError = 'Se admite un máximo de tres adjuntos por reporte.';
      input.value = '';
      return;
    }

    nuevoError = null;
    for (const f of Array.from(files)) {
      if (f.size > 3 * 1024 * 1024) {
        nuevoError = `El archivo ${f.name} excede el límite de 3 MiB.`;
        continue;
      }
      const mime = /\.(txt|log)$/i.test(f.name) ? 'text/plain' : f.type;
      if (!['image/png', 'image/jpeg', 'image/webp', 'text/plain'].includes(mime)) {
        nuevoError = `Tipo no admitido para ${f.name}. Solo PNG, JPEG, WebP y texto/logs.`;
        continue;
      }

      const reader = new FileReader();
      reader.onload = () => {
        const resultado = reader.result as string;
        const b64 = resultado.split(',')[1] || '';
        nuevosArchivos = [
          ...nuevosArchivos,
          {
            id: crypto.randomUUID(),
            nombre: f.name,
            mime,
            datos: b64,
            tamano: f.size,
          },
        ];
      };
      reader.readAsDataURL(f);
    }
    input.value = '';
  }

  function eliminarAdjuntoNuevo(id: string) {
    nuevosArchivos = nuevosArchivos.filter((a) => a.id !== id);
  }

  async function enviarNuevoReporte(e: SubmitEvent) {
    e.preventDefault();
    if (nuevoEnviando) return;
    nuevoError = null;

    if (!nuevoTitulo.trim()) {
      nuevoError = 'El título es obligatorio.';
      return;
    }
    if (!nuevaDescripcion.trim()) {
      nuevoError = 'La descripción es obligatoria.';
      return;
    }

    nuevoEnviando = true;
    try {
      const { reporte, comprobante } = await servicioEscucha.crearReporte(
        {
          kind: nuevoTipo,
          title: nuevoTitulo,
          description: nuevaDescripcion,
          steps: nuevosPasos,
          expected: nuevoEsperado,
          version: nuevaVersion,
          platform: nuevaPlataforma,
          name: nuevoNombre,
          email: nuevoEmail,
          consent: nuevoConsentimiento,
        },
        nuevosArchivos,
      );

      reportes = [reporte, ...reportes];
      seleccionarReporte(reporte);

      // Descargar comprobante de seguimiento
      descargarArchivo(`castor-seguimiento-${reporte.id.slice(0, 8)}.json`, comprobante);

      // Limpiar formulario y cerrar modal
      nuevoTitulo = '';
      nuevaDescripcion = '';
      nuevosPasos = '';
      nuevoEsperado = '';
      nuevaVersion = '';
      nuevaPlataforma = '';
      nuevoNombre = '';
      nuevoEmail = '';
      nuevoConsentimiento = false;
      nuevosArchivos = [];
      modalNuevo = false;

      avisoExito = 'Reporte creado con éxito. El comprobante de seguimiento se descargó en tu equipo.';
    } catch (err) {
      nuevoError = err instanceof Error ? err.message : 'No se pudo crear el reporte.';
    } finally {
      nuevoEnviando = false;
    }
  }

  // Consulta de seguimiento público
  async function cargarComprobanteArchivo(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    segError = null;
    try {
      const texto = await file.text();
      const comp = parsearComprobante(texto);
      segId = comp.id;
      segToken = comp.tracking_token;
    } catch (err) {
      segError = err instanceof Error ? err.message : 'Error al leer el archivo.';
    }
    input.value = '';
  }

  async function consultarSeguimiento() {
    if (!segId.trim() || !segToken.trim() || segCargando) return;
    segCargando = true;
    segError = null;
    segResultado = null;

    try {
      segResultado = await servicioEscucha.consultarSeguimientoPublico(segId.trim(), segToken.trim());
    } catch (err) {
      segError = err instanceof Error ? err.message : 'No se pudo consultar el seguimiento.';
    } finally {
      segCargando = false;
    }
  }
</script>

<div class="escucha-modulo tablero">
  <!-- Cabecera principal -->
  <header class="escucha-cab">
    <div class="cab-info">
      <span class="mono">Castor · Gestión de retroalimentación</span>
      <h1 class="escucha-titulo">Escucha</h1>
      <p class="escucha-sub">
        Bandeja de reportes de errores, ideas y experiencias. Clasificación, seguimiento con clave privada y preparación de misiones para Fiber.
      </p>
    </div>
    <div class="cab-acciones">
      <button
        type="button"
        class="btn-sec"
        onclick={() => {
          modalSeguimiento = true;
          segResultado = null;
          segError = null;
        }}
      >
        <Icono nombre="ojo" />Consultar seguimiento
      </button>
      <button
        type="button"
        class="btn-pri"
        onclick={() => {
          modalNuevo = true;
          nuevoError = null;
        }}
      >
        <Icono nombre="mas" />Nuevo reporte
      </button>
    </div>
  </header>

  {#if avisoExito}
    <div class="alerta exito" role="status">
      <Icono nombre="check" />
      <span>{avisoExito}</span>
      <button type="button" class="btn-cerrar-aviso" onclick={() => (avisoExito = null)}>✕</button>
    </div>
  {/if}

  {#if errorGeneral}
    <div class="alerta error" role="alert">
      <Icono nombre="alerta" />
      <span>{errorGeneral}</span>
      <button type="button" class="btn-cerrar-aviso" onclick={() => (errorGeneral = null)}>✕</button>
    </div>
  {/if}

  <!-- Barra de búsqueda y filtros -->
  <div class="barra-herramientas">
    <div class="buscador">
      <Icono nombre="buscar" />
      <input
        type="search"
        placeholder="Buscar por referencia, título, descripción, pasos o contacto…"
        bind:value={consulta}
        aria-label="Buscar en reportes de Escucha"
      />
      {#if consulta}
        <button type="button" class="btn-limpiar" onclick={() => (consulta = '')}>✕</button>
      {/if}
    </div>

    <div class="filtros-grupo">
      <label class="filtro-item">
        <span>Estado:</span>
        <select bind:value={filtroEstado}>
          <option value="todos">Todos ({reportes.length})</option>
          <option value="nuevo">Nuevo</option>
          <option value="en_revision">En revisión</option>
          <option value="planificado">Planificado</option>
          <option value="resuelto">Resuelto</option>
          <option value="cerrado">Cerrado</option>
        </select>
      </label>

      <label class="filtro-item">
        <span>Tipo:</span>
        <select bind:value={filtroTipo}>
          <option value="todos">Todos los tipos</option>
          <option value="bug">Error (bug)</option>
          <option value="recomendacion">Idea</option>
          <option value="experiencia">Experiencia</option>
        </select>
      </label>

      <label class="filtro-item">
        <span>Prioridad:</span>
        <select bind:value={filtroPrioridad}>
          <option value="todos">Todas</option>
          <option value="alta">Alta</option>
          <option value="media">Media</option>
          <option value="baja">Baja</option>
        </select>
      </label>

      {#if consulta || filtroEstado !== 'todos' || filtroTipo !== 'todos' || filtroPrioridad !== 'todos'}
        <button type="button" class="btn-reset" onclick={limpiarFiltros}>Limpiar</button>
      {/if}
    </div>
  </div>

  <!-- Contenedor Maestro-Detalle -->
  <div class="panel-maestro-detalle">
    <!-- Columna Izquierda: Bandeja de reportes -->
    <aside class="col-bandeja">
      <div class="bandeja-cab">
        <span class="mono">BANDEJA FDE</span>
        <span class="cuenta-badge">{reportesFiltrados.length}</span>
      </div>

      {#if cargando}
        <div class="estado-vacio">
          <Icono nombre="girando" />
          <p>Cargando reportes desde Supabase…</p>
        </div>
      {:else if reportesFiltrados.length === 0}
        <div class="estado-vacio">
          {#if reportes.length === 0}
            <Icono nombre="onda" />
            <b>Sin reportes todavía</b>
            <p>La bandeja está vacía. Puedes registrar uno con «Nuevo reporte».</p>
          {:else}
            <Icono nombre="buscar" />
            <b>Sin coincidencias</b>
            <p>Ningún reporte coincide con los filtros seleccionados.</p>
            <button type="button" class="btn-sec btn-sm" onclick={limpiarFiltros}>Restablecer filtros</button>
          {/if}
        </div>
      {:else}
        <ul class="lista-reportes">
          {#each reportesFiltrados as r (r.id)}
            <li>
              <button
                type="button"
                class="tarjeta-reporte"
                class:activo={r.id === seleccionadoId}
                onclick={() => seleccionarReporte(r)}
              >
                <div class="tarjeta-top">
                  <span class="id-ref mono">#{r.id.slice(0, 8)}</span>
                  <span class="badge-tipo {r.kind}">{ETIQUETAS_TIPO[r.kind]}</span>
                  <span class="badge-prioridad {r.priority}">{r.priority}</span>
                </div>
                <div class="tarjeta-titulo">{r.title}</div>
                <div class="tarjeta-pie">
                  <span class="badge-estado {r.status}">{ETIQUETAS_ESTADO[r.status]}</span>
                  {#if r.trabajo_id}
                    <span class="badge-fiber" title="Trabajo creado en Supabase">
                      <Icono nombre="check" />Fiber
                    </span>
                  {/if}
                  <span class="fecha-rel">{new Date(r.creado).toLocaleDateString('es', { day: 'numeric', month: 'short' })}</span>
                </div>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </aside>

    <!-- Columna Derecha: Detalle del reporte seleccionado -->
    <main class="col-detalle">
      {#if !seleccionado}
        <div class="estado-vacio grande">
          <Icono nombre="onda" />
          <h2>Selecciona un reporte</h2>
          <p>Elige un reporte de la bandeja para revisar detalles, actualizar clasificación y preparar la misión para Fiber.</p>
        </div>
      {:else}
        <article class="detalle-contenido">
          <!-- Encabezado del reporte -->
          <header class="detalle-cab">
            <div class="detalle-meta">
              <span class="mono">REFERENCIA #{seleccionado.id}</span>
              <span class="badge-tipo {seleccionado.kind}">{ETIQUETAS_TIPO[seleccionado.kind]}</span>
              <span class="fecha-hora">Recibido {new Date(seleccionado.creado).toLocaleString('es')}</span>
            </div>
            <h2 class="detalle-titulo">{seleccionado.title}</h2>

            <div class="detalle-contacto">
              {#if seleccionado.consent && (seleccionado.name || seleccionado.email)}
                <span class="contacto-dato"><Icono nombre="usuario" />{seleccionado.name || 'Sin nombre'}</span>
                {#if seleccionado.email}
                  <span class="contacto-dato">✉ {seleccionado.email}</span>
                {/if}
              {:else}
                <span class="contacto-dato muted"><Icono nombre="candado" />Reporte anónimo (sin datos de contacto)</span>
              {/if}
              {#if seleccionado.version}
                <span class="contacto-dato mono">v{seleccionado.version}</span>
              {/if}
              {#if seleccionado.platform}
                <span class="contacto-dato mono">{seleccionado.platform}</span>
              {/if}
            </div>
          </header>

          <!-- Sección 1: Contenido reportado -->
          <section class="bloque-seccion">
            <h3 class="seccion-subtitulo">Descripción del problema o propuesta</h3>
            <p class="texto-cuerpo">{seleccionado.description}</p>

            {#if seleccionado.steps}
              <h4 class="seccion-subsubtitulo">Pasos para reproducir</h4>
              <pre class="bloque-codigo">{seleccionado.steps}</pre>
            {/if}

            {#if seleccionado.expected}
              <h4 class="seccion-subsubtitulo">Resultado esperado</h4>
              <p class="texto-cuerpo">{seleccionado.expected}</p>
            {/if}

            <!-- Adjuntos -->
            {#if seleccionado.adjuntos && seleccionado.adjuntos.length > 0}
              <h4 class="seccion-subsubtitulo">Archivos adjuntos ({seleccionado.adjuntos.length})</h4>
              <div class="lista-adjuntos">
                {#each seleccionado.adjuntos as adj (adj.id)}
                  <div class="item-adjunto">
                    <Icono nombre="adjunto" />
                    <div class="adj-info">
                      <b class="adj-nombre">{adj.nombre}</b>
                      <span class="adj-tamano mono">{(adj.tamano / 1024).toFixed(1)} KB · {adj.mime}</span>
                    </div>
                    <button
                      type="button"
                      class="btn-sec btn-sm"
                      onclick={() => descargarArchivo(adj.nombre, atob(adj.datos), adj.mime)}
                    >
                      <Icono nombre="descargar" />Descargar
                    </button>
                  </div>
                {/each}
              </div>
            {/if}
          </section>

          <!-- Sección 2: Clasificación y Seguimiento FDE -->
          <section class="bloque-seccion">
            <div class="seccion-cab">
              <h3 class="seccion-subtitulo">Clasificación y notas internas</h3>
              {#if cambiosPendientes}
                <span class="badge-cambios">Cambios sin guardar</span>
              {/if}
            </div>

            <div class="fila-campos">
              <label class="campo-label">
                <span>Estado actual:</span>
                <select bind:value={estadoEditado} class="input-select">
                  <option value="nuevo">Nuevo</option>
                  <option value="en_revision">En revisión</option>
                  <option value="planificado">Planificado</option>
                  <option value="resuelto">Resuelto</option>
                  <option value="cerrado">Cerrado</option>
                </select>
              </label>

              <label class="campo-label">
                <span>Prioridad:</span>
                <select bind:value={prioridadEditada} class="input-select">
                  <option value="alta">Alta</option>
                  <option value="media">Media</option>
                  <option value="baja">Baja</option>
                </select>
              </label>
            </div>

            <label class="campo-label">
              <span>Notas internas del FDE (privadas, nunca visibles en el seguimiento público):</span>
              <textarea
                bind:value={notasEditadas}
                rows="4"
                maxlength="5000"
                placeholder="Escribe análisis interno, contexto o acuerdos técnicos…"
              ></textarea>
            </label>

            <div class="barra-acciones-form">
              <button
                type="button"
                class="btn-pri"
                disabled={!cambiosPendientes || guardandoSeguimiento}
                onclick={guardarSeguimiento}
              >
                {guardandoSeguimiento ? 'Guardando…' : 'Guardar seguimiento'}
              </button>
            </div>

            <!-- Historial de estados -->
            {#if seleccionado.history && seleccionado.history.length > 0}
              <details class="acordeon-historial">
                <summary class="mono">Historial de cambios de estado ({seleccionado.history.length})</summary>
                <ol class="linea-historial">
                  {#each seleccionado.history as h, idx (idx)}
                    <li>
                      <span class="h-punto"></span>
                      <div class="h-datos">
                        <b>{ETIQUETAS_ESTADO[h.status] || h.status}</b>
                        <span class="mono h-fecha">{new Date(h.at).toLocaleString('es')}</span>
                      </div>
                    </li>
                  {/each}
                </ol>
              </details>
            {/if}
          </section>

          <!-- Sección 3: REPORTE → FIBER (Punto 4 de la tarea) -->
          <section class="bloque-seccion fibra-box">
            <div class="fibra-cab">
              <div>
                <span class="mono">INTEGRACIÓN CON FIBER</span>
                <h3 class="seccion-subtitulo">Reporte → Fiber</h3>
              </div>
              {#if seleccionado.trabajo_id}
                <span class="badge-trabajo-creado">
                  <Icono nombre="check" />Trabajo activo en Supabase
                </span>
              {/if}
            </div>

            <p class="fibra-guia">
              Revisa y sintetiza el objetivo y los criterios de aceptación antes de enviarlo a Fiber.
              Al crear el trabajo en Supabase, quedará registrado en tu tablero de trabajos y podrás lanzarlo directamente.
            </p>

            <div class="campo-label">
              <span>Objetivo de la misión (hasta 5000 caracteres):</span>
              <textarea
                bind:value={objetivoFiber}
                rows="4"
                maxlength="5000"
                placeholder="Objetivo conciso para los agentes de Fiber…"
              ></textarea>
            </div>

            <div class="campo-label">
              <span>Criterios de aceptación (hasta 3000 caracteres):</span>
              <textarea
                bind:value={criteriosFiber}
                rows="3"
                maxlength="3000"
                placeholder="Criterios verificables (ej: pruebas pasan, comportamiento corregido)…"
              ></textarea>
            </div>

            <div class="fibra-botones">
              <button
                type="button"
                class="btn-sec"
                disabled={guardandoFiber}
                onclick={guardarPropuestaFiber}
              >
                {guardandoFiber ? 'Guardando…' : 'Guardar propuesta'}
              </button>

              {#if seleccionado.mission}
                <button type="button" class="btn-sec" onclick={exportarJsonFiber}>
                  <Icono nombre="descargar" />Exportar JSON
                </button>
              {/if}

              {#if seleccionado.trabajo_id}
                <button type="button" class="btn-pri" onclick={irAlTrabajoCreado}>
                  <Icono nombre="sig" />Abrir en Trabajos y Lanzar
                </button>
              {:else}
                <button
                  type="button"
                  class="btn-pri"
                  disabled={creandoTrabajo}
                  onclick={transferirATrabajoFiber}
                >
                  <Icono nombre="play" />
                  {creandoTrabajo ? 'Creando en Supabase…' : 'Crear trabajo en Supabase'}
                </button>
              {/if}
            </div>
          </section>

          <!-- Sección 4: Clave y Auditoría -->
          <section class="bloque-seccion dos-columnas">
            <div>
              <h4 class="seccion-subsubtitulo">Comprobante de seguimiento</h4>
              <p class="texto-ayuda">
                El usuario consulta el estado con su clave privada. Solo se guarda el hash. Si el usuario perdió su clave, puedes generar una nueva.
              </p>
              <button type="button" class="btn-sec btn-sm" disabled={ocupado} onclick={rotarClave}>
                Reemplazar clave privada
              </button>
            </div>

            <div>
              <h4 class="seccion-subsubtitulo">Auditoría de acciones</h4>
              <p class="texto-ayuda">
                Registro persistente de triaje, rotación de claves y preparación de misiones.
              </p>
              <button type="button" class="btn-sec btn-sm" onclick={verAuditoria}>
                Ver registro de auditoría
              </button>
            </div>
          </section>
        </article>
      {/if}
    </main>
  </div>
</div>

<!-- Modal: Registro de Auditoría -->
{#if pestanaAuditoria}<ModalAuditoria {auditoria} {cargandoAuditoria} onclose={() => pestanaAuditoria = false} />{/if}
<!-- Modal: Nuevo Reporte Manual -->
{#if modalNuevo}
  <div class="modal-fondo" role="dialog" aria-modal="true">
    <div class="modal-caja grande">
      <div class="modal-cab">
        <h3>Registrar nuevo reporte en Escucha</h3>
        <button type="button" class="btn-cerrar" onclick={() => (modalNuevo = false)}>✕</button>
      </div>
      <form onsubmit={enviarNuevoReporte}>
        <div class="modal-cuerpo">
          {#if nuevoError}
            <div class="alerta error">{nuevoError}</div>
          {/if}

          <div class="fila-campos">
            <label class="campo-label">
              <span>Tipo de reporte:*</span>
              <select bind:value={nuevoTipo} class="input-select">
                <option value="bug">Error (bug)</option>
                <option value="recomendacion">Idea o recomendación</option>
                <option value="experiencia">Experiencia de uso</option>
              </select>
            </label>

            <label class="campo-label">
              <span>Título resumen:*</span>
              <input type="text" bind:value={nuevoTitulo} maxlength="160" placeholder="Ej: Error al calcular presupuesto" required />
            </label>
          </div>

          <label class="campo-label">
            <span>Descripción detallada:*</span>
            <textarea bind:value={nuevaDescripcion} rows="3" maxlength="5000" placeholder="Describe claramente lo sucedido…" required></textarea>
          </label>

          <label class="campo-label">
            <span>Pasos para reproducir (opcional):</span>
            <textarea bind:value={nuevosPasos} rows="2" maxlength="5000" placeholder="1. Abrir menú… 2. Presionar botón…"></textarea>
          </label>

          <label class="campo-label">
            <span>Resultado esperado (opcional):</span>
            <textarea bind:value={nuevoEsperado} rows="2" maxlength="3000" placeholder="Qué se esperaba que sucediera…"></textarea>
          </label>

          <div class="fila-campos">
            <label class="campo-label">
              <span>Nombre (opcional):</span>
              <input type="text" bind:value={nuevoNombre} maxlength="80" placeholder="Tu nombre o empresa" />
            </label>
            <label class="campo-label">
              <span>Correo electrónico (opcional):</span>
              <input type="email" bind:value={nuevoEmail} maxlength="120" placeholder="correo@ejemplo.com" />
            </label>
          </div>

          <label class="check-label">
            <input type="checkbox" bind:checked={nuevoConsentimiento} />
            <span>Acepto compartir mi contacto para dar seguimiento al reporte.</span>
          </label>

          <!-- Adjuntos en nuevo reporte -->
          <div class="adjuntos-seccion">
            <div class="adj-cab">
              <span>Adjuntos (PNG, JPEG, WebP o registros .log/.txt, máx 3 archivos, 3 MiB sumados):</span>
              <label class="btn-subir">
                <Icono nombre="mas" />Añadir archivos
                <input type="file" multiple accept=".png,.jpg,.jpeg,.webp,.txt,.log" onchange={alSeleccionarArchivos} hidden />
              </label>
            </div>

            {#if nuevosArchivos.length > 0}
              <ul class="lista-adj-nuevo">
                {#each nuevosArchivos as a (a.id)}
                  <li>
                    <span>{a.nombre} ({(a.tamano / 1024).toFixed(1)} KB)</span>
                    <button type="button" class="btn-elim-adj" onclick={() => eliminarAdjuntoNuevo(a.id)}>✕</button>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        </div>

        <div class="modal-pie">
          <button type="button" class="btn-sec" onclick={() => (modalNuevo = false)}>Cancelar</button>
          <button type="submit" class="btn-pri" disabled={nuevoEnviando}>
            {nuevoEnviando ? 'Guardando…' : 'Crear reporte y descargar comprobante'}
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}

<!-- Modal: Consulta de Seguimiento con Clave -->
{#if modalSeguimiento}<ModalSeguimiento bind:segId bind:segToken {segCargando} {segError} {segResultado} {cargarComprobanteArchivo} {consultarSeguimiento} onclose={() => modalSeguimiento = false} />{/if}

<style src="./Escucha.css"></style>
