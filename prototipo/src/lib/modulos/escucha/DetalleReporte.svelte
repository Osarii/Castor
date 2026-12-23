<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { decodificarBase64, descargarArchivo, ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type AdjuntoEscucha, type ReporteEscucha, type EstadoReporte, type PrioridadReporte } from '$lib/servicios/escucha';
  let { seleccionado, estadoEditado = $bindable(), prioridadEditada = $bindable(), notasEditadas = $bindable(), objetivoFiber = $bindable(), criteriosFiber = $bindable(), cambiosPendientes, guardandoSeguimiento, guardandoFiber, creandoTrabajo, ocupado, guardarSeguimiento, guardarPropuestaFiber, exportarJsonFiber, transferirATrabajoFiber, irAlTrabajoCreado, rotarClave, verAuditoria }: {
    seleccionado: ReporteEscucha;
    estadoEditado: EstadoReporte;
    prioridadEditada: PrioridadReporte;
    notasEditadas: string;
    objetivoFiber: string;
    criteriosFiber: string;
    cambiosPendientes: boolean;
    guardandoSeguimiento: boolean;
    guardandoFiber: boolean;
    creandoTrabajo: boolean;
    ocupado: boolean;
    guardarSeguimiento: () => Promise<void>;
    guardarPropuestaFiber: () => Promise<void>;
    exportarJsonFiber: () => void;
    transferirATrabajoFiber: () => Promise<void>;
    irAlTrabajoCreado: () => void;
    rotarClave: () => Promise<void>;
    verAuditoria: () => Promise<void>;
  } = $props();

  let errorAdjunto = $state<string | null>(null);
  $effect(() => {
    void seleccionado.id;
    errorAdjunto = null;
  });

  function descargarAdjunto(adj: AdjuntoEscucha) {
    errorAdjunto = null;
    try {
      const bytes = decodificarBase64(adj.datos);
      descargarArchivo(adj.nombre, bytes, adj.mime);
    } catch {
      errorAdjunto = `No se pudo descargar "${adj.nombre}": el archivo adjunto está dañado o incompleto.`;
    }
  }
</script>

<article class="detalle-contenido">
  <header class="detalle-cab">
    <div class="detalle-meta">
      <span class="etiqueta-tipo {seleccionado.kind}">{ETIQUETAS_TIPO[seleccionado.kind]}</span>
      <span class="etiqueta-estado {seleccionado.status}">{ETIQUETAS_ESTADO[seleccionado.status]}</span>
      <span>Recibido {new Date(seleccionado.creado).toLocaleString('es-CR')}</span>
    </div>
    <h2 class="detalle-titulo">{seleccionado.title}</h2>

    <div class="detalle-contacto">
      {#if seleccionado.consent && (seleccionado.name || seleccionado.email)}
        <span class="contacto-dato"><Icono nombre="usuario" tamano={15} />{seleccionado.name || 'Sin nombre'}</span>
        {#if seleccionado.email}
          <span class="contacto-dato">{seleccionado.email}</span>
        {/if}
      {:else}
        <span class="contacto-dato"><Icono nombre="candado" tamano={15} />Reporte anónimo</span>
      {/if}
      {#if seleccionado.version}
        <span class="contacto-dato mono">v{seleccionado.version}</span>
      {/if}
      {#if seleccionado.platform}
        <span class="contacto-dato mono">{seleccionado.platform}</span>
      {/if}
    </div>
  </header>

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

    {#if seleccionado.adjuntos && seleccionado.adjuntos.length > 0}
      <h4 class="seccion-subsubtitulo">Archivos adjuntos ({seleccionado.adjuntos.length})</h4>
      {#if errorAdjunto}
        <div class="alerta error" role="alert">
          <Icono nombre="alerta" tamano={16} />
          <span>{errorAdjunto}</span>
          <button type="button" class="btn-cerrar-aviso" aria-label="Cerrar aviso de error del adjunto" onclick={() => (errorAdjunto = null)}>✕</button>
        </div>
      {/if}
      <div class="lista-adjuntos">
        {#each seleccionado.adjuntos as adj (adj.id)}
          <div class="item-adjunto">
            <Icono nombre="adjunto" tamano={16} />
            <div class="adj-info">
              <b class="adj-nombre">{adj.nombre}</b>
              <span class="adj-tamano mono">{(adj.tamano / 1024).toFixed(1)} KB · {adj.mime}</span>
            </div>
            <BotonPagina tamano="fila" variante="suave" onclick={() => descargarAdjunto(adj)}>Descargar</BotonPagina>
          </div>
        {/each}
      </div>
    {/if}
  </section>

  <section class="bloque-seccion">
    <div class="seccion-cab">
      <h3 class="seccion-subtitulo">Clasificación y notas internas</h3>
      {#if cambiosPendientes}
        <span class="badge-cambios">Cambios sin guardar</span>
      {/if}
    </div>

    <div class="fila-campos">
      <label class="campo-label">
        <span>Estado actual</span>
        <select bind:value={estadoEditado} class="input-select">
          <option value="nuevo">Nuevo</option>
          <option value="en_revision">En revisión</option>
          <option value="planificado">Planificado</option>
          <option value="resuelto">Resuelto</option>
          <option value="cerrado">Cerrado</option>
        </select>
      </label>

      <label class="campo-label">
        <span>Prioridad</span>
        <select bind:value={prioridadEditada} class="input-select">
          <option value="alta">Alta</option>
          <option value="media">Media</option>
          <option value="baja">Baja</option>
        </select>
      </label>
    </div>

    <label class="campo-label">
      <span>Notas internas (privadas, nunca visibles en el seguimiento público)</span>
      <textarea
        bind:value={notasEditadas}
        rows="4"
        maxlength="5000"
        placeholder="Escribí análisis interno, contexto o acuerdos…"
      ></textarea>
    </label>

    <div class="barra-acciones-form">
      <BotonPagina tamano="fila" variante="lleno" disabled={!cambiosPendientes || guardandoSeguimiento}
        ocupado={guardandoSeguimiento} textoOcupado="Guardando…" onclick={guardarSeguimiento}>
        Guardar seguimiento
      </BotonPagina>
    </div>

    {#if seleccionado.history && seleccionado.history.length > 0}
      <details use:plegable class="acordeon-historial">
        <summary>Historial de cambios de estado ({seleccionado.history.length})</summary>
        <ol class="linea-historial">
          {#each seleccionado.history as h, idx (idx)}
            <li>
              <b>{ETIQUETAS_ESTADO[h.status] || h.status}</b>
              <span class="h-fecha">{new Date(h.at).toLocaleString('es-CR')}</span>
            </li>
          {/each}
        </ol>
      </details>
    {/if}
  </section>

  <section class="bloque-seccion">
    <div class="fibra-cab">
      <h3 class="seccion-subtitulo">Convertir en trabajo</h3>
      {#if seleccionado.trabajo_id}
        <span class="badge-trabajo-creado">
          <Icono nombre="check" tamano={16} />Trabajo activo en Supabase
        </span>
      {/if}
    </div>

    <p class="fibra-guia">
      Revisá el objetivo y los criterios de aceptación antes de crear el trabajo.
    </p>

    <label class="campo-label">
      <span>Objetivo de la misión (hasta 5000 caracteres)</span>
      <textarea
        bind:value={objetivoFiber}
        rows="4"
        maxlength="5000"
        placeholder="Objetivo conciso para los agentes…"
      ></textarea>
    </label>

    <label class="campo-label">
      <span>Criterios de aceptación (hasta 3000 caracteres)</span>
      <textarea
        bind:value={criteriosFiber}
        rows="3"
        maxlength="3000"
        placeholder="Criterios verificables…"
      ></textarea>
    </label>

    <div class="fibra-botones">
      <BotonPagina tamano="fila" variante="suave" disabled={guardandoFiber}
        ocupado={guardandoFiber} textoOcupado="Guardando…" onclick={guardarPropuestaFiber}>
        Guardar propuesta
      </BotonPagina>

      {#if seleccionado.mission}
        <BotonPagina tamano="fila" variante="discreto" onclick={exportarJsonFiber}>Exportar JSON</BotonPagina>
      {/if}

      {#if seleccionado.trabajo_id}
        <BotonPagina tamano="fila" variante="lleno" onclick={irAlTrabajoCreado}>Abrir en Trabajos y Lanzar</BotonPagina>
      {:else}
        <BotonPagina tamano="fila" variante="lleno" disabled={creandoTrabajo}
          ocupado={creandoTrabajo} textoOcupado="Creando en Supabase…" onclick={transferirATrabajoFiber}>
          Crear trabajo en Supabase
        </BotonPagina>
      {/if}
    </div>
  </section>

  <section class="bloque-seccion dos-columnas">
    <div>
      <h4 class="seccion-subsubtitulo">Comprobante de seguimiento</h4>
      <p class="texto-ayuda">
        El usuario consulta el estado con su clave privada. Si la perdió, podés generar una nueva.
      </p>
      <BotonPagina tamano="fila" variante="suave" disabled={ocupado} onclick={rotarClave}>
        Reemplazar clave privada
      </BotonPagina>
    </div>

    <div>
      <h4 class="seccion-subsubtitulo">Auditoría de acciones</h4>
      <p class="texto-ayuda">
        Registro de triaje, rotación de claves y preparación de misiones.
      </p>
      <BotonPagina tamano="fila" variante="suave" onclick={verAuditoria}>
        Consultar acciones
      </BotonPagina>
    </div>
  </section>
</article>
