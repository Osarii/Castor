<script>let { model } = $props();</script>
          <!-- 3. Puente Fiber → Castor -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Consulta a Castor (Puente Fiber → Castor)</h3>
                <p class="card-subtitle">
                  Solo Fiber consulta a Castor en ciclos de reparación cuando hay errores de herramienta (nunca fallas de lógica)
                </p>
              </div>
              <div class="filter-group">
                <span class="badge {model.misionActual.castor.habilitado ? 'curso' : 'neutro'}">
                  Puente: {model.misionActual.castor.habilitado ? 'Habilitado' : 'Apagado'}
                </span>
                <span class="badge {model.misionActual.castor.consultado ? 'exito' : 'neutro'}">
                  {model.misionActual.castor.consultado ? 'Castor consultado' : 'Sin consulta HTTP a Castor'}
                </span>
              </div>
            </div>

            {#if model.misionActual.castor.consultas.length === 0}
              <p class="card-subtitle">
                No se requirieron consultas a Castor durante esta misión.
              </p>
            {:else}
              {#each model.misionActual.castor.consultas as cons (cons.ciclo)}
                <article class="card">
                  <div class="card-header">
                    <strong> Evaluación en ciclo {cons.ciclo} · Motivo: <span class="mono">{cons.motivo}</span></strong>
                    <span class="badge {cons.agregado_al_prompt ? 'exito' : 'neutro'}">
                      {cons.agregado_al_prompt ? 'Guía agregada al prompt de reparación' : 'Castor permaneció en silencio'}
                    </span>
                  </div>

                  {#if cons.consulta}
                    <div class="kv-list">
                      <div class="kv-row">
                        <span class="kv-label">Consulta normalizada</span>
                        <span class="kv-value mono">{cons.consulta}</span>
                      </div>
                      <div class="kv-row">
                        <span class="kv-label">Códigos / Frases</span>
                        <span class="kv-value mono">
                          {cons.codigos_error.join(', ') || '—'} · {cons.frases_herramienta.join(', ') || '—'}
                        </span>
                      </div>
                      <div class="kv-row">
                        <span class="kv-label">Umbral reranker / Latencia</span>
                        <span class="kv-value">
                          &gt;= {cons.umbral.toFixed(1)} logits ({cons.fuente_puntaje ?? 'n/a'}) · {cons.latencia_total_ms} ms
                        </span>
                      </div>
                    </div>
                  {/if}

                  {#if cons.casos_evaluados.length > 0}
                    <div class="table-wrap">
                      <table>
                        <thead>
                          <tr>
                            <th>Caso</th>
                            <th>Herramienta / Código</th>
                            <th>Puntaje</th>
                            <th>Filtro estricto</th>
                            <th>Mensaje y solución resumida</th>
                          </tr>
                        </thead>
                        <tbody>
                          {#each cons.casos_evaluados as caso (caso.id)}
                            <tr>
                              <td class="mono">#{caso.id}</td>
                              <td class="mono">{caso.tool} · {caso.error_code}</td>
                              <td class="mono">{caso.puntaje.toFixed(3)}</td>
                              <td>
                                {#if caso.aceptado}
                                  <span class="badge exito">Aceptado</span>
                                {:else}
                                  <span class="badge neutro">Rechazado ({caso.motivo_rechazo})</span>
                                {/if}
                              </td>
                              <td>
                                <div><strong>{caso.mensaje}</strong></div>
                                <div class="card-subtitle">{caso.solucion}</div>
                              </td>
                            </tr>
                          {/each}
                        </tbody>
                      </table>
                    </div>
                  {/if}
                </article>
              {/each}
            {/if}
          </section>

