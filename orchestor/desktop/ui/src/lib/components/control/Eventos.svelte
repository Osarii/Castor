<script>import Paginacion from '../Paginacion.svelte'; let { model } = $props(); let pagina = $state(0);</script>
          <!-- 5. Línea de tiempo de eventos -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Línea de tiempo de eventos ({model.misionActual.eventos.length})</h3>
                <p class="card-subtitle">Secuencia cronológica de eventos emitidos por el motor</p>
              </div>
            </div>

            {#if model.misionActual.eventos.length === 0}
              <div class="state-box">
                <strong>Sin eventos registrados para esta misión.</strong>
              </div>
            {:else}
              <ol class="timeline">
                {#each model.misionActual.eventos.slice(pagina * 40, pagina * 40 + 40) as ev (ev.id)}
                  <li class="timeline-item">
                    <span class="mono">{ev.en.slice(11, 23)}</span>
                    <span class="mono"><strong>{ev.tipo}</strong></span>
                    <div>
                      <span>{ev.resumen}</span>
                      {#if ev.agente || ev.fase}
                        <span class="card-subtitle mono">
                          ({[ev.fase, ev.agente, ev.rol].filter(Boolean).join(' · ')})
                        </span>
                      {/if}
                      {#if ev.detalle}
                        <div class="card-subtitle mono">{ev.detalle}</div>
                      {/if}
                    </div>
                  </li>
                {/each}
              </ol>
            {/if}
            <Paginacion total={model.misionActual.eventos.length} bind:pagina/>
          </section>
