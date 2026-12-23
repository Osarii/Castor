<script lang="ts">
  import { focoDialogo } from './focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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

<div class="modal-fondo" role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titulo-seguimiento" use:focoDialogo={alCerrar}>
  <div class="modal-caja">
    <div class="modal-cab">
      <h3 id="titulo-seguimiento">Consultar seguimiento</h3>
      <button type="button" class="btn-cerrar-modal" aria-label="Cerrar seguimiento" onclick={alCerrar}>✕</button>
    </div>
    <div class="modal-cuerpo">
      <p class="texto-ayuda">
        Simula la consulta pública del cliente con su comprobante. Solo muestra el título, tipo, estado e historial.
      </p>

      <div>
        <label class="btn-subir">
          <Icono nombre="descargar" tamano={15} />Cargar archivo quimera-seguimiento.json
          <input type="file" accept=".json" onchange={cargarComprobanteArchivo} hidden />
        </label>
      </div>

      <label class="campo-label">
        <span>Referencia del reporte</span>
        <input type="text" bind:value={segId} placeholder="Referencia del reporte" />
      </label>

      <label class="campo-label">
        <span>Clave privada</span>
        <input type="text" class="mono" bind:value={segToken} placeholder="Token del comprobante" />
      </label>

      <div>
        <BotonPagina tamano="fila" variante="lleno" disabled={segCargando || !segId || !segToken}
          ocupado={segCargando} textoOcupado="Consultando…" onclick={consultarSeguimiento}>
          Consultar estado
        </BotonPagina>
      </div>

      {#if segError}
        <div class="alerta error" role="alert">{segError}</div>
      {/if}

      {#if segResultado}
        <div class="resultado-seguimiento">
          <h4>Estado del reporte</h4>
          <div><b>Título:</b> {segResultado.title}</div>
          <div><b>Tipo:</b> {ETIQUETAS_TIPO[segResultado.kind]}</div>
          <div><b>Estado:</b> <span class="etiqueta-estado {segResultado.status}">{ETIQUETAS_ESTADO[segResultado.status]}</span></div>
          <div><b>Última actualización:</b> {new Date(segResultado.actualizado).toLocaleString('es-CR')}</div>

          {#if segResultado.history.length > 0}
            <h5>Historial público</h5>
            <ul class="seg-historial">
              {#each segResultado.history as h, i (i)}
                <li>
                  <b>{ETIQUETAS_ESTADO[h.status] || h.status}</b>
                  <span class="mono">{new Date(h.at).toLocaleDateString('es-CR')}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    </div>
    <div class="modal-pie">
      <BotonPagina tamano="fila" variante="suave" onclick={alCerrar}>Cerrar</BotonPagina>
    </div>
  </div>
</div>
