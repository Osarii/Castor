<script>let { model } = $props();</script>

        {#if model.cargandoEstado}
          <div class="state-box" role="status">
            <strong>Consultando el estado del motor y GET /health de Castor…</strong>
            <span>Timeout corto hacia la URL de Castor configurada, sin arrancar ni detener procesos externos.</span>
          </div>
        {:else if model.errorEstado}
          <div class="state-box error" role="alert">
            <strong>Error al obtener el estado de los servicios</strong>
            <span>{model.errorEstado}</span>
            <button type="button" class="btn" onclick={model.cargarEstadoServicios}>Reintentar</button>
          </div>
        {:else if !model.servicios}
          <div class="state-box">
            <strong>Sin información de servicios disponible.</strong>
            <button type="button" class="btn" onclick={model.cargarEstadoServicios}>Consultar ahora</button>
          </div>
        {:else}
          <section class="grid-3" aria-label="Tarjetas de estado del ecosistema Weir">
            <!-- Tarjeta 1: Motor Fiber -->
            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">Motor Fiber</h3>
                  <p class="card-subtitle">Orquestador determinista en Rust</p>
                </div>
                <span class="badge {model.infoMotor.tono}">{model.infoMotor.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Modo del backend</span>
                  <span class="kv-value mono">{model.servicios.motor.modo}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Versión / Checkpoint</span>
                  <span class="kv-value mono">
                    v{model.servicios.motor.version} · {model.servicios.motor.checkpoint.slice(0, 12)}
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Invocaciones de agentes</span>
                  <span class="kv-value">{model.formatearNumero(model.servicios.motor.invocaciones_proveedor)}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Puente Fiber → Castor</span>
                  <span class="kv-value">
                    <span class="badge {model.servicios.motor.puente_castor ? 'curso' : 'neutro'}">
                      {model.servicios.motor.puente_castor ? 'Encendido' : 'Apagado (por defecto)'}
                    </span>
                  </span>
                </div>
              </div>

              <div class="scope-pills">
                {#each model.servicios.motor.agentes_configurados as ag (ag)}
                  <span class="scope-pill">{ag}</span>
                {/each}
              </div>

              <div>
                <button
                  type="button"
                  class="btn"
                  disabled={model.cambiandoPuente}
                  onclick={model.alternarPuenteCastor}
                >
                  {model.servicios.motor.puente_castor
                    ? 'Apagar puente Fiber → Castor'
                    : 'Encender puente Fiber → Castor'}
                </button>
              </div>
            </article>

            <!-- Tarjeta 2: Castor -->
            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">Castor · Buscador de errores</h3>
                  <p class="card-subtitle">Servicio independiente en Go (solo lectura /health)</p>
                </div>
                <span class="badge {model.infoCastor.tono}">{model.infoCastor.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Endpoint</span>
                  <span class="kv-value mono">{model.servicios.castor.url}/health</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Versión</span>
                  <span class="kv-value mono">{model.servicios.castor.version ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Cobertura de base</span>
                  <span class="kv-value mono">{model.servicios.castor.cobertura ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Modelo vectorial</span>
                  <span class="kv-value mono">{model.servicios.castor.modelo ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Latencia /health</span>
                  <span class="kv-value">
                    {model.servicios.castor.latencia_ms != null ? `${model.servicios.castor.latencia_ms} ms` : '—'}
                  </span>
                </div>
              </div>

              <p class="card-subtitle">{model.servicios.castor.detalle}</p>
            </article>

            <!-- Tarjeta 3: La PC (Ollama + Reranker) -->
            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">La PC · Inferencia y Reranker</h3>
                  <p class="card-subtitle">Según el reporte de /health de Castor</p>
                </div>
                <span class="badge {model.infoPc.tono}">{model.infoPc.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Ollama (11434)</span>
                  <span class="kv-value">
                    <span class="badge {model.servicios.pc.ollama.disponible ? 'exito' : 'error'}">
                      {model.servicios.pc.ollama.disponible ? 'Disponible' : 'Sin respuesta'}
                    </span>
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">URL / Latencia Ollama</span>
                  <span class="kv-value mono">
                    {model.servicios.pc.ollama.url ?? '—'}
                    {model.servicios.pc.ollama.disponible && model.servicios.pc.ollama.latencia_ms != null
                      ? ` (${Math.round(model.servicios.pc.ollama.latencia_ms)} ms)`
                      : ''}
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Reranker (11435)</span>
                  <span class="kv-value">
                    <span class="badge {model.servicios.pc.reranker.disponible ? 'exito' : 'error'}">
                      {model.servicios.pc.reranker.disponible ? 'Disponible' : 'Sin respuesta'}
                    </span>
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">URL / Latencia Reranker</span>
                  <span class="kv-value mono">
                    {model.servicios.pc.reranker.url ?? '—'}
                    {model.servicios.pc.reranker.disponible && model.servicios.pc.reranker.latencia_ms != null
                      ? ` (${Math.round(model.servicios.pc.reranker.latencia_ms)} ms)`
                      : ''}
                  </span>
                </div>
              </div>

              <p class="card-subtitle">{model.infoPc.resumen}</p>
            </article>
          </section>

          {#if model.errorCargaConfiguracion}
            <div class="state-box error" role="alert">
              <strong>No se pudo cargar la configuración guardada.</strong>
              <span>{model.errorCargaConfiguracion}</span>
            </div>
          {/if}

          <!-- Configuración del servidor de modelos (Ollama) -->
          <section class="card" aria-label="Configuración de Ollama">
            <div class="card-header">
              <div>
                <h3 class="card-title">Servidor de modelos (Ollama)</h3>
                <p class="card-subtitle">
                  Dirección alcanzada por Tailscale o red local (ej. http://100.x.y.z:11434).
                </p>
              </div>
              {#if model.origenOllama}
                <span class="badge {model.origenOllama === 'entorno' ? 'curso' : model.origenOllama === 'archivo' ? 'exito' : 'neutro'}">
                  {model.origenOllama === 'entorno' ? 'Variable de entorno' : model.origenOllama === 'archivo' ? 'Archivo de configuración' : 'Por defecto'}
                </span>
              {/if}
            </div>

            {#if model.avisoOllamaEntorno}
              <div class="state-box" style="margin-bottom: 12px; border-left: 3px solid #f59e0b;">
                <span>
                  La variable de entorno <code>OLLAMA_URL</code> está activa y tiene prioridad sobre el archivo de configuración.
                </span>
              </div>
            {/if}

            <div style="display: flex; gap: 12px; align-items: flex-end; flex-wrap: wrap;">
              <div style="flex: 1; min-width: 240px;">
                <label for="input-ollama-url" class="kv-label" style="display: block; margin-bottom: 6px;">
                  URL del servidor
                </label>
                <input
                  id="input-ollama-url"
                  type="text"
                  class="input mono"
                  style="width: 100%; box-sizing: border-box;"
                  placeholder="http://100.x.y.z:11434"
                  bind:value={model.urlOllamaInput}
                  disabled={model.guardandoOllama || model.probandoOllama}
                />
              </div>
              <div style="display: flex; gap: 8px;">
                <button
                  type="button"
                  class="btn"
                  onclick={model.ejecutarProbarConexionOllama}
                  disabled={model.probandoOllama || !(model.urlOllamaInput || '').trim()}
                >
                  {model.probandoOllama ? 'Probando…' : 'Probar conexión'}
                </button>
                <button
                  type="button"
                  class="btn btn-primary"
                  onclick={model.ejecutarGuardarOllama}
                  disabled={model.guardandoOllama || !(model.urlOllamaInput || '').trim()}
                >
                  {model.guardandoOllama ? 'Guardando…' : 'Guardar'}
                </button>
              </div>
            </div>

            {#if model.resultadoPruebaOllama}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="status">
                {#if model.resultadoPruebaOllama.disponible}
                  <span class="badge exito">Token válido</span>
                  <span style="font-size: 12px;">
                    {model.resultadoPruebaOllama.latencia_ms != null ? `Latencia: ${model.resultadoPruebaOllama.latencia_ms} ms` : 'Conexión exitosa'}
                    {model.resultadoPruebaOllama.version ? ` · v${model.resultadoPruebaOllama.version}` : ''}
                  </span>
                {:else}
                  <span class="badge error">No disponible</span>
                  <span style="font-size: 12px; color: var(--error-fg, #ef4444);">
                    {model.resultadoPruebaOllama.error || 'No se pudo conectar con el servidor Ollama.'}
                  </span>
                {/if}
              </div>
            {/if}

            {#if model.mensajeGuardadoOllama}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="status">
                <span class="badge exito">Guardado</span>
                <span style="font-size: 12px;">{model.mensajeGuardadoOllama}</span>
              </div>
            {/if}

            {#if model.errorGuardadoOllama}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="alert">
                <span class="badge error">Error</span>
                <span style="font-size: 12px; color: var(--error-fg, #ef4444);">{model.errorGuardadoOllama}</span>
              </div>
            {/if}
          </section>

          <!-- Configuración del servidor de modelos (Castor) -->
          <section class="card" aria-label="Configuración de Castor">
            <div class="card-header">
              <div>
                <h3 class="card-title">Servidor de Castor</h3>
                <p class="card-subtitle">
                  Dirección alcanzada por Tailscale o red local (ej. http://100.x.y.z:8080).
                </p>
              </div>
              {#if model.origenCastor}
                <span class="badge {model.origenCastor === 'entorno' ? 'curso' : model.origenCastor === 'archivo' ? 'exito' : 'neutro'}">
                  {model.origenCastor === 'entorno' ? 'Variable de entorno' : model.origenCastor === 'archivo' ? 'Archivo de configuración' : 'Por defecto'}
                </span>
              {/if}
            </div>

            {#if model.origenCastor === 'entorno'}
              <div class="state-box" style="margin-bottom: 12px; border-left: 3px solid #f59e0b;">
                <span>
                  La variable de entorno <code>CASTOR_URL</code> está activa y tiene prioridad sobre el archivo de configuración.
                </span>
              </div>
            {/if}

            <div style="display: flex; gap: 12px; align-items: flex-end; flex-wrap: wrap;">
              <div style="flex: 1; min-width: 240px;">
                <label for="input-castor-url" class="kv-label" style="display: block; margin-bottom: 6px;">
                  URL del servidor
                </label>
                <input
                  id="input-castor-url"
                  type="text"
                  class="input mono"
                  style="width: 100%; box-sizing: border-box;"
                  placeholder="http://100.x.y.z:8080"
                  bind:value={model.urlCastorInput}
                  disabled={model.guardandoCastor || model.probandoCastor}
                />
              </div>
              <div style="display: flex; gap: 8px;">
                <button
                  type="button"
                  class="btn"
                  onclick={model.ejecutarProbarConexionCastor}
                  disabled={model.probandoCastor || !(model.urlCastorInput || '').trim()}
                >
                  {model.probandoCastor ? 'Probando…' : 'Probar conexión'}
                </button>
                <button
                  type="button"
                  class="btn btn-primary"
                  onclick={model.ejecutarGuardarCastor}
                  disabled={model.guardandoCastor || !(model.urlCastorInput || '').trim()}
                >
                  {model.guardandoCastor ? 'Guardando…' : 'Guardar'}
                </button>
              </div>
            </div>

            <div style="margin: 12px 0;">
              <label for="input-castor-token" class="kv-label">Token de Castor ({model.origenTokenCastor === 'entorno' ? 'entorno' : model.origenTokenCastor === 'archivo' ? 'archivo' : 'sin configurar'})</label>
              <div style="display: flex; gap: 8px;">
                <input id="input-castor-token" class="input" style="flex: 1;" type={model.mostrarTokenCastor ? 'text' : 'password'} autocomplete="off" placeholder={model.tokenCastorConfigurado ? 'Token configurado; escriba para sustituirlo' : 'Token de Castor'} bind:value={model.tokenCastorInput} />
                <button type="button" class="btn" onclick={() => model.mostrarTokenCastor = !model.mostrarTokenCastor}>{model.mostrarTokenCastor ? 'Ocultar' : 'Mostrar'}</button>
              </div>
            </div>

            {#if model.resultadoPruebaCastor}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="status">
                {#if model.resultadoPruebaCastor.disponible}
                  <span class="badge exito">Disponible</span>
                  <span style="font-size: 12px;">
                    {model.resultadoPruebaCastor.latencia_ms != null ? `Latencia: ${model.resultadoPruebaCastor.latencia_ms} ms` : 'Conexión exitosa'}
                    {model.resultadoPruebaCastor.version ? ` · v${model.resultadoPruebaCastor.version}` : ''}
                  </span>
                {:else}
                  <span class="badge error">No disponible</span>
                  <span style="font-size: 12px; color: var(--error-fg, #ef4444);">
                    {model.resultadoPruebaCastor.error || 'No se pudo conectar con el servidor Castor.'}
                  </span>
                {/if}
              </div>
            {/if}

            {#if model.mensajeGuardadoCastor}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="status">
                <span class="badge exito">Guardado</span>
                <span style="font-size: 12px;">{model.mensajeGuardadoCastor}</span>
              </div>
            {/if}

            {#if model.errorGuardadoCastor}
              <div style="margin-top: 12px; display: flex; align-items: center; gap: 8px;" role="alert">
                <span class="badge error">Error</span>
                <span style="font-size: 12px; color: var(--error-fg, #ef4444);">{model.errorGuardadoCastor}</span>
              </div>
            {/if}
          </section>

          <!-- Resumen rápido de misiones -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Resumen de misiones recientes</h3>
                <p class="card-subtitle">
                  {model.proyectos.length} proyectos registrados · {model.misiones.length} misiones en el historial
                </p>
              </div>
              <div class="filter-group">
                <button type="button" class="btn" onclick={() => (model.vista = 'misiones')}>
                  Ver todas las misiones
                </button>
                <button type="button" class="btn btn-primary" onclick={() => (model.vista = 'nueva')}>
                  Nueva misión S0
                </button>
              </div>
            </div>

            {#if model.misiones.length === 0}
              <div class="state-box">
                <strong>No hay misiones registradas todavía.</strong>
                <span>Puedes crear una misión a partir de un manifiesto S0.</span>
              </div>
            {:else}
              <div class="table-wrap">
                <table>
                  <thead>
                    <tr>
                      <th>Misión</th>
                      <th>Proyecto</th>
                      <th>Veredicto</th>
                      <th>Motivo</th>
                      <th>Invocaciones</th>
                      <th>Castor</th>
                      <th>Duración</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each model.misiones.slice(0, 5) as m (m.id)}
                      {@const v = model.formatearVeredicto(m.veredicto)}
                      <tr>
                        <td><button class="btn" onclick={() => model.cargarDetalle(m.id)}>{m.id.slice(0,8)}</button></td>
                        <td>{m.proyecto_nombre}</td>
                        <td><span class="badge {v.tono}">{v.insignia}</span></td>
                        <td class="mono">{m.motivo_veredicto ?? '—'}</td>
                        <td>{m.invocaciones_proveedor} / {m.presupuesto_invocaciones}</td>
                        <td>
                          <span class="badge {m.castor_consultado ? 'curso' : 'neutro'}">
                            {m.castor_consultado ? 'Consultado' : 'No'}
                          </span>
                        </td>
                        <td>{model.formatearDuracion(m.duracion_ms)}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </section>
        {/if}
