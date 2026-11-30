<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { focoDialogo } from './focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type EstadoReporte, type TipoReporte } from '$lib/servicios/escucha';
  let { segId = $bindable(), segToken = $bindable(), segCargando, segResultado,
    segError, cargarComprobanteArchivo, consultarSeguimiento, alCerrar }: {
    segId: string; segToken: string; segCargando: boolean;
    segResultado: { id: string; title: string; kind: TipoReporte; status: EstadoReporte;
      history: Array<{ status: EstadoReporte; at: string }>; creado: string; actualizado: string } | null;
    segError: string | null;
    cargarComprobanteArchivo: (e: Event) => void | Promise<void>;
    consultarSeguimiento: () => void | Promise<void>;
    alCerrar: () => void;
  } = $props();
</script>

  <div class="modal-fondo" transition:suave|global role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titulo-seguimiento" use:focoDialogo={alCerrar}>
    <div class="modal-caja">
      <div class="modal-cab">
        <h3 id="titulo-seguimiento">Consultar seguimiento con clave privada</h3>
        <button type="button" class="b fantasma solo-icono" aria-label="Cerrar seguimiento" onclick={alCerrar}>✕</button>
      </div>
      <div class="modal-cuerpo">
        <p class="texto-ayuda">
          Esta vista simula la consulta pública del cliente usando su comprobante.
          Solo muestra el título, tipo, estado e historial. Nunca expone notas internas ni adjuntos.
        </p>

        <div class="carga-comprobante-box">
          <label class="b chico">
            <Icono nombre="descargar" />Cargar archivo quimera-seguimiento.json
            <input type="file" accept=".json" onchange={cargarComprobanteArchivo} hidden />
          </label>
        </div>

        <label class="campo-label">
          <span>Referencia (ID del reporte):</span>
          <input type="text" bind:value={segId} placeholder="UUID del reporte" />
        </label>

        <label class="campo-label">
          <span>Clave privada (Token de 64 caracteres hex):</span>
          <input type="text" class="mono" bind:value={segToken} placeholder="Token secreto del comprobante" />
        </label>

        <button type="button" class="b primario" disabled={segCargando || !segId || !segToken} onclick={consultarSeguimiento}>
          {segCargando ? 'Consultando…' : 'Consultar estado'}
        </button>

        {#if segError}
          <div class="alerta error">{segError}</div>
        {/if}

        {#if segResultado}
          <div class="resultado-seguimiento">
            <h4>Estado del reporte</h4>
            <div class="seg-item"><b>Título:</b> {segResultado.title}</div>
            <div class="seg-item"><b>Tipo:</b> {ETIQUETAS_TIPO[segResultado.kind]}</div>
            <div class="seg-item"><b>Estado:</b> <span class="badge-estado {segResultado.status}">{ETIQUETAS_ESTADO[segResultado.status]}</span></div>
            <div class="seg-item"><b>Última actualización:</b> {new Date(segResultado.actualizado).toLocaleString('es')}</div>

            {#if segResultado.history.length > 0}
              <h5 class="mono">Historial público</h5>
              <ul class="seg-historial">
                {#each segResultado.history as h, i (i)}
                  <li>
                    <b>{ETIQUETAS_ESTADO[h.status] || h.status}</b>
                    <span class="mono">{new Date(h.at).toLocaleDateString('es')}</span>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      </div>
      <div class="modal-pie">
        <button type="button" class="b" onclick={alCerrar}>Cerrar</button>
      </div>
    </div>
  </div>
