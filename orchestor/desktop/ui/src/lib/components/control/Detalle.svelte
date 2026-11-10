<script>import Ciclos from './Ciclos.svelte';import Castor from './Castor.svelte';import Recibos from './Recibos.svelte';import Eventos from './Eventos.svelte';let { model } = $props();</script>

        <!-- Selector rápido de misión en la vista de detalle -->
        <div class="toolbar">
          <div class="filter-group">
            <label for="selector-mision" class="kv-label">Misión seleccionada:</label>
            <select
              id="selector-mision"
              class="select"
              value={model.misionActual?.resumen?.id ?? ''}
              onchange={(e) => model.cargarDetalle(e.currentTarget.value, false)}
            >
              {#each model.misiones as m (m.id)}
                <option value={m.id}>
                  {m.id.slice(0, 8)} · [{m.veredicto}] · {m.proyecto_nombre}
                </option>
              {/each}
            </select>
          </div>

          <div class="filter-group">
            <button type="button" class="btn" onclick={() => (model.vista = 'misiones')}>
              Volver a la lista
            </button>
            {#if model.misionActual?.resumen?.estado === 'RUNNING'}
              <button
                type="button"
                class="btn btn-danger"
                disabled={model.cancelandoMision}
                onclick={model.ejecutarCancelarMision}
              >
                {model.cancelandoMision ? 'Cancelando…' : 'Cancelar misión en curso'}
              </button>
            {/if}
          </div>
        </div>

        {#if model.cargandoDetalle}
          <div class="state-box" role="status">
            <strong>Cargando evidencia, ciclos, recibos y eventos de la misión…</strong>
          </div>
        {:else if model.errorDetalle}
          <div class="state-box error" role="alert">
            <strong>Error al cargar el detalle de la misión</strong>
            <span>{model.errorDetalle}</span>
            {#if model.misionActual?.resumen?.id}
              <button
                type="button"
                class="btn"
                onclick={() => model.cargarDetalle(model.misionActual.resumen.id, false)}
              >
                Reintentar
              </button>
            {/if}
          </div>
        {:else if !model.misionActual}
          <div class="state-box">
            <strong>Ninguna misión seleccionada.</strong>
            <span>Elegí una misión desde la lista de proyectos y misiones.</span>
            <button type="button" class="btn" onclick={() => (model.vista = 'misiones')}>
              Ir a Proyectos y misiones
            </button>
          </div>
        {:else}
          {@const verInfo = model.formatearVeredicto(model.misionActual.veredicto.estado)}

          <!-- 1. Veredicto y resumen general -->
          <section class="grid-2">
            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">Veredicto del motor Fiber</h3>
                  <p class="card-subtitle">La decisión final la toma el motor, nunca un modelo</p>
                </div>
                <span class="badge {verInfo.tono}">{verInfo.insignia}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Estado / Verificación</span>
                  <span class="kv-value">
                    {verInfo.etiqueta} ({model.misionActual.veredicto.verificado ? 'Verificada' : 'No verificada'})
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Código de motivo</span>
                  <span class="kv-value mono">{model.misionActual.veredicto.motivo}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Significado</span>
                  <span class="kv-value">{model.formatearMotivoVeredicto(model.misionActual.veredicto.motivo)}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Candidato final</span>
                  <span class="kv-value mono">{model.misionActual.resumen.candidato_sha ?? 'Sin candidato'}</span>
                </div>
              </div>

              <p class="card-subtitle">{model.misionActual.veredicto.explicacion}</p>
            </article>

            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">Contrato S0 y presupuesto</h3>
                  <p class="card-subtitle mono">{model.misionActual.resumen.id}</p>
                </div>
                <span class="badge neutro">
                  {model.misionActual.resumen.invocaciones_proveedor} / {model.misionActual.resumen.presupuesto_invocaciones} invocaciones
                </span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Proyecto</span>
                  <span class="kv-value">{model.misionActual.resumen.proyecto_nombre}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Commit base</span>
                  <span class="kv-value mono">{model.misionActual.base_commit}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Contrato de prueba</span>
                  <span class="kv-value mono">{model.misionActual.comando_pruebas}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">SHA-256 Manifiesto S0</span>
                  <span class="kv-value mono">{model.misionActual.manifest_sha256.slice(0, 24)}…</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Duración total</span>
                  <span class="kv-value">{model.formatearDuracion(model.misionActual.resumen.duracion_ms)}</span>
                </div>
              </div>
            </article>
          </section>

          <!-- Objetivo y asignaciones S0 -->
          <section class="card">
            <h3 class="card-title">Objetivo y asignaciones S0</h3>
            <p class="code-block">{model.misionActual.resumen.objetivo}</p>

            {#if model.misionActual.violaciones_alcance.length > 0}
              <div class="state-box error" role="alert">
                <strong>Violaciones de alcance detectadas fuera de write_scope:</strong>
                {#each model.misionActual.violaciones_alcance as viol (viol)}
                  <span class="mono">{viol}</span>
                {/each}
              </div>
            {/if}

            <div class="grid-2">
              {#each model.misionActual.asignaciones as asig (asig.id)}
                <div class="card">
                  <div class="card-header">
                    <strong class="mono">{asig.id}</strong>
                    <span class="badge curso">Implementador: {asig.agent}</span>
                  </div>
                  <div class="scope-pills">
                    {#each asig.write_scope as archivo (archivo)}
                      <span class="scope-pill">{archivo}</span>
                    {/each}
                  </div>
                  {#if asig.instructions}
                    <p class="card-subtitle">{asig.instructions}</p>
                  {/if}
                </div>
              {/each}
            </div>
          </section>

          <Ciclos {model} />
          <Castor {model} />
          <Recibos {model} />
          <Eventos {model} />
        {/if}
