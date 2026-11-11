<script>import Paginacion from '../Paginacion.svelte'; let { model } = $props(); let proyectosPagina = $state(0); let misionesPagina = $state(0); $effect(() => { model.filtroProyecto; model.filtroEstado; model.busquedaMision; misionesPagina = 0; });</script>

        {#if model.cargandoLista}
          <div class="state-box" role="status">
            <strong>Cargando proyectos y misiones…</strong>
          </div>
        {:else if model.errorLista}
          <div class="state-box error" role="alert">
            <strong>Error al cargar proyectos y misiones</strong>
            <span>{model.errorLista}</span>
            <button type="button" class="btn" onclick={model.cargarProyectosYMisiones}>Reintentar</button>
          </div>
        {:else}
          <!-- Lista de proyectos -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Proyectos registrados ({model.proyectos.length})</h3>
                <p class="card-subtitle">Repositorios locales con commit base y contrato de prueba verificable</p>
              </div>
              {#if model.filtroProyecto}
                <button type="button" class="btn" onclick={() => (model.filtroProyecto = '')}>
                  Mostrar todos los proyectos
                </button>
              {/if}
            </div>

            {#if model.proyectos.length === 0}
              <div class="state-box">
                <strong>No hay proyectos registrados.</strong>
              </div>
            {:else}
              <div class="grid-2">
                {#each model.proyectos.slice(proyectosPagina * 40, proyectosPagina * 40 + 40) as p (p.id)}
                  {@const estProj = model.formatearEstadoServicio(p.estado)}
                  {@const ultVer = p.ultima_mision_estado
                    ? model.formatearVeredicto(p.ultima_mision_estado)
                    : null}
                  <article class="card">
                    <div class="card-header">
                      <div>
                        <h4 class="card-title">{p.nombre}</h4>
                        <p class="card-subtitle mono">{p.id}</p>
                      </div>
                      <span class="badge {estProj.tono}">{estProj.etiqueta}</span>
                    </div>

                    <div class="kv-list">
                      <div class="kv-row">
                        <span class="kv-label">Rama / Commit base</span>
                        <span class="kv-value mono">{p.rama} @ {p.base_commit.slice(0, 12)}</span>
                      </div>
                      <div class="kv-row">
                        <span class="kv-label">Contrato de prueba</span>
                        <span class="kv-value mono">{p.comando_pruebas}</span>
                      </div>
                      <div class="kv-row">
                        <span class="kv-label">Misiones / Último estado</span>
                        <span class="kv-value">
                          {p.total_misiones}
                          {#if ultVer}
                            · <span class="badge {ultVer.tono}">{ultVer.insignia}</span>
                          {/if}
                        </span>
                      </div>
                    </div>

                    <div>
                      <button
                        type="button"
                        class="btn"
                        onclick={() =>
                          (model.filtroProyecto = model.filtroProyecto === p.id ? '' : p.id)}
                      >
                        {model.filtroProyecto === p.id
                          ? 'Quitar filtro de proyecto'
                          : 'Filtrar misiones de este proyecto'}
                      </button>
                    </div>
                  </article>
                {/each}
              </div>
            {/if}
            <Paginacion total={model.proyectos.length} bind:pagina={proyectosPagina}/>
          </section>

          <!-- Lista de misiones -->
          <section class="card">
            <div class="toolbar">
              <div>
                <h3 class="card-title">Misiones ({model.misionesFiltradas.length} de {model.misiones.length})</h3>
                <p class="card-subtitle">
                  Selecciona una misión para inspeccionar su línea de tiempo, ciclos, auditoría y recibos
                </p>
              </div>

              <div class="filter-group">
                {#each [
                  { id: 'TODOS', label: 'Todas' },
                  { id: 'VERIFIED', label: 'VERIFIED' },
                  { id: 'FAILED', label: 'FAILED' },
                  { id: 'BLOCKED', label: 'BLOCKED' },
                  { id: 'EN_CURSO', label: 'En curso' },
                ] as f (f.id)}
                  <button
                    type="button"
                    class="btn {model.filtroEstado === f.id ? 'btn-primary' : ''}"
                    onclick={() => (model.filtroEstado = f.id)}
                  >
                    {f.label}
                  </button>
                {/each}

                <input
                  type="search"
                  aria-label="Buscar misiones"
                  class="input"
                  placeholder="Buscar por ID, objetivo o motivo…"
                  bind:value={model.busquedaMision}
                />
              </div>
            </div>

            {#if model.misionesFiltradas.length === 0}
              <div class="state-box">
                <strong>No se encontraron misiones con los filtros aplicados.</strong>
                <span>Prueba restablecer el filtro de estado o búsqueda.</span>
                <button
                  type="button"
                  class="btn"
                  onclick={() => {
                    model.filtroProyecto = '';
                    model.filtroEstado = 'TODOS';
                    model.busquedaMision = '';
                  }}
                >
                  Restablecer filtros
                </button>
              </div>
            {:else}
              <div class="table-wrap">
                <table>
                  <thead>
                    <tr>
                      <th>ID</th>
                      <th>Proyecto</th>
                      <th>Estado / Veredicto</th>
                      <th>Motivo</th>
                      <th>Objetivo</th>
                      <th>Agentes</th>
                      <th>Ciclos / Inv.</th>
                      <th>Castor</th>
                      <th>Acción</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each model.misionesFiltradas.slice(misionesPagina * 40, misionesPagina * 40 + 40) as m (m.id)}
                      {@const v = model.formatearVeredicto(m.veredicto)}
                      <tr>
                        <td class="mono">{m.id.slice(0, 8)}</td>
                        <td>{m.proyecto_nombre}</td>
                        <td>
                          <span class="badge {v.tono}">{v.insignia}</span>
                          <div class="card-subtitle">{v.etiqueta}</div>
                        </td>
                        <td class="mono">{m.motivo_veredicto ?? '—'}</td>
                        <td>
                          {m.objetivo.length > 110 ? `${m.objetivo.slice(0, 110)}…` : m.objetivo}
                        </td>
                        <td class="mono">
                          {m.supervisor} → {m.implementadores.join(', ')} → {m.auditor}
                        </td>
                        <td>
                          {m.ciclos_completados} ciclo(s) · {m.invocaciones_proveedor}/{m.presupuesto_invocaciones} inv.
                        </td>
                        <td>
                          <span class="badge {m.castor_consultado ? 'curso' : 'neutro'}">
                            {m.castor_consultado ? 'Consultado' : 'No'}
                          </span>
                        </td>
                        <td>
                          <button
                            type="button"
                            class="btn"
                            onclick={(e) => {
                              e.stopPropagation();
                              model.cargarDetalle(m.id);
                            }}
                          >
                            Detalle
                          </button>
                        </td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
            <Paginacion total={model.misionesFiltradas.length} bind:pagina={misionesPagina}/>
          </section>
        {/if}
