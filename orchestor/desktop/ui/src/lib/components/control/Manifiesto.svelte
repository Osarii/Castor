<script>let { model } = $props();</script>

        <!-- Pantalla 4: Nueva misión S0 -->
        <section class="card">
          <div class="card-header">
            <div>
              <h3 class="card-title">Elegir o pegar manifiesto S0</h3>
              <p class="card-subtitle">
                Antes de invocar cualquier modelo, la misión queda fijada por un manifiesto JSON S0
              </p>
            </div>
            <div class="filter-group">
              {#each model.MANIFIESTOS_EJEMPLO as ej (ej.id)}
                <button
                  type="button"
                  class="btn"
                  onclick={() => model.elegirEjemploManifiesto(ej)}
                >
                  Cargar {ej.id.toUpperCase()}
                </button>
              {/each}
              <label class="btn">
                Elegir archivo .json
                <input
                  type="file"
                  accept=".json,application/json"
                  class="sr-only"
                  onchange={model.cargarArchivoManifiesto}
                />
              </label>
              <button type="button" class="btn" onclick={model.crearProyectoEjemplo}>
                Crear proyecto de ejemplo (tickets)
              </button>
              <button
                type="button"
                class="btn"
                onclick={() => {
                  model.textoManifiesto = '';
                  model.resultadoValidacion = null;
                  model.errorNuevaMision = '';
                }}
              >
                Limpiar
              </button>
            </div>
          </div>

          <textarea
            class="textarea"
            aria-label="Manifiesto S0 en formato JSON"
            placeholder="Pega aquí el manifiesto S0 en formato JSON…"
            bind:value={model.textoManifiesto}
          ></textarea>

          <div class="toolbar">
            <div class="filter-group">
              <button
                type="button"
                class="btn"
                disabled={model.validandoManifiesto}
                onclick={model.ejecutarValidacionManifiesto}
              >
                {model.validandoManifiesto ? 'Validando…' : 'Validar manifiesto S0'}
              </button>

              <button
                type="button"
                class="btn btn-primary"
                disabled={model.creandoMision || !model.textoManifiesto.trim()}
                onclick={model.ejecutarCrearMision}
              >
                {model.creandoMision ? 'Creando misión…' : 'Crear misión'}
              </button>
            </div>
          </div>

          {#if model.errorNuevaMision}
            <div class="state-box error" role="alert">
              <strong>No se pudo procesar la misión</strong>
              <span>{model.errorNuevaMision}</span>
            </div>
          {/if}

          {#if !model.resultadoValidacion}
            <div class="state-box">
              <strong>Manifiesto pendiente de validación.</strong>
              <span>
                Haz clic en «Validar manifiesto S0» para verificar el proyecto, el commit base, los alcances de escritura y el presupuesto de invocaciones.
              </span>
            </div>
          {:else if !model.resultadoValidacion.valido}
            <div class="state-box error" role="alert">
              <strong>El manifiesto S0 no superó la validación ({model.resultadoValidacion.errores.length} error(es)):</strong>
              {#each model.resultadoValidacion.errores as err (err)}
                <div>• {err}</div>
              {/each}
            </div>
          {:else if model.resultadoValidacion.resumen}
            {@const r = model.resultadoValidacion.resumen}
            <article class="card">
              <div class="card-header">
                <h4 class="card-title">Contrato S0 válido y listo para ejecutar</h4>
                <span class="badge exito">S0 VÁLIDO</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Proyecto / Repo</span>
                  <span class="kv-value mono">{r.proyecto_id} ({r.repo})</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Commit base</span>
                  <span class="kv-value mono">{r.base_commit}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Contrato de prueba</span>
                  <span class="kv-value mono">{r.comando_pruebas}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Presupuesto de invocaciones</span>
                  <span class="kv-value">
                    Máx. {r.presupuesto.max_provider_invocations} invocaciones · hasta {r.presupuesto.max_repairs} reparaciones · timeout {Math.round(r.presupuesto.timeout_per_invocation_ms / 1000)} s
                  </span>
                </div>
                {#if r.manifest_sha256}
                  <div class="kv-row">
                    <span class="kv-label">SHA-256 Manifiesto</span>
                    <span class="kv-value mono">{r.manifest_sha256}</span>
                  </div>
                {/if}
              </div>

              <div class="grid-2">
                {#each r.asignaciones as asig (asig.id)}
                  <div class="card">
                    <div class="card-header">
                      <strong class="mono">{asig.id}</strong>
                      <span class="badge curso">{asig.agent}</span>
                    </div>
                    <div class="scope-pills">
                      {#each asig.write_scope as archivo (archivo)}
                        <span class="scope-pill">{archivo}</span>
                      {/each}
                    </div>
                  </div>
                {/each}
              </div>
            </article>
          {/if}
        </section>
