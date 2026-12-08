<script lang="ts">
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { resumirReportes } from '$lib/ui/pagina/metricasHerramientasModelo';
  import DetalleReporte from './DetalleReporte.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import "./escucha.css";
  import { onMount } from 'svelte';

  import { abrirTrabajo, cargarTrabajos, trabajos } from '$lib/estado/trabajos.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import ModalAuditoria from './ModalAuditoria.svelte';
  import FiltrosReportes from './FiltrosReportes.svelte';
  import BandejaReportes from './BandejaReportes.svelte';
  import { filtrarReportes } from './filtrarReportes';
  import ModalNuevoReporte from './ModalNuevoReporte.svelte';
  import ModalSeguimiento from './ModalSeguimiento.svelte';
  import {
    descargarArchivo, ETIQUETAS_ESTADO,
    parsearComprobante,
    servicioEscucha,
    type AdjuntoEscucha,
    type AuditoriaEscucha,
    type EstadoReporte,
    type PrioridadReporte,
    type ReporteEscucha,
    type TipoReporte,
  } from '$lib/servicios/escucha';
  import {
    leerArchivoParaAdjunto,
    MAX_ADJUNTOS,
    MAX_BYTES_TOTAL,
  } from '$lib/servicios/escuchaComun';

  // Estados principales de la vista
  let reportes = $state<ReporteEscucha[]>([]);
  let cargando = $state(true);
  let errorCarga = $state('');
  let cargado = $state(false);
  let conPuntero = $state(false);
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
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
  let nuevoNombre = $state('');
  let nuevoEmail = $state('');
  let nuevoConsentimiento = $state(false);
  let nuevosArchivos = $state<AdjuntoEscucha[]>([]);
  let cargandoArchivos = $state(false);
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
  const resumen = $derived(resumirReportes(reportes));
  const reportesFiltrados = $derived(filtrarReportes(reportes, { consulta, estado: filtroEstado, tipo: filtroTipo, prioridad: filtroPrioridad }));
  const mutando = $derived(guardandoSeguimiento || guardandoFiber || creandoTrabajo || ocupado);

  // Carga inicial
  onMount(() => {
    void cargarLista();
  });

  async function cargarLista() {
    cargando = true;
    try {
      const lista = await servicioEscucha.listarReportes();
      if (cambiosPendientes && seleccionado && !lista.some(r => r.id === seleccionadoId)) {
        errorCarga = 'El reporte abierto ya no está en la bandeja. Se conservan los cambios sin guardar.';
        return;
      }
      const anterior = seleccionadoId;
      const conservarEdicion = cambiosPendientes;
      reportes = lista;
      const actual = lista.find(r => r.id === anterior) ?? lista[0];
      if (!conservarEdicion && actual) aplicarSeleccion(actual, false);
      if (!actual) seleccionadoId = null;
      errorCarga = '';
      cargado = true;
    } catch (err) {
      errorCarga = err instanceof Error ? err.message : 'No se pudieron cargar los reportes.';
    } finally {
      cargando = false;
    }
  }

  function seleccionarReporte(r: ReporteEscucha, puntero = false) {
    if (mutando) return;
    if (seleccionadoId === r.id && cambiosPendientes) return;
    if (cambiosPendientes) {
      const confirmar = window.confirm(
        'Tienes cambios sin guardar en el reporte actual. ¿Deseas descartarlos?',
      );
      if (!confirmar) return;
    }
    aplicarSeleccion(r, puntero);
  }

  function aplicarSeleccion(r: ReporteEscucha, puntero: boolean) {
    conPuntero = puntero;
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
      criteriosFiber = r.expected ?? '';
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
      descargarArchivo(`quimera-seguimiento-${seleccionado.id.slice(0, 8)}.json`, comp);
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
    descargarArchivo(`quimera-mision-${seleccionado.id.slice(0, 8)}.json`, seleccionado.mission);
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
    irSeccion('trabajos');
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
    if (!files || files.length === 0 || cargandoArchivos) return;

    const lista = Array.from(files);
    if (nuevosArchivos.length + lista.length > MAX_ADJUNTOS) {
      nuevoError = 'Se admite un máximo de tres adjuntos por reporte.';
      input.value = '';
      return;
    }

    nuevoError = null;
    cargandoArchivos = true;
    try {
      const agregados: AdjuntoEscucha[] = [];
      let bytesAcumulados = nuevosArchivos.reduce((acc, a) => acc + a.tamano, 0);
      for (const f of lista) {
        if (f.size > MAX_BYTES_TOTAL || bytesAcumulados + f.size > MAX_BYTES_TOTAL) {
          nuevoError = `El archivo ${f.name} excede el límite de 3 MiB.`;
          continue;
        }
        if (nuevosArchivos.length + agregados.length >= MAX_ADJUNTOS) {
          nuevoError = 'Se admite un máximo de tres adjuntos por reporte.';
          break;
        }
        try {
          const adjunto = await leerArchivoParaAdjunto(f);
          bytesAcumulados += f.size;
          agregados.push(adjunto);
        } catch (err) {
          nuevoError = err instanceof Error ? err.message : `No se pudo leer el archivo ${f.name}.`;
        }
      }
      if (agregados.length > 0) {
        nuevosArchivos = [...nuevosArchivos, ...agregados];
      }
    } catch (err) {
      nuevoError = err instanceof Error ? err.message : 'No se pudieron leer los archivos adjuntos.';
    } finally {
      cargandoArchivos = false;
      input.value = '';
    }
  }

  function eliminarAdjuntoNuevo(id: string) {
    nuevosArchivos = nuevosArchivos.filter((a) => a.id !== id);
  }

  async function enviarNuevoReporte(e: SubmitEvent) {
    e.preventDefault();
    if (nuevoEnviando || cargandoArchivos) return;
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
          name: nuevoNombre,
          email: nuevoEmail,
          consent: nuevoConsentimiento,
        },
        nuevosArchivos,
      );

      reportes = [reporte, ...reportes];
      seleccionarReporte(reporte);

      // Descargar comprobante de seguimiento
      descargarArchivo(`quimera-seguimiento-${reporte.id.slice(0, 8)}.json`, comprobante);

      // Limpiar formulario y cerrar modal
      nuevoTitulo = '';
      nuevaDescripcion = '';
      nuevosPasos = '';
      nuevoEsperado = '';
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

<div class="escucha-ambito">
<section class="panel-aplicacion vista-escritorio" aria-label="Reportes">
  <PaginaHerramienta titulo="Reportes" expandir ocupado={cargando}>
    {#snippet secundarias()}
      <button class="control-vista" data-cierra-popover onclick={cargarLista} disabled={cargando || mutando || nuevoEnviando}><Icono nombre="girando" />{errorCarga ? 'Reintentar' : 'Actualizar'}</button>
      <button
        type="button"
        class="control-vista"
        data-cierra-popover
        onclick={() => {
          modalSeguimiento = true;
          segResultado = null;
          segError = null;
        }}
      >
        <Icono nombre="ojo" />Consultar seguimiento
      </button>
    {/snippet}
    {#snippet principal()}
      <button
        type="button"
        class="control-vista primaria-vista"
        use:relleno
        onclick={() => {
          modalNuevo = true;
          nuevoError = null;
        }}
      >
        <Icono nombre="mas" /><EtiquetaRodante>Nuevo reporte</EtiquetaRodante>
      </button>
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="En bandeja" valor={cargado ? resumen.bandeja : undefined} />
      <TarjetaMetrica etiqueta="En seguimiento" valor={cargado ? resumen.seguimiento : undefined} />
      <TarjetaMetrica etiqueta="Resueltos" valor={cargado ? resumen.resueltos : undefined} />
      <TarjetaMetrica etiqueta="Cerrados" valor={cargado ? resumen.cerrados : undefined} />
    {/snippet}
    {#if errorCarga}
      <Tarjeta>
        <EstadoVacio tipo="error" titulo={cargado ? 'Reportes sin actualizar' : 'No se pudieron cargar los reportes'} detalle={errorCarga}>
          <button class="control-vista" onclick={cargarLista} disabled={cargando || mutando || nuevoEnviando}>Reintentar</button>
        </EstadoVacio>
      </Tarjeta>
    {/if}

    {#if avisoExito}
      <div class="alerta exito" role="status">
        <Icono nombre="check" />
        <span>{avisoExito}</span>
        <button type="button" class="b fantasma chico solo-icono btn-cerrar-aviso" aria-label="Cerrar confirmación" onclick={() => (avisoExito = null)}><Icono nombre="cerrar" /></button>
      </div>
    {/if}

    {#if errorGeneral}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{errorGeneral}</span>
        <button type="button" class="b fantasma chico solo-icono btn-cerrar-aviso" aria-label="Cerrar aviso de error" onclick={() => (errorGeneral = null)}><Icono nombre="cerrar" /></button>
      </div>
    {/if}

    {#if reportes.length}
      <FiltrosReportes bind:consulta bind:filtroEstado bind:filtroTipo bind:filtroPrioridad total={reportes.length} {limpiarFiltros} />
    {/if}
    {#if reportesFiltrados.length || seleccionado}
      <div class="columnas-herramienta">
        <Tarjeta titulo="Bandeja">
          {#if reportesFiltrados.length}
            <BandejaReportes {reportesFiltrados} {cargando} {mutando} {seleccionadoId} {seleccionarReporte} />
          {:else}
            <EstadoVacio icono="buscar" titulo="Sin coincidencias">
              <button class="control-vista" onclick={limpiarFiltros}>Restablecer filtros</button>
            </EstadoVacio>
          {/if}
        </Tarjeta>
        {#if seleccionado}
          <Tarjeta>
          {#key seleccionado.id}
            <div in:alternarMovimiento={fundido}>
              <DetalleReporte {seleccionado} bind:estadoEditado bind:prioridadEditada bind:notasEditadas bind:objetivoFiber bind:criteriosFiber {cambiosPendientes} {guardandoSeguimiento} {guardandoFiber} {creandoTrabajo} {ocupado} {guardarSeguimiento} {guardarPropuestaFiber} {exportarJsonFiber} {transferirATrabajoFiber} {irAlTrabajoCreado} {rotarClave} {verAuditoria} />
            </div>
          {/key}
          </Tarjeta>
        {/if}
      </div>
    {:else if !errorCarga}
      <Tarjeta>
        {#if cargando || !cargado}
          <CargaEscritorio mensaje="Cargando reportes…" />
        {:else if reportes.length}
          <EstadoVacio icono="buscar" titulo="Sin coincidencias">
            <button class="control-vista" onclick={limpiarFiltros}>Restablecer filtros</button>
          </EstadoVacio>
        {:else}
          <EstadoVacio icono="onda" titulo="Todavía no hay reportes">
            <button class="control-vista" onclick={() => { modalNuevo = true; nuevoError = null; }}>Nuevo reporte</button>
          </EstadoVacio>
        {/if}
      </Tarjeta>
    {/if}
    <ComoFunciona>
      <p>La bandeja reúne los reportes nuevos del portal de Escucha y los que registres aquí. Los reportes en revisión o planificados cuentan como seguimiento.</p>
    </ComoFunciona>
  </PaginaHerramienta>
</section>

{#if pestanaAuditoria}
  <ModalAuditoria {auditoria} {cargandoAuditoria} alCerrar={() => (pestanaAuditoria = false)} />
{/if}

{#if modalNuevo}
  <ModalNuevoReporte
    bind:nuevoTipo bind:nuevoTitulo bind:nuevaDescripcion bind:nuevosPasos bind:nuevoEsperado
    bind:nuevoNombre bind:nuevoEmail bind:nuevoConsentimiento
    {nuevosArchivos} {cargandoArchivos} {nuevoError} {nuevoEnviando} {enviarNuevoReporte}
    {alSeleccionarArchivos} {eliminarAdjuntoNuevo} alCerrar={() => (modalNuevo = false)}
  />
{/if}

{#if modalSeguimiento}
  <ModalSeguimiento bind:segId bind:segToken {segCargando} {segResultado} {segError}
    {cargarComprobanteArchivo} {consultarSeguimiento} alCerrar={() => (modalSeguimiento = false)} />
{/if}

</div>
