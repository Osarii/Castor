<script lang="ts">
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { resumirReportes } from '$lib/ui/pagina/metricasHerramientasModelo';
  import DetalleReporte from './DetalleReporte.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import "./escucha.css";
  import { onMount } from 'svelte';

  import { abrirTrabajo, cargarTrabajos } from '$lib/estado/trabajos.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import ModalAuditoria from './ModalAuditoria.svelte';
  import FiltrosReportes from './FiltrosReportes.svelte';
  import BandejaReportes from './BandejaReportes.svelte';
  import { filtrarReportes } from './filtrarReportes';
  import ModalNuevoReporte from './ModalNuevoReporte.svelte';
  import ModalSeguimiento from './ModalSeguimiento.svelte';
  import {
    descargarArchivo,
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

  // Modal / panel de nuevo reporte manual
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

  const cambiosPendientes = $derived.by(() => {
    if (!seleccionado) return false;
    return (
      seleccionado.status !== estadoEditado ||
      seleccionado.priority !== prioridadEditada ||
      (seleccionado.notes || '') !== notasEditadas
    );
  });

  const resumen = $derived(resumirReportes(reportes));
  const reportesFiltrados = $derived(filtrarReportes(reportes, { consulta, estado: filtroEstado, tipo: filtroTipo, prioridad: filtroPrioridad }));
  const porResponder = $derived(reportesFiltrados.filter(r => r.status === 'nuevo' || r.status === 'en_revision'));
  const otrosReportes = $derived(reportesFiltrados.filter(r => r.status !== 'nuevo' && r.status !== 'en_revision'));
  const mutando = $derived(guardandoSeguimiento || guardandoFiber || creandoTrabajo || ocupado);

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
        'Tenés cambios sin guardar en el reporte actual. ¿Deseás descartarlos?',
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
      'La clave privada anterior dejará de funcionar de inmediato. ¿Querés generar una nueva clave y descargar el nuevo comprobante?',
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
      errorGeneral = 'Indicá el objetivo para la misión.';
      return;
    }
    if (!crit) {
      errorGeneral = 'Indicá los criterios de aceptación.';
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
      avisoExito = 'Propuesta guardada. Podés exportarla o crear el trabajo en Supabase.';
    } catch (err) {
      errorGeneral = err instanceof Error ? err.message : 'No se pudo guardar la propuesta.';
    } finally {
      guardandoFiber = false;
    }
  }

  function exportarJsonFiber() {
    if (!seleccionado?.mission) return;
    descargarArchivo(`quimera-mision-${seleccionado.id.slice(0, 8)}.json`, seleccionado.mission);
    avisoExito = 'Archivo de propuesta JSON exportado.';
  }

  async function transferirATrabajoFiber() {
    if (!seleccionado || creandoTrabajo) return;
    const obj = objetivoFiber.trim();
    const crit = criteriosFiber.trim();
    if (!obj || !crit) {
      errorGeneral = 'Revisá y completá el objetivo y los criterios antes de crear el trabajo.';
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
      avisoExito = `Trabajo «${titulo}» creado en Supabase.`;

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

      descargarArchivo(`quimera-seguimiento-${reporte.id.slice(0, 8)}.json`, comprobante);

      nuevoTitulo = '';
      nuevaDescripcion = '';
      nuevosPasos = '';
      nuevoEsperado = '';
      nuevoNombre = '';
      nuevoEmail = '';
      nuevoConsentimiento = false;
      nuevosArchivos = [];
      modalNuevo = false;

      avisoExito = 'Reporte creado. El comprobante de seguimiento se descargó en tu equipo.';
    } catch (err) {
      nuevoError = err instanceof Error ? err.message : 'No se pudo crear el reporte.';
    } finally {
      nuevoEnviando = false;
    }
  }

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
  <section class="panel-aplicacion escucha-pagina" aria-label="Reportes">
    <BarraHerramientas titulo="Reportes" />
    <div class="herramientas-escucha">
      {#if cargado}
        <p class="resumen-callado">
          {resumen.bandeja} en bandeja · {resumen.seguimiento} en seguimiento · {resumen.resueltos} {resumen.resueltos === 1 ? 'resuelto' : 'resueltos'} · {resumen.cerrados} {resumen.cerrados === 1 ? 'cerrado' : 'cerrados'}
        </p>
      {/if}
      <div class="acciones-barra">
        <BotonPagina tamano="fila" variante="discreto" onclick={cargarLista} disabled={cargando || mutando || nuevoEnviando}
          ocupado={cargando} textoOcupado="Actualizando…">
          {errorCarga ? 'Reintentar' : 'Actualizar'}
        </BotonPagina>
        <BotonPagina tamano="fila" variante="suave" onclick={() => { modalSeguimiento = true; segResultado = null; segError = null; }}>
          Consultar seguimiento
        </BotonPagina>
        {#if !cargado || reportes.length || errorCarga}
          <BotonPagina tamano="fila" variante="lleno" onclick={() => { modalNuevo = true; nuevoError = null; }}>
            Nuevo reporte
          </BotonPagina>
        {/if}
      </div>
    </div>

    <PaginaQuimera etiqueta="Reportes">
      {#if errorCarga}
        <div role="alert">
          <VacioPagina frase={`${cargado ? 'Reportes sin actualizar' : 'No se pudieron cargar los reportes'} · ${errorCarga}`}>
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={cargarLista} disabled={cargando || mutando || nuevoEnviando}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        </div>
      {/if}

      {#if avisoExito}
        <div class="alerta exito" role="status">
          <Icono nombre="check" tamano={16} />
          <span>{avisoExito}</span>
          <button type="button" class="btn-cerrar-aviso" aria-label="Cerrar confirmación" onclick={() => (avisoExito = null)}>✕</button>
        </div>
      {/if}

      {#if errorGeneral}
        <div class="alerta error" role="alert">
          <Icono nombre="alerta" tamano={16} />
          <span>{errorGeneral}</span>
          <button type="button" class="btn-cerrar-aviso" aria-label="Cerrar aviso de error" onclick={() => (errorGeneral = null)}>✕</button>
        </div>
      {/if}

      {#if reportes.length}
        <FiltrosReportes bind:consulta bind:filtroEstado bind:filtroTipo bind:filtroPrioridad total={reportes.length} {limpiarFiltros} />
      {/if}

      {#if reportesFiltrados.length || seleccionado}
        <div class="escucha-layout">
          <div class="bandeja-columna">
            {#if porResponder.length}
              <SeccionPagina titulo="Necesitan respuesta" cuenta={porResponder.length}>
                <BandejaReportes reportesFiltrados={porResponder} {cargando} {mutando} {seleccionadoId} {seleccionarReporte} urge etiqueta="Reportes por responder" />
              </SeccionPagina>
            {/if}
            {#if otrosReportes.length}
              <SeccionPagina titulo="Otros reportes" cuenta={otrosReportes.length}>
                <BandejaReportes reportesFiltrados={otrosReportes} {cargando} {mutando} {seleccionadoId} {seleccionarReporte} etiqueta="Otros reportes" />
              </SeccionPagina>
            {/if}
            {#if !reportesFiltrados.length}
              <VacioPagina frase="Sin coincidencias">
                {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={limpiarFiltros}>Restablecer filtros</BotonPagina>{/snippet}
              </VacioPagina>
            {/if}
          </div>

          {#if seleccionado}
            <div class="detalle-columna">
              {#key seleccionado.id}
                <div in:alternarMovimiento={fundido}>
                  <DetalleReporte {seleccionado} bind:estadoEditado bind:prioridadEditada bind:notasEditadas bind:objetivoFiber bind:criteriosFiber {cambiosPendientes} {guardandoSeguimiento} {guardandoFiber} {creandoTrabajo} {ocupado} {guardarSeguimiento} {guardarPropuestaFiber} {exportarJsonFiber} {transferirATrabajoFiber} {irAlTrabajoCreado} {rotarClave} {verAuditoria} />
                </div>
              {/key}
            </div>
          {/if}
        </div>
      {:else if !errorCarga}
        {#if cargando || !cargado}
          <CargaEscritorio mensaje="Cargando reportes…" />
        {:else if reportes.length}
          <VacioPagina frase="Sin coincidencias">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={limpiarFiltros}>Restablecer filtros</BotonPagina>{/snippet}
          </VacioPagina>
        {:else}
          <VacioPagina frase="Todavía no hay reportes">
            {#snippet accion()}<BotonPagina tamano="fila" variante="lleno" onclick={() => { modalNuevo = true; nuevoError = null; }}>Nuevo reporte</BotonPagina>{/snippet}
          </VacioPagina>
        {/if}
      {/if}

      <p class="nota-pie">La bandeja reúne los reportes nuevos del portal de Escucha y los que registrés acá.</p>
    </PaginaQuimera>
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

<style>
  .escucha-pagina {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--hoy-fondo);
    color: var(--txt);
    font: 14px/1.45 var(--sans);
    container-type: inline-size;
  }
  .herramientas-escucha {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 14px;
    width: min(100%, 1240px);
    box-sizing: border-box;
    margin-inline: auto;
    padding: 8px clamp(20px, 5cqi, 64px) 8px clamp(20px, 3.6cqi, 48px);
  }
  .acciones-barra { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .escucha-layout {
    display: grid;
    grid-template-columns: minmax(260px, 360px) minmax(0, 1fr);
    gap: 28px 44px;
    align-items: start;
  }
  .bandeja-columna { display: grid; gap: 26px; min-width: 0; }
  .detalle-columna { min-width: 0; }
  .nota-pie { margin: 8px 0 0; max-width: 65ch; color: var(--txt3); font-size: 13px; }
  @container (max-width: 820px) {
    .escucha-layout { grid-template-columns: minmax(0, 1fr); gap: 28px; }
  }
</style>
