<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { focoDialogo } from './focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import type { AdjuntoEscucha, TipoReporte } from '$lib/servicios/escucha';
  let {
    nuevoTipo = $bindable(), nuevoTitulo = $bindable(), nuevaDescripcion = $bindable(),
    nuevosPasos = $bindable(), nuevoEsperado = $bindable(), nuevoNombre = $bindable(),
    nuevoEmail = $bindable(), nuevoConsentimiento = $bindable(), nuevosArchivos,
    cargandoArchivos = false,
    nuevoError, nuevoEnviando, enviarNuevoReporte, alSeleccionarArchivos,
    eliminarAdjuntoNuevo, alCerrar,
  }: {
    nuevoTipo: TipoReporte; nuevoTitulo: string; nuevaDescripcion: string;
    nuevosPasos: string; nuevoEsperado: string; nuevoNombre: string;
    nuevoEmail: string; nuevoConsentimiento: boolean; nuevosArchivos: AdjuntoEscucha[];
    cargandoArchivos?: boolean;
    nuevoError: string | null; nuevoEnviando: boolean;
    enviarNuevoReporte: (e: SubmitEvent) => void | Promise<void>;
    alSeleccionarArchivos: (e: Event) => void | Promise<void>;
    eliminarAdjuntoNuevo: (id: string) => void;
    alCerrar: () => void;
  } = $props();
</script>

  <div class="modal-fondo" transition:suave|global role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titulo-nuevo-reporte" use:focoDialogo={alCerrar}>
    <div class="modal-caja grande">
      <div class="modal-cab">
        <h3 id="titulo-nuevo-reporte">Registrar nuevo reporte en Escucha</h3>
        <button type="button" class="b fantasma solo-icono" aria-label="Cerrar nuevo reporte" onclick={alCerrar}>✕</button>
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
                <input type="file" multiple accept=".png,.jpg,.jpeg,.webp,.txt,.log" onchange={alSeleccionarArchivos} disabled={cargandoArchivos || nuevoEnviando} hidden />
              </label>
            </div>

            {#if nuevosArchivos.length > 0}
              <ul class="lista-adj-nuevo">
                {#each nuevosArchivos as a (a.id)}
                  <li>
                    <span>{a.nombre} ({(a.tamano / 1024).toFixed(1)} KB)</span>
                    <button type="button" class="btn-elim-adj" aria-label={`Eliminar adjunto ${a.nombre}`} onclick={() => eliminarAdjuntoNuevo(a.id)}>✕</button>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        </div>

        <div class="modal-pie">
          <button type="button" class="b" onclick={alCerrar}>Cancelar</button>
          <button type="submit" class="b primario" disabled={nuevoEnviando || cargandoArchivos}>
            {nuevoEnviando ? 'Guardando…' : cargandoArchivos ? 'Leyendo adjuntos…' : 'Crear reporte y descargar comprobante'}
          </button>
        </div>
      </form>
    </div>
  </div>
