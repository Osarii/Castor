<script>let { model } = $props();</script>
          <!-- 2. Ciclos (candidato, pruebas, auditoría) -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Ciclos de verificación ({model.misionActual.ciclos.length})</h3>
                <p class="card-subtitle">
                  Candidato inmutable → Pruebas deterministas en sandbox → Auditor independiente
                </p>
              </div>
            </div>

            {#if model.misionActual.ciclos.length === 0}
              <div class="state-box">
                <strong>Aún no se ha integrado ningún ciclo candidato en esta misión.</strong>
                <span>Los implementadores siguen trabajando en sus worktrees aislados.</span>
              </div>
            {:else}
              {#each model.misionActual.ciclos as c (c.ciclo)}
                {@const verAud = c.auditoria ? model.formatearVeredicto(c.auditoria.veredicto) : null}
                <article class="card">
                  <div class="card-header">
                    <h4 class="card-title">
                      Ciclo {c.ciclo} · Candidato <span class="mono">{c.candidato.candidate_sha.slice(0, 12)}</span>
                    </h4>
                    <div class="filter-group">
                      <span class="badge {c.candidato.inmutable ? 'exito' : 'bloqueo'}">
                        {c.candidato.inmutable ? 'Candidato inmutable' : 'Huella alterada'}
                      </span>
                      <span class="badge {c.candidato.alcance_limpio ? 'exito' : 'bloqueo'}">
                        {c.candidato.alcance_limpio ? 'Alcance limpio' : 'Violación de alcance'}
                      </span>
                      <span class="badge {c.pruebas.exit_code === 0 ? 'exito' : 'error'}">
                        Pruebas: {c.pruebas.aprobadas}/{c.pruebas.total} (exit {c.pruebas.exit_code})
                      </span>
                      {#if verAud}
                        <span class="badge {verAud.tono}">Auditoría: {verAud.insignia}</span>
                      {/if}
                    </div>
                  </div>

                  <div class="grid-3">
                    <!-- Candidato -->
                    <div class="card">
                      <h5 class="card-title">1. Candidato integrado</h5>
                      <div class="kv-list">
                        <div class="kv-row">
                          <span class="kv-label">Commit SHA</span>
                          <span class="kv-value mono">{c.candidato.candidate_sha.slice(0, 16)}</span>
                        </div>
                        <div class="kv-row">
                          <span class="kv-label">Rama</span>
                          <span class="kv-value mono">{c.candidato.branch}</span>
                        </div>
                        <div class="kv-row">
                          <span class="kv-label">manifest_sha256</span>
                          <span class="kv-value mono">{c.candidato.manifest_sha256.slice(0, 14)}…</span>
                        </div>
                        <div class="kv-row">
                          <span class="kv-label">diff_sha256</span>
                          <span class="kv-value mono">{c.candidato.diff_sha256.slice(0, 14)}…</span>
                        </div>
                      </div>
                      <div class="scope-pills">
                        {#each c.candidato.archivos as arch (arch.path)}
                          <span class="scope-pill" title="SHA-256: {arch.sha256}">
                            {arch.path} ({arch.agent})
                          </span>
                        {/each}
                      </div>
                    </div>

                    <!-- Pruebas -->
                    <div class="card">
                      <h5 class="card-title">2. Pruebas en sandbox</h5>
                      <div class="kv-list">
                        <div class="kv-row">
                          <span class="kv-label">Contrato</span>
                          <span class="kv-value mono">{c.pruebas.contrato}</span>
                        </div>
                        <div class="kv-row">
                          <span class="kv-label">Resultado</span>
                          <span class="kv-value">
                            {c.pruebas.aprobadas} aprobadas / {c.pruebas.falladas} falladas (total {c.pruebas.total})
                          </span>
                        </div>
                        <div class="kv-row">
                          <span class="kv-label">Duración / Terminación</span>
                          <span class="kv-value">
                            {c.pruebas.duracion_ms} ms · {c.pruebas.terminacion_confirmada ? 'CONFIRMED' : 'UNCONFIRMED'}
                          </span>
                        </div>
                      </div>
                      <pre class="code-block">{c.pruebas.cola_salida}</pre>
                    </div>

                    <!-- Auditoría -->
                    <div class="card">
                      <h5 class="card-title">3. Auditor independiente</h5>
                      {#if !c.auditoria}
                        <p class="card-subtitle">Auditoría no ejecutada en este ciclo.</p>
                      {:else}
                        <div class="kv-list">
                          <div class="kv-row">
                            <span class="kv-label">Veredicto del Auditor</span>
                            <span class="kv-value">
                              <span class="badge {verAud.tono}">{c.auditoria.veredicto}</span>
                            </span>
                          </div>
                          <div class="kv-row">
                            <span class="kv-label">Hallazgos</span>
                            <span class="kv-value">{c.auditoria.hallazgos.length}</span>
                          </div>
                        </div>
                        {#if c.auditoria.hallazgos.length > 0}
                          {#each c.auditoria.hallazgos as h (h.file)}
                            <div class="code-block">
                              <strong>{h.file}:</strong> {h.problem}
                              <br />
                              <em>Arreglo:</em> {h.fix}
                            </div>
                          {/each}
                        {:else}
                          <p class="card-subtitle">Sin hallazgos reportados por el Auditor.</p>
                        {/if}
                      {/if}
                    </div>
                  </div>
                </article>
              {/each}
            {/if}
          </section>

