<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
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
          <!-- Encabezado del reporte -->
          <header class="detalle-cab">
            <div class="detalle-meta">
              <span class="mono">REFERENCIA #{seleccionado.id}</span>
              <span class="badge-tipo {seleccionado.kind}">{ETIQUETAS_TIPO[seleccionado.kind]}</span>
              <span class="fecha-hora">Recibido {new Date(seleccionado.creado).toLocaleString('es-CR')}</span>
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
              {#if errorAdjunto}
                <div class="alerta error" role="alert">
                  <Icono nombre="alerta" />
                  <span>{errorAdjunto}</span>
                  <button type="button" class="b fantasma chico solo-icono btn-cerrar-aviso" aria-label="Cerrar aviso de error del adjunto" onclick={() => (errorAdjunto = null)}><Icono nombre="cerrar" /></button>
                </div>
              {/if}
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
                      class="b chico"
                      onclick={() => descargarAdjunto(adj)}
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
                class="b primario"
                disabled={!cambiosPendientes || guardandoSeguimiento}
                onclick={guardarSeguimiento}
              >
                {guardandoSeguimiento ? 'Guardando…' : 'Guardar seguimiento'}
              </button>
            </div>

            <!-- Historial de estados -->
            {#if seleccionado.history && seleccionado.history.length > 0}
              <details use:plegable class="acordeon-historial">
                <summary class="mono">Historial de cambios de estado ({seleccionado.history.length})</summary>
                <ol class="linea-historial">
                  {#each seleccionado.history as h, idx (idx)}
                    <li>
                      <span class="h-punto"></span>
                      <div class="h-datos">
                        <b>{ETIQUETAS_ESTADO[h.status] || h.status}</b>
                        <span class="mono h-fecha">{new Date(h.at).toLocaleString('es-CR')}</span>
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
                class="b"
                disabled={guardandoFiber}
                onclick={guardarPropuestaFiber}
              >
                {guardandoFiber ? 'Guardando…' : 'Guardar propuesta'}
              </button>

              {#if seleccionado.mission}
                <button type="button" class="b" onclick={exportarJsonFiber}>
                  <Icono nombre="descargar" />Exportar JSON
                </button>
              {/if}

              {#if seleccionado.trabajo_id}
                <button type="button" class="b primario" onclick={irAlTrabajoCreado}>
                  <Icono nombre="sig" />Abrir en Trabajos y Lanzar
                </button>
              {:else}
                <button
                  type="button"
                  class="b primario"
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
              <button type="button" class="b chico" disabled={ocupado} onclick={rotarClave}>
                Reemplazar clave privada
              </button>
            </div>

            <div>
              <h4 class="seccion-subsubtitulo">Auditoría de acciones</h4>
              <p class="texto-ayuda">
                Registro persistente de triaje, rotación de claves y preparación de misiones.
              </p>
              <button type="button" class="b chico" onclick={verAuditoria}>
                Ver registro de auditoría
              </button>
            </div>
          </section>
        </article>

