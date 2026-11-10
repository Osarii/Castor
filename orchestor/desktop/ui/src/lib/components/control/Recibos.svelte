<script>import Paginacion from '../Paginacion.svelte'; let { model } = $props(); let pagina = $state(0);</script>
          <!-- 4. Recibos por invocación con tokens y duración -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Recibos por invocación ({model.misionActual.recibos.length})</h3>
                <p class="card-subtitle">
                  Ejecutable fijado por SHA-256, confirmación de terminación de grupo de procesos y uso de tokens
                </p>
              </div>
            </div>

            {#if model.misionActual.recibos.length === 0}
              <div class="state-box">
                <strong>No hay recibos de invocación registrados.</strong>
              </div>
            {:else}
              <div class="table-wrap">
                <table>
                  <thead>
                    <tr>
                      <th>Fase / Rol</th>
                      <th>Agente</th>
                      <th>Exit / Grupo</th>
                      <th>Duración</th>
                      <th>Tokens (Entrada / Salida / Caché / Total)</th>
                      <th>Costo USD</th>
                      <th>Hashes SHA-256 (Binario / Prompt / Salida)</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each model.misionActual.recibos.slice(pagina * 40, pagina * 40 + 40) as r (r.id)}
                      <tr>
                        <td>
                          <strong class="mono">{r.fase}</strong>
                          <div class="card-subtitle">{r.rol}</div>
                        </td>
                        <td>
                          <span class="badge curso">{r.agente}</span>
                        </td>
                        <td>
                          <span class="badge {r.exit_code === 0 ? 'exito' : 'error'}">
                            exit {r.exit_code}
                          </span>
                          <div class="card-subtitle mono">
                            {r.terminacion} · {r.hijos_sueltos ? 'hijos sueltos' : '0 huérfanos'}
                          </div>
                        </td>
                        <td>{model.formatearDuracion(r.duracion_ms)}</td>
                        <td class="mono">
                          in: {model.formatearNumero(r.tokens.input_tokens)} · out: {model.formatearNumero(r.tokens.output_tokens)}
                          <br />
                          cache: {model.formatearNumero(r.tokens.cache_read_tokens)} · total: {model.formatearNumero(r.tokens.total_tokens)}
                        </td>
                        <td class="mono">
                          {r.tokens.costo_usd != null ? `$${r.tokens.costo_usd.toFixed(4)}` : '—'}
                        </td>
                        <td class="mono">
                          bin: {r.ejecutable_sha256.slice(0, 10)}…
                          <br />
                          prm: {r.prompt_sha256.slice(0, 10)}… · out: {r.stdout_sha256.slice(0, 10)}… ({r.stdout_bytes} B)
                        </td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
            <Paginacion total={model.misionActual.recibos.length} bind:pagina/>
          </section>

