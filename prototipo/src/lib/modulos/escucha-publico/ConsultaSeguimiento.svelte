<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { formatearFecha } from './presentacion';
  import { ETIQUETAS_ESTADO, ETIQUETAS_TIPO, type ReporteSeguimientoPublico } from '$lib/servicios/escuchaPublico';
  let { trackId = $bindable(), trackToken = $bindable(), errorSeguimiento, consultando, seguimiento, monitoreoActivo, ultimaConsulta, alternarMonitoreo, consultarSeguimiento, importarComprobanteArchivo }: {
    trackId: string;
    trackToken: string;
    errorSeguimiento: string;
    consultando: boolean;
    seguimiento: ReporteSeguimientoPublico | null;
    monitoreoActivo: boolean;
    ultimaConsulta: string;
    alternarMonitoreo: () => void;
    consultarSeguimiento: () => Promise<void>;
    importarComprobanteArchivo: (evento: Event) => Promise<void>;
  } = $props();
</script>
      <section class="tarjeta panel-seguimiento">
        <header class="seguimiento-cabecera">
          <h2>Consulta de seguimiento con clave privada</h2>
          <p class="seguimiento-desc">
            Introduce el identificador y la clave privada de tu comprobante, o carga directamente el archivo JSON descargado.
          </p>
        </header>

        <!-- Carga de comprobante mediante archivo -->
        <div class="zona-importar-comprobante">
          <label class="btn-secundario btn-archivo">
            <Icono nombre="adjunto" />
            <span>Cargar comprobante JSON</span>
            <input type="file" accept=".json,application/json" onchange={importarComprobanteArchivo} />
          </label>
          <span class="o-divisor">— o ingresa los datos a mano —</span>
        </div>

        <form
          class="form-consulta"
          onsubmit={(e) => {
            e.preventDefault();
            void consultarSeguimiento();
          }}
        >
          <div class="campo">
            <label for="trackId" class="campo-label">Identificador de reporte (UUID)</label>
            <input
              id="trackId"
              autocomplete="off"
              type="text"
              class="input-texto mono"
              placeholder="ej.: 87654321-4321-4321-4321-cba987654321"
              required
              bind:value={trackId}
            />
          </div>

          <div class="campo">
            <label for="trackToken" class="campo-label">Clave privada de seguimiento (token hex)</label>
            <input
              id="trackToken"
              autocomplete="off"
              type="password"
              class="input-texto mono"
              placeholder="Token de 64 caracteres"
              required
              bind:value={trackToken}
            />
          </div>

          {#if errorSeguimiento}
            <div transition:suave|global class="alerta-error" role="alert">{errorSeguimiento}</div>
          {/if}

          <div class="acciones-consulta">
            <button type="submit" class="btn-principal" disabled={consultando || !trackId.trim() || !trackToken.trim()}>
              {#if consultando}
                <span>Consultando estado…</span>
              {:else}
                <Icono nombre="buscar" />
                <span>Consultar estado</span>
              {/if}
            </button>
          </div>
        </form>

        <!-- Detalle del seguimiento encontrado -->
        {#if seguimiento}
          <div class="resultado-seguimiento">
            <div class="resultado-cabecera">
              <div>
                <span class="badge-tipo">{ETIQUETAS_TIPO[seguimiento.kind] || seguimiento.kind}</span>
                <h3 class="resultado-titulo">{seguimiento.title}</h3>
              </div>
              <div class="badge-estado" data-estado={seguimiento.status}>
                {ETIQUETAS_ESTADO[seguimiento.status] || seguimiento.status}
              </div>
            </div>

            <div class="fechas-info mono">
              <span>Recibido: {formatearFecha(seguimiento.creado)}</span>
              <span>·</span>
              <span>Actualizado: {formatearFecha(seguimiento.actualizado)}</span>
            </div>

            <!-- Monitoreo automático en vivo -->
            <div class="barra-monitoreo">
              <label class="switch-monitoreo">
                <input type="checkbox" checked={monitoreoActivo} onchange={alternarMonitoreo} />
                <span>Actualización automática cada 15 segundos</span>
              </label>
              {#if ultimaConsulta}
                <span class="ultima-hora mono">Última revisión: {ultimaConsulta}</span>
              {/if}
            </div>

            <!-- Historial de cambios de estado -->
            <div class="historial-bloque">
              <h4>Historial de estados</h4>
              {#if seguimiento.history && seguimiento.history.length > 0}
                <ol class="linea-tiempo">
                  {#each seguimiento.history as h}
                    <li class="item-tiempo">
                      <span class="punto-tiempo"></span>
                      <div class="contenido-tiempo">
                        <strong class="estado-tiempo">{ETIQUETAS_ESTADO[h.status] || h.status}</strong>
                        <span class="fecha-tiempo mono">{formatearFecha(h.at)}</span>
                      </div>
                    </li>
                  {/each}
                </ol>
              {:else}
                <p class="historial-vacio">Sin transiciones registradas aún.</p>
              {/if}
            </div>

            <div class="aviso-privacidad">
              <span class="icono-candado"><Icono nombre="candado" /></span>
              <p>
                <strong>Garantía de privacidad:</strong> Por seguridad, las notas internas, datos de contacto y archivos adjuntos no se exponen en este seguimiento público y son gestionados únicamente por el equipo consultor.
              </p>
            </div>
          </div>
        {/if}
      </section>

