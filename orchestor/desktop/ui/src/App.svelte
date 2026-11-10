<script>
  import {
    filtrarMisiones,
    formatearDuracion,
    formatearEstadoPc,
    formatearEstadoServicio,
    formatearMotivoVeredicto,
    formatearNumero,
    formatearVeredicto,
    MANIFIESTOS_EJEMPLO,
    validarManifiestoCliente,
  } from './lib/mission-control.js';
  import {
    cancelarMision,
    configurarPuenteCastor,
    crearMision,
    detalleMision,
    estadoServicios,
    listarMisiones,
    listarProyectos,
    validarManifiesto,
  } from './lib/tauri-client.js';

  let vista = $state('inicio');

  // Estado de servicios (Inicio)
  let servicios = $state(null);
  let cargandoEstado = $state(true);
  let errorEstado = $state('');
  let cambiandoPuente = $state(false);

  // Proyectos y misiones
  let proyectos = $state([]);
  let misiones = $state([]);
  let cargandoLista = $state(true);
  let errorLista = $state('');
  let filtroProyecto = $state('');
  let filtroEstado = $state('TODOS');
  let busquedaMision = $state('');

  // Detalle de misión
  let misionActual = $state(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');
  let cancelandoMision = $state(false);

  // Nueva misión S0
  let textoManifiesto = $state(MANIFIESTOS_EJEMPLO[0].json);
  let resultadoValidacion = $state(null);
  let validandoManifiesto = $state(false);
  let creandoMision = $state(false);
  let errorNuevaMision = $state('');

  const misionesFiltradas = $derived(
    filtrarMisiones(misiones, {
      proyectoId: filtroProyecto,
      filtroEstado,
      busqueda: busquedaMision,
    })
  );

  const infoMotor = $derived(formatearEstadoServicio(servicios?.motor?.estado));
  const infoCastor = $derived(formatearEstadoServicio(servicios?.castor?.estado));
  const infoPc = $derived(formatearEstadoPc(servicios?.pc));

  async function cargarEstadoServicios() {
    cargandoEstado = true;
    errorEstado = '';
    try {
      servicios = await estadoServicios();
    } catch (err) {
      errorEstado = err?.message ?? 'No se pudo consultar el estado de los servicios.';
    } finally {
      cargandoEstado = false;
    }
  }

  async function cargarProyectosYMisiones() {
    cargandoLista = true;
    errorLista = '';
    try {
      const [proys, mis] = await Promise.all([listarProyectos(), listarMisiones(null)]);
      proyectos = Array.isArray(proys) ? proys : [];
      misiones = Array.isArray(mis) ? mis : [];
      if (!misionActual && misiones.length > 0) {
        await cargarDetalle(misiones[0].id, false);
      }
    } catch (err) {
      errorLista = err?.message ?? 'No se pudieron cargar los proyectos y misiones.';
    } finally {
      cargandoLista = false;
    }
  }

  async function cargarDetalle(id, cambiarVista = true) {
    if (!id) return;
    if (cambiarVista) {
      vista = 'detalle';
    }
    cargandoDetalle = true;
    errorDetalle = '';
    try {
      misionActual = await detalleMision(id);
    } catch (err) {
      errorDetalle = err?.message ?? `No se pudo cargar la misión ${id}.`;
    } finally {
      cargandoDetalle = false;
    }
  }

  async function alternarPuenteCastor() {
    if (!servicios?.motor || cambiandoPuente) return;
    cambiandoPuente = true;
    errorEstado = '';
    try {
      servicios = await configurarPuenteCastor(!servicios.motor.puente_castor);
    } catch (err) {
      errorEstado = err?.message ?? 'No se pudo actualizar la configuración del puente con Castor.';
    } finally {
      cambiandoPuente = false;
    }
  }

  async function ejecutarValidacionManifiesto() {
    validandoManifiesto = true;
    errorNuevaMision = '';
    try {
      const local = validarManifiestoCliente(textoManifiesto);
      if (!local.valido) {
        resultadoValidacion = local;
        return;
      }
      resultadoValidacion = await validarManifiesto(textoManifiesto);
    } catch (err) {
      errorNuevaMision = err?.message ?? 'Error al validar el manifiesto S0.';
    } finally {
      validandoManifiesto = false;
    }
  }

  async function ejecutarCrearMision() {
    creandoMision = true;
    errorNuevaMision = '';
    try {
      const local = validarManifiestoCliente(textoManifiesto);
      if (!local.valido) {
        resultadoValidacion = local;
        errorNuevaMision = 'Corrige los errores del manifiesto S0 antes de crear la misión.';
        return;
      }
      const creada = await crearMision(textoManifiesto);
      misionActual = creada;
      await Promise.all([cargarProyectosYMisiones(), cargarEstadoServicios()]);
      vista = 'detalle';
    } catch (err) {
      errorNuevaMision = err?.message ?? 'No se pudo crear la misión.';
    } finally {
      creandoMision = false;
    }
  }

  async function ejecutarCancelarMision() {
    if (!misionActual?.resumen?.id || cancelandoMision) return;
    cancelandoMision = true;
    errorDetalle = '';
    try {
      misionActual = await cancelarMision(misionActual.resumen.id);
      await cargarProyectosYMisiones();
    } catch (err) {
      errorDetalle = err?.message ?? 'No se pudo cancelar la misión.';
    } finally {
      cancelandoMision = false;
    }
  }

  function elegirEjemploManifiesto(ejemplo) {
    textoManifiesto = ejemplo.json;
    resultadoValidacion = validarManifiestoCliente(ejemplo.json);
    errorNuevaMision = '';
  }

  function cargarArchivoManifiesto(evento) {
    const archivo = evento.currentTarget?.files?.[0];
    if (!archivo) return;
    const lector = new FileReader();
    lector.onload = () => {
      textoManifiesto = String(lector.result ?? '');
      resultadoValidacion = validarManifiestoCliente(textoManifiesto);
      errorNuevaMision = '';
    };
    lector.onerror = () => {
      errorNuevaMision = 'No se pudo leer el archivo seleccionado.';
    };
    lector.readAsText(archivo);
  }

  $effect(() => {
    cargarEstadoServicios();
    cargarProyectosYMisiones();
  });
</script>

<div class="layout-shell">
  <aside class="sidebar" aria-label="Navegación principal">
    <div class="brand-header">
      <h1 class="brand-title">Weir · Mission Control</h1>
      <p class="brand-subtitle">Orquestador determinista S0</p>
    </div>

    <nav class="nav-list">
      <button
        type="button"
        class="nav-btn {vista === 'inicio' ? 'active' : ''}"
        onclick={() => (vista = 'inicio')}
      >
        <span>Inicio y estado</span>
        {#if servicios}
          <span class="badge {infoCastor.tono}">{infoCastor.etiqueta}</span>
        {/if}
      </button>

      <button
        type="button"
        class="nav-btn {vista === 'misiones' ? 'active' : ''}"
        onclick={() => (vista = 'misiones')}
      >
        <span>Proyectos y misiones</span>
        <span class="badge neutro">{misiones.length}</span>
      </button>

      <button
        type="button"
        class="nav-btn {vista === 'detalle' ? 'active' : ''}"
        onclick={() => (vista = 'detalle')}
      >
        <span>Detalle de misión</span>
        {#if misionActual}
          {@const v = formatearVeredicto(misionActual.resumen.veredicto)}
          <span class="badge {v.tono}">{v.insignia}</span>
        {/if}
      </button>

      <button
        type="button"
        class="nav-btn {vista === 'nueva' ? 'active' : ''}"
        onclick={() => (vista = 'nueva')}
      >
        <span>Nueva misión (S0)</span>
        <span class="badge curso">+</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <div><strong>Motor:</strong> {servicios?.motor?.modo ?? 'prueba'} (Tauri 2)</div>
      <div><strong>Castor:</strong> 127.0.0.1:8080</div>
      <div><strong>Runtime JS en app:</strong> Ninguno</div>
    </div>
  </aside>

  <main class="main-pane">
    <header class="topbar">
      <div>
        <h2 class="topbar-title">
          {#if vista === 'inicio'}
            Estado de servicios · Fiber, Castor y la PC
          {:else if vista === 'misiones'}
            Proyectos registrados y misiones
          {:else if vista === 'detalle'}
            Detalle de misión {misionActual ? `· ${misionActual.resumen.id.slice(0, 8)}` : ''}
          {:else}
            Nueva misión · Contrato S0
          {/if}
        </h2>
      </div>

      <div class="topbar-meta">
        {#if servicios}
          <span class="badge {infoMotor.tono}">Motor: {infoMotor.etiqueta}</span>
          <span class="badge {infoCastor.tono}">Castor: {infoCastor.etiqueta}</span>
          <span class="badge {infoPc.tono}">{infoPc.etiqueta}</span>
        {/if}
        <button
          type="button"
          class="btn"
          onclick={() => {
            cargarEstadoServicios();
            cargarProyectosYMisiones();
          }}
        >
          Actualizar
        </button>
      </div>
    </header>

    <div class="content-scroll">
      {#if vista === 'inicio'}
        {#if cargandoEstado}
          <div class="state-box" role="status">
            <strong>Consultando el estado del motor y GET /health de Castor…</strong>
            <span>Timeout corto en 127.0.0.1:8080 sin arrancar ni detener procesos externos.</span>
          </div>
        {:else if errorEstado}
          <div class="state-box error" role="alert">
            <strong>Error al obtener el estado de los servicios</strong>
            <span>{errorEstado}</span>
            <button type="button" class="btn" onclick={cargarEstadoServicios}>Reintentar</button>
          </div>
        {:else if !servicios}
          <div class="state-box">
            <strong>Sin información de servicios disponible.</strong>
            <button type="button" class="btn" onclick={cargarEstadoServicios}>Consultar ahora</button>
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
                <span class="badge {infoMotor.tono}">{infoMotor.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Modo del backend</span>
                  <span class="kv-value mono">{servicios.motor.modo}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Versión / Checkpoint</span>
                  <span class="kv-value mono">
                    v{servicios.motor.version} · {servicios.motor.checkpoint.slice(0, 12)}
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Invocaciones de agentes</span>
                  <span class="kv-value">{formatearNumero(servicios.motor.invocaciones_proveedor)}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Puente Fiber → Castor</span>
                  <span class="kv-value">
                    <span class="badge {servicios.motor.puente_castor ? 'curso' : 'neutro'}">
                      {servicios.motor.puente_castor ? 'Encendido' : 'Apagado (por defecto)'}
                    </span>
                  </span>
                </div>
              </div>

              <div class="scope-pills">
                {#each servicios.motor.agentes_configurados as ag}
                  <span class="scope-pill">{ag}</span>
                {/each}
              </div>

              <div>
                <button
                  type="button"
                  class="btn"
                  disabled={cambiandoPuente}
                  onclick={alternarPuenteCastor}
                >
                  {servicios.motor.puente_castor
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
                <span class="badge {infoCastor.tono}">{infoCastor.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Endpoint</span>
                  <span class="kv-value mono">{servicios.castor.url}/health</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Versión</span>
                  <span class="kv-value mono">{servicios.castor.version ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Cobertura de base</span>
                  <span class="kv-value mono">{servicios.castor.cobertura ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Modelo vectorial</span>
                  <span class="kv-value mono">{servicios.castor.modelo ?? '—'}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Latencia /health</span>
                  <span class="kv-value">
                    {servicios.castor.latencia_ms != null ? `${servicios.castor.latencia_ms} ms` : '—'}
                  </span>
                </div>
              </div>

              <p class="card-subtitle">{servicios.castor.detalle}</p>
            </article>

            <!-- Tarjeta 3: La PC (Ollama + Reranker) -->
            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">La PC · Inferencia y Reranker</h3>
                  <p class="card-subtitle">Según el reporte de /health de Castor</p>
                </div>
                <span class="badge {infoPc.tono}">{infoPc.etiqueta}</span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Ollama (11434)</span>
                  <span class="kv-value">
                    <span class="badge {servicios.pc.ollama.disponible ? 'exito' : 'error'}">
                      {servicios.pc.ollama.disponible ? 'Disponible' : 'Sin respuesta'}
                    </span>
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">URL / Latencia Ollama</span>
                  <span class="kv-value mono">
                    {servicios.pc.ollama.url ?? '—'}
                    {servicios.pc.ollama.latencia_ms != null
                      ? ` (${Math.round(servicios.pc.ollama.latencia_ms)} ms)`
                      : ''}
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Reranker (11435)</span>
                  <span class="kv-value">
                    <span class="badge {servicios.pc.reranker.disponible ? 'exito' : 'error'}">
                      {servicios.pc.reranker.disponible ? 'Disponible' : 'Sin respuesta'}
                    </span>
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">URL / Latencia Reranker</span>
                  <span class="kv-value mono">
                    {servicios.pc.reranker.url ?? '—'}
                    {servicios.pc.reranker.latencia_ms != null
                      ? ` (${Math.round(servicios.pc.reranker.latencia_ms)} ms)`
                      : ''}
                  </span>
                </div>
              </div>

              <p class="card-subtitle">{infoPc.resumen}</p>
            </article>
          </section>

          <!-- Resumen rápido de misiones -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Resumen de misiones recientes</h3>
                <p class="card-subtitle">
                  {proyectos.length} proyectos registrados · {misiones.length} misiones en el historial
                </p>
              </div>
              <div class="filter-group">
                <button type="button" class="btn" onclick={() => (vista = 'misiones')}>
                  Ver todas las misiones
                </button>
                <button type="button" class="btn btn-primary" onclick={() => (vista = 'nueva')}>
                  Nueva misión S0
                </button>
              </div>
            </div>

            {#if misiones.length === 0}
              <div class="state-box">
                <strong>No hay misiones registradas todavía.</strong>
                <span>Podés crear una misión a partir de un manifiesto S0.</span>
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
                    {#each misiones.slice(0, 5) as m}
                      {@const v = formatearVeredicto(m.veredicto)}
                      <tr class="clickable-row" onclick={() => cargarDetalle(m.id)}>
                        <td class="mono">{m.id.slice(0, 8)}</td>
                        <td>{m.proyecto_nombre}</td>
                        <td><span class="badge {v.tono}">{v.insignia}</span></td>
                        <td class="mono">{m.motivo_veredicto ?? '—'}</td>
                        <td>{m.invocaciones_proveedor} / {m.presupuesto_invocaciones}</td>
                        <td>
                          <span class="badge {m.castor_consultado ? 'curso' : 'neutro'}">
                            {m.castor_consultado ? 'Consultado' : 'No'}
                          </span>
                        </td>
                        <td>{formatearDuracion(m.duracion_ms)}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </div>
            {/if}
          </section>
        {/if}
      {:else if vista === 'misiones'}
        {#if cargandoLista}
          <div class="state-box" role="status">
            <strong>Cargando proyectos y misiones…</strong>
          </div>
        {:else if errorLista}
          <div class="state-box error" role="alert">
            <strong>Error al cargar proyectos y misiones</strong>
            <span>{errorLista}</span>
            <button type="button" class="btn" onclick={cargarProyectosYMisiones}>Reintentar</button>
          </div>
        {:else}
          <!-- Lista de proyectos -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Proyectos registrados ({proyectos.length})</h3>
                <p class="card-subtitle">Repositorios locales con commit base y contrato de prueba verificable</p>
              </div>
              {#if filtroProyecto}
                <button type="button" class="btn" onclick={() => (filtroProyecto = '')}>
                  Mostrar todos los proyectos
                </button>
              {/if}
            </div>

            {#if proyectos.length === 0}
              <div class="state-box">
                <strong>No hay proyectos registrados.</strong>
              </div>
            {:else}
              <div class="grid-2">
                {#each proyectos as p}
                  {@const estProj = formatearEstadoServicio(p.estado)}
                  {@const ultVer = p.ultima_mision_estado
                    ? formatearVeredicto(p.ultima_mision_estado)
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
                          (filtroProyecto = filtroProyecto === p.id ? '' : p.id)}
                      >
                        {filtroProyecto === p.id
                          ? 'Quitar filtro de proyecto'
                          : 'Filtrar misiones de este proyecto'}
                      </button>
                    </div>
                  </article>
                {/each}
              </div>
            {/if}
          </section>

          <!-- Lista de misiones -->
          <section class="card">
            <div class="toolbar">
              <div>
                <h3 class="card-title">Misiones ({misionesFiltradas.length} de {misiones.length})</h3>
                <p class="card-subtitle">
                  Seleccioná una misión para inspeccionar su línea de tiempo, ciclos, auditoría y recibos
                </p>
              </div>

              <div class="filter-group">
                {#each [
                  { id: 'TODOS', label: 'Todas' },
                  { id: 'VERIFIED', label: 'VERIFIED' },
                  { id: 'FAILED', label: 'FAILED' },
                  { id: 'BLOCKED', label: 'BLOCKED' },
                  { id: 'EN_CURSO', label: 'En curso' },
                ] as f}
                  <button
                    type="button"
                    class="btn {filtroEstado === f.id ? 'btn-primary' : ''}"
                    onclick={() => (filtroEstado = f.id)}
                  >
                    {f.label}
                  </button>
                {/each}

                <input
                  type="search"
                  class="input"
                  placeholder="Buscar por ID, objetivo o motivo…"
                  bind:value={busquedaMision}
                />
              </div>
            </div>

            {#if misionesFiltradas.length === 0}
              <div class="state-box">
                <strong>No se encontraron misiones con los filtros aplicados.</strong>
                <span>Probá restablecer el filtro de estado o búsqueda.</span>
                <button
                  type="button"
                  class="btn"
                  onclick={() => {
                    filtroProyecto = '';
                    filtroEstado = 'TODOS';
                    busquedaMision = '';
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
                    {#each misionesFiltradas as m}
                      {@const v = formatearVeredicto(m.veredicto)}
                      <tr class="clickable-row" onclick={() => cargarDetalle(m.id)}>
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
                              cargarDetalle(m.id);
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
          </section>
        {/if}
      {:else if vista === 'detalle'}
        <!-- Selector rápido de misión en la vista de detalle -->
        <div class="toolbar">
          <div class="filter-group">
            <label for="selector-mision" class="kv-label">Misión seleccionada:</label>
            <select
              id="selector-mision"
              class="select"
              value={misionActual?.resumen?.id ?? ''}
              onchange={(e) => cargarDetalle(e.currentTarget.value, false)}
            >
              {#each misiones as m}
                <option value={m.id}>
                  {m.id.slice(0, 8)} · [{m.veredicto}] · {m.proyecto_nombre}
                </option>
              {/each}
            </select>
          </div>

          <div class="filter-group">
            <button type="button" class="btn" onclick={() => (vista = 'misiones')}>
              Volver a la lista
            </button>
            {#if misionActual?.resumen?.estado === 'RUNNING'}
              <button
                type="button"
                class="btn btn-danger"
                disabled={cancelandoMision}
                onclick={ejecutarCancelarMision}
              >
                {cancelandoMision ? 'Cancelando…' : 'Cancelar misión en curso'}
              </button>
            {/if}
          </div>
        </div>

        {#if cargandoDetalle}
          <div class="state-box" role="status">
            <strong>Cargando evidencia, ciclos, recibos y eventos de la misión…</strong>
          </div>
        {:else if errorDetalle}
          <div class="state-box error" role="alert">
            <strong>Error al cargar el detalle de la misión</strong>
            <span>{errorDetalle}</span>
            {#if misionActual?.resumen?.id}
              <button
                type="button"
                class="btn"
                onclick={() => cargarDetalle(misionActual.resumen.id, false)}
              >
                Reintentar
              </button>
            {/if}
          </div>
        {:else if !misionActual}
          <div class="state-box">
            <strong>Ninguna misión seleccionada.</strong>
            <span>Elegí una misión desde la lista de proyectos y misiones.</span>
            <button type="button" class="btn" onclick={() => (vista = 'misiones')}>
              Ir a Proyectos y misiones
            </button>
          </div>
        {:else}
          {@const verInfo = formatearVeredicto(misionActual.veredicto.estado)}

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
                    {verInfo.etiqueta} ({misionActual.veredicto.verificado ? 'Verificada' : 'No verificada'})
                  </span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Código de motivo</span>
                  <span class="kv-value mono">{misionActual.veredicto.motivo}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Significado</span>
                  <span class="kv-value">{formatearMotivoVeredicto(misionActual.veredicto.motivo)}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Candidato final</span>
                  <span class="kv-value mono">{misionActual.resumen.candidato_sha ?? 'Sin candidato'}</span>
                </div>
              </div>

              <p class="card-subtitle">{misionActual.veredicto.explicacion}</p>
            </article>

            <article class="card">
              <div class="card-header">
                <div>
                  <h3 class="card-title">Contrato S0 y presupuesto</h3>
                  <p class="card-subtitle mono">{misionActual.resumen.id}</p>
                </div>
                <span class="badge neutro">
                  {misionActual.resumen.invocaciones_proveedor} / {misionActual.resumen.presupuesto_invocaciones} invocaciones
                </span>
              </div>

              <div class="kv-list">
                <div class="kv-row">
                  <span class="kv-label">Proyecto</span>
                  <span class="kv-value">{misionActual.resumen.proyecto_nombre}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Commit base</span>
                  <span class="kv-value mono">{misionActual.base_commit}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Contrato de prueba</span>
                  <span class="kv-value mono">{misionActual.comando_pruebas}</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">SHA-256 Manifiesto S0</span>
                  <span class="kv-value mono">{misionActual.manifest_sha256.slice(0, 24)}…</span>
                </div>
                <div class="kv-row">
                  <span class="kv-label">Duración total</span>
                  <span class="kv-value">{formatearDuracion(misionActual.resumen.duracion_ms)}</span>
                </div>
              </div>
            </article>
          </section>

          <!-- Objetivo y asignaciones S0 -->
          <section class="card">
            <h3 class="card-title">Objetivo y asignaciones S0</h3>
            <p class="code-block">{misionActual.resumen.objetivo}</p>

            {#if misionActual.violaciones_alcance.length > 0}
              <div class="state-box error" role="alert">
                <strong>Violaciones de alcance detectadas fuera de write_scope:</strong>
                {#each misionActual.violaciones_alcance as viol}
                  <span class="mono">{viol}</span>
                {/each}
              </div>
            {/if}

            <div class="grid-2">
              {#each misionActual.asignaciones as asig}
                <div class="card">
                  <div class="card-header">
                    <strong class="mono">{asig.id}</strong>
                    <span class="badge curso">Implementador: {asig.agent}</span>
                  </div>
                  <div class="scope-pills">
                    {#each asig.write_scope as archivo}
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

          <!-- 2. Ciclos (candidato, pruebas, auditoría) -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Ciclos de verificación ({misionActual.ciclos.length})</h3>
                <p class="card-subtitle">
                  Candidato inmutable → Pruebas deterministas en sandbox → Auditor independiente
                </p>
              </div>
            </div>

            {#if misionActual.ciclos.length === 0}
              <div class="state-box">
                <strong>Aún no se ha integrado ningún ciclo candidato en esta misión.</strong>
                <span>Los implementadores siguen trabajando en sus worktrees aislados.</span>
              </div>
            {:else}
              {#each misionActual.ciclos as c}
                {@const verAud = c.auditoria ? formatearVeredicto(c.auditoria.veredicto) : null}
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
                        {#each c.candidato.archivos as arch}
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
                          {#each c.auditoria.hallazgos as h}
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
                <span class="badge {misionActual.castor.habilitado ? 'curso' : 'neutro'}">
                  Puente: {misionActual.castor.habilitado ? 'Habilitado' : 'Apagado'}
                </span>
                <span class="badge {misionActual.castor.consultado ? 'exito' : 'neutro'}">
                  {misionActual.castor.consultado ? 'Castor consultado' : 'Sin consulta HTTP a Castor'}
                </span>
              </div>
            </div>

            {#if misionActual.castor.consultas.length === 0}
              <p class="card-subtitle">
                No se requirieron consultas a Castor durante esta misión.
              </p>
            {:else}
              {#each misionActual.castor.consultas as cons}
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
                          {#each cons.casos_evaluados as caso}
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

          <!-- 4. Recibos por invocación con tokens y duración -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Recibos por invocación ({misionActual.recibos.length})</h3>
                <p class="card-subtitle">
                  Ejecutable fijado por SHA-256, confirmación de terminación de grupo de procesos y uso de tokens
                </p>
              </div>
            </div>

            {#if misionActual.recibos.length === 0}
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
                    {#each misionActual.recibos as r}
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
                        <td>{formatearDuracion(r.duracion_ms)}</td>
                        <td class="mono">
                          in: {formatearNumero(r.tokens.input_tokens)} · out: {formatearNumero(r.tokens.output_tokens)}
                          <br />
                          cache: {formatearNumero(r.tokens.cache_read_tokens)} · total: {formatearNumero(r.tokens.total_tokens)}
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
          </section>

          <!-- 5. Línea de tiempo de eventos -->
          <section class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Línea de tiempo de eventos ({misionActual.eventos.length})</h3>
                <p class="card-subtitle">Secuencia cronológica de eventos emitidos por el motor</p>
              </div>
            </div>

            {#if misionActual.eventos.length === 0}
              <div class="state-box">
                <strong>Sin eventos registrados para esta misión.</strong>
              </div>
            {:else}
              <ol class="timeline">
                {#each misionActual.eventos as ev}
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
          </section>
        {/if}
      {:else if vista === 'nueva'}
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
              {#each MANIFIESTOS_EJEMPLO as ej}
                <button
                  type="button"
                  class="btn"
                  onclick={() => elegirEjemploManifiesto(ej)}
                >
                  Cargar {ej.id.toUpperCase()}
                </button>
              {/each}
              <label class="btn">
                Elegir archivo .json
                <input
                  type="file"
                  accept=".json,application/json"
                  style="display: none"
                  onchange={cargarArchivoManifiesto}
                />
              </label>
              <button
                type="button"
                class="btn"
                onclick={() => {
                  textoManifiesto = '';
                  resultadoValidacion = null;
                  errorNuevaMision = '';
                }}
              >
                Limpiar
              </button>
            </div>
          </div>

          <textarea
            class="textarea"
            aria-label="Manifiesto S0 en formato JSON"
            placeholder="Pegá aquí el manifiesto S0 en formato JSON…"
            bind:value={textoManifiesto}
          ></textarea>

          <div class="toolbar">
            <div class="filter-group">
              <button
                type="button"
                class="btn"
                disabled={validandoManifiesto}
                onclick={ejecutarValidacionManifiesto}
              >
                {validandoManifiesto ? 'Validando…' : 'Validar manifiesto S0'}
              </button>

              <button
                type="button"
                class="btn btn-primary"
                disabled={creandoMision || !textoManifiesto.trim()}
                onclick={ejecutarCrearMision}
              >
                {creandoMision ? 'Creando misión…' : 'Crear misión'}
              </button>
            </div>
          </div>

          {#if errorNuevaMision}
            <div class="state-box error" role="alert">
              <strong>No se pudo procesar la misión</strong>
              <span>{errorNuevaMision}</span>
            </div>
          {/if}

          {#if !resultadoValidacion}
            <div class="state-box">
              <strong>Manifiesto pendiente de validación.</strong>
              <span>
                Hacé clic en «Validar manifiesto S0» para verificar el proyecto, el commit base, los alcances de escritura y el presupuesto de invocaciones.
              </span>
            </div>
          {:else if !resultadoValidacion.valido}
            <div class="state-box error" role="alert">
              <strong>El manifiesto S0 no superó la validación ({resultadoValidacion.errores.length} error(es)):</strong>
              {#each resultadoValidacion.errores as err}
                <div>• {err}</div>
              {/each}
            </div>
          {:else if resultadoValidacion.resumen}
            {@const r = resultadoValidacion.resumen}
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
                {#each r.asignaciones as asig}
                  <div class="card">
                    <div class="card-header">
                      <strong class="mono">{asig.id}</strong>
                      <span class="badge curso">{asig.agent}</span>
                    </div>
                    <div class="scope-pills">
                      {#each asig.write_scope as archivo}
                        <span class="scope-pill">{archivo}</span>
                      {/each}
                    </div>
                  </div>
                {/each}
              </div>
            </article>
          {/if}
        </section>
      {/if}
    </div>
  </main>
</div>
