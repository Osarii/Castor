<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import {
    servicioEscuchaPublico,
    validarDatosReportePublico,
    validarAdjuntosPublicos,
    parsearComprobante,
    descargarComprobante,
    leerArchivoParaAdjunto,
    ETIQUETAS_ESTADO,
    ETIQUETAS_TIPO,
    MAX_ADJUNTOS,
    MAX_BYTES_TOTAL,
    type TipoReporte,
    type AdjuntoPublicoEntrada,
    type ComprobanteSeguimiento,
    type ReporteSeguimientoPublico,
  } from '$lib/servicios/escuchaPublico';
  import { tema, cambiarTema } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  interface Props {
    onCerrar?: () => void;
  }
  let { onCerrar }: Props = $props();

  type Pestana = 'reportar' | 'seguimiento';
  let pestana = $state<Pestana>('reportar');

  // Estado del formulario de reporte
  let kind = $state<TipoReporte>('bug');
  let title = $state('');
  let description = $state('');
  let steps = $state('');
  let expected = $state('');
  let version = $state('');
  let platform = $state('');
  let name = $state('');
  let email = $state('');
  let consent = $state(false);

  let adjuntos = $state<AdjuntoPublicoEntrada[]>([]);
  let cargandoArchivos = $state(false);
  let errorAdjuntos = $state('');

  let enviando = $state(false);
  let errorEnvio = $state('');
  let comprobanteGenerado = $state<ComprobanteSeguimiento | null>(null);
  let claveCopiada = $state(false);

  // Estado de consulta de seguimiento
  let trackId = $state('');
  let trackToken = $state('');
  let consultando = $state(false);
  let errorSeguimiento = $state('');
  let seguimiento = $state<ReporteSeguimientoPublico | null>(null);
  let monitoreoActivo = $state(false);
  let ultimaConsulta = $state('');
  let temporizadorMonitoreo: ReturnType<typeof setInterval> | null = null;

  // Cálculos derivados
  const bytesUsados = $derived(adjuntos.reduce((acc, a) => acc + a.tamano, 0));
  const porcentajeBytes = $derived(Math.min(100, Math.round((bytesUsados / MAX_BYTES_TOTAL) * 100)));
  const puedeAgregarAdjuntos = $derived(adjuntos.length < MAX_ADJUNTOS && bytesUsados < MAX_BYTES_TOTAL);

  onMount(() => {
    // Detección inicial de versión y plataforma
    if (typeof navigator !== 'undefined') {
      platform = `${navigator.platform || ''} (${navigator.userAgent.slice(0, 50)})`.trim().slice(0, 80);
    }
    version = '0.1.0';

    // Sincronización con hash de URL si existe (#seguimiento o #reportar)
    if (typeof window !== 'undefined') {
      const hash = window.location.hash.toLowerCase();
      if (hash.includes('seguimiento')) {
        pestana = 'seguimiento';
      }
    }
  });

  onDestroy(() => {
    detenerMonitoreo();
  });

  function formatearTamano(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  function formatearFecha(iso: string): string {
    try {
      const d = new Date(iso);
      return d.toLocaleString('es-ES', {
        dateStyle: 'medium',
        timeStyle: 'short',
      });
    } catch {
      return iso;
    }
  }

  async function manejarSeleccionArchivos(evento: Event) {
    const input = evento.target as HTMLInputElement;
    if (!input.files || input.files.length === 0) return;

    errorAdjuntos = '';
    cargandoArchivos = true;

    try {
      const nuevosArchivos = Array.from(input.files);
      if (adjuntos.length + nuevosArchivos.length > MAX_ADJUNTOS) {
        throw new Error(`Se permite un máximo de ${MAX_ADJUNTOS} archivos adjuntos.`);
      }

      for (const f of nuevosArchivos) {
        if (f.size > MAX_BYTES_TOTAL) {
          throw new Error(`El archivo ${f.name} excede el límite total de 3 MiB.`);
        }
        const adj = await leerArchivoParaAdjunto(f);
        adjuntos = [...adjuntos, adj];
      }

      const validacion = validarAdjuntosPublicos(adjuntos);
      if (!validacion.valido) {
        throw new Error(validacion.error);
      }
    } catch (err) {
      errorAdjuntos = err instanceof Error ? err.message : 'Error al procesar archivos adjuntos.';
    } finally {
      cargandoArchivos = false;
      input.value = '';
    }
  }

  function eliminarAdjunto(indice: number) {
    adjuntos = adjuntos.filter((_, i) => i !== indice);
    errorAdjuntos = '';
  }

  async function enviarReporte(e: Event) {
    e.preventDefault();
    if (enviando) return;

    errorEnvio = '';
    const validacion = validarDatosReportePublico({
      kind,
      title,
      description,
      steps,
      expected,
      version,
      platform,
      name,
      email,
    });

    if (!validacion.valido) {
      errorEnvio = validacion.error || 'Revisa los campos del formulario.';
      return;
    }

    const valAdj = validarAdjuntosPublicos(adjuntos);
    if (!valAdj.valido) {
      errorEnvio = valAdj.error || 'Revisa los adjuntos.';
      return;
    }

    enviando = true;

    try {
      const recibo = await servicioEscuchaPublico.enviarReporte({
        kind,
        title,
        description,
        steps,
        expected,
        version,
        platform,
        name,
        email,
        consent,
        attachments: adjuntos,
      });

      comprobanteGenerado = recibo;
      // Limpiar formulario tras envío exitoso
      title = '';
      description = '';
      steps = '';
      expected = '';
      name = '';
      email = '';
      consent = false;
      adjuntos = [];
    } catch (err) {
      errorEnvio = err instanceof Error ? err.message : 'No se pudo enviar el reporte. Inténtalo de nuevo.';
    } finally {
      enviando = false;
    }
  }

  async function copiarClave() {
    if (!comprobanteGenerado) return;
    try {
      await navigator.clipboard.writeText(comprobanteGenerado.tracking_token);
      claveCopiada = true;
      setTimeout(() => (claveCopiada = false), 3000);
    } catch {
      // Fallback si el portapapeles no está disponible
    }
  }

  function irASeguimientoConComprobante() {
    if (!comprobanteGenerado) return;
    trackId = comprobanteGenerado.id;
    trackToken = comprobanteGenerado.tracking_token;
    pestana = 'seguimiento';
    comprobanteGenerado = null;
    void consultarSeguimiento();
  }

  async function importarComprobanteArchivo(evento: Event) {
    const input = evento.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    errorSeguimiento = '';
    try {
      const texto = await file.text();
      const datos = parsearComprobante(texto);
      trackId = datos.id;
      trackToken = datos.tracking_token;
      await consultarSeguimiento();
    } catch (err) {
      errorSeguimiento = err instanceof Error ? err.message : 'Error al leer el comprobante JSON.';
    } finally {
      input.value = '';
    }
  }

  async function consultarSeguimiento(silencioso = false) {
    if (!silencioso) {
      errorSeguimiento = '';
      consultando = true;
    }

    try {
      const resultado = await servicioEscuchaPublico.consultarSeguimiento(trackId, trackToken);
      seguimiento = resultado;
      ultimaConsulta = new Date().toLocaleTimeString('es-ES', { timeStyle: 'medium' });
    } catch (err) {
      if (!silencioso) {
        errorSeguimiento = err instanceof Error ? err.message : 'No se pudo consultar el seguimiento.';
        seguimiento = null;
      }
    } finally {
      if (!silencioso) consultando = false;
    }
  }

  function alternarMonitoreo() {
    monitoreoActivo = !monitoreoActivo;
    if (monitoreoActivo) {
      iniciarMonitoreo();
    } else {
      detenerMonitoreo();
    }
  }

  function iniciarMonitoreo() {
    detenerMonitoreo();
    temporizadorMonitoreo = setInterval(() => {
      if (trackId && trackToken && seguimiento) {
        void consultarSeguimiento(true);
      }
    }, 15000);
  }

  function detenerMonitoreo() {
    if (temporizadorMonitoreo) {
      clearInterval(temporizadorMonitoreo);
      temporizadorMonitoreo = null;
    }
  }
</script>

<div class="portal-escucha">
  <!-- Cabecera principal -->
  <header class="portal-header">
    <div class="portal-marca">
      <span class="marca-icono" aria-hidden="true"><Icono nombre="campana" /></span>
      <div>
        <h1 class="marca-titulo">Castor · Escucha</h1>
        <p class="marca-sub">Portal público de reportes y seguimiento anónimo</p>
      </div>
    </div>

    <div class="portal-acciones">
      <!-- Selector de tema -->
      <button
        type="button"
        class="btn-icono"
        aria-label="Cambiar tema de color"
        onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}
      >
        <Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />
      </button>

      {#if onCerrar}
        <button type="button" class="btn-secundario" onclick={onCerrar}>
          Volver a la aplicación
        </button>
      {/if}
    </div>
  </header>

  <!-- Pestañas de navegación -->
  <nav class="portal-nav" aria-label="Navegación del portal">
    <button
      type="button"
      class="nav-tab"
      class:activo={pestana === 'reportar'}
      onclick={() => (pestana = 'reportar')}
    >
      <Icono nombre="campana" />
      <span>Enviar reporte</span>
    </button>
    <button
      type="button"
      class="nav-tab"
      class:activo={pestana === 'seguimiento'}
      onclick={() => (pestana = 'seguimiento')}
    >
      <Icono nombre="buscar" />
      <span>Consultar seguimiento</span>
    </button>
  </nav>

  <!-- CUERPO PRINCIPAL -->
  <main class="portal-cuerpo">
    <!-- PESTAÑA: ENVIAR REPORTE -->
    {#if pestana === 'reportar'}
      {#if comprobanteGenerado}
        <!-- Pantalla de confirmación y entrega única de la clave privada -->
        <section class="tarjeta comprobante-exito" role="alert" aria-live="assertive">
          <div class="icono-exito" aria-hidden="true">
            <Icono nombre="hecho" />
          </div>
          <h2>¡Reporte recibido con éxito!</h2>
          <p class="exito-desc">
            Tu reporte ha sido registrado de forma segura. Se ha generado un comprobante con tu clave privada de seguimiento.
          </p>

          <div class="aviso-seguridad">
            <strong>Importante:</strong> La clave privada solo se muestra en este momento.
            No se guarda en texto claro en ningún servidor y no podrá recuperarse si la pierdes.
          </div>

          <div class="bloque-clave">
            <div class="campo-dato">
              <span class="etiqueta-dato">Identificador de reporte:</span>
              <code class="valor-dato mono">{comprobanteGenerado.id}</code>
            </div>
            <div class="campo-dato">
              <span class="etiqueta-dato">Clave privada de seguimiento:</span>
              <code class="valor-dato mono token">{comprobanteGenerado.tracking_token}</code>
            </div>
          </div>

          <div class="acciones-comprobante">
            <button
              type="button"
              class="btn-principal"
              onclick={() => descargarComprobante(comprobanteGenerado!)}
            >
              <Icono nombre="descargar" />
              <span>Descargar comprobante JSON</span>
            </button>

            <button type="button" class="btn-secundario" onclick={copiarClave}>
              <span>{claveCopiada ? '¡Copiada!' : 'Copiar clave'}</span>
            </button>

            <button type="button" class="btn-secundario" onclick={irASeguimientoConComprobante}>
              <span>Ver seguimiento ahora</span>
            </button>
          </div>

          <button
            type="button"
            class="enlace-accion"
            onclick={() => (comprobanteGenerado = null)}
          >
            ← Enviar otro reporte
          </button>
        </section>
      {:else}
        <!-- Formulario de envío de reporte -->
        <form class="tarjeta form-reporte" onsubmit={enviarReporte}>
          {#if errorEnvio}
            <div class="alerta-error" role="alert">{errorEnvio}</div>
          {/if}

          <!-- Selector de tipo -->
          <fieldset class="campo-grupo">
            <legend class="campo-label">Tipo de reporte</legend>
            <div class="selector-tipo">
              <label class="opcion-tipo" class:seleccionado={kind === 'bug'}>
                <input type="radio" name="kind" value="bug" bind:group={kind} />
                <strong>Error de software</strong>
                <span>Algo no funciona o falla inesperadamente.</span>
              </label>

              <label class="opcion-tipo" class:seleccionado={kind === 'recomendacion'}>
                <input type="radio" name="kind" value="recomendacion" bind:group={kind} />
                <strong>Idea o mejora</strong>
                <span>Sugerencia para optimizar el producto.</span>
              </label>

              <label class="opcion-tipo" class:seleccionado={kind === 'experiencia'}>
                <input type="radio" name="kind" value="experiencia" bind:group={kind} />
                <strong>Experiencia de uso</strong>
                <span>Opinión o comentario general de uso.</span>
              </label>
            </div>
          </fieldset>

          <!-- Título -->
          <div class="campo">
            <div class="campo-cabecera">
              <label for="titulo" class="campo-label">Título breve *</label>
              <span class="contador-caracteres mono">{title.length}/160</span>
            </div>
            <input
              id="titulo"
              type="text"
              class="input-texto"
              placeholder="Ej.: Error al exportar archivo en el menú lateral"
              maxlength="160"
              required
              bind:value={title}
            />
          </div>

          <!-- Descripción -->
          <div class="campo">
            <div class="campo-cabecera">
              <label for="desc" class="campo-label">Descripción detallada *</label>
              <span class="contador-caracteres mono">{description.length}/5000</span>
            </div>
            <textarea
              id="desc"
              class="input-texto textarea"
              rows="5"
              placeholder="Explica con claridad qué sucedió, qué viste o cuál es tu recomendación..."
              maxlength="5000"
              required
              bind:value={description}
            ></textarea>
          </div>

          <!-- Pasos y Resultado (especialmente para bugs) -->
          <div class="fila-dos">
            <div class="campo">
              <div class="campo-cabecera">
                <label for="pasos" class="campo-label">Pasos para reproducir (opcional)</label>
                <span class="contador-caracteres mono">{steps.length}/5000</span>
              </div>
              <textarea
                id="pasos"
                class="input-texto textarea"
                rows="3"
                placeholder="1. Abrir menú&#10;2. Presionar Exportar&#10;3. Ocurre el error..."
                maxlength="5000"
                bind:value={steps}
              ></textarea>
            </div>

            <div class="campo">
              <div class="campo-cabecera">
                <label for="esperado" class="campo-label">Resultado esperado (opcional)</label>
                <span class="contador-caracteres mono">{expected.length}/3000</span>
              </div>
              <textarea
                id="esperado"
                class="input-texto textarea"
                rows="3"
                placeholder="Lo que debió haber ocurrido..."
                maxlength="3000"
                bind:value={expected}
              ></textarea>
            </div>
          </div>

          <!-- Metadatos técnicos opcionales -->
          <details class="bloque-desplegable">
            <summary class="desplegable-resumen">Detalles del entorno (opcional)</summary>
            <div class="desplegable-contenido fila-dos">
              <div class="campo">
                <label for="version" class="campo-label">Versión de la aplicación</label>
                <input
                  id="version"
                  type="text"
                  class="input-texto"
                  maxlength="80"
                  bind:value={version}
                />
              </div>
              <div class="campo">
                <label for="plataforma" class="campo-label">Sistema operativo / Navegador</label>
                <input
                  id="plataforma"
                  type="text"
                  class="input-texto"
                  maxlength="80"
                  bind:value={platform}
                />
              </div>
            </div>
          </details>

          <!-- Adjuntos -->
          <fieldset class="campo-grupo">
            <legend class="campo-label">Archivos adjuntos (opcional)</legend>
            <p class="campo-ayuda">
              Hasta 3 archivos (capturas PNG, JPEG, WebP o registros de texto UTF-8), máximo 3 MiB sumados.
            </p>

            {#if errorAdjuntos}
              <div class="alerta-error">{errorAdjuntos}</div>
            {/if}

            <div class="zona-archivos">
              {#if puedeAgregarAdjuntos}
                <label class="btn-subir" class:cargando={cargandoArchivos}>
                  <Icono nombre="adjunto" />
                  <span>{cargandoArchivos ? 'Procesando archivo…' : 'Seleccionar archivos'}</span>
                  <input
                    type="file"
                    accept="image/png,image/jpeg,image/webp,text/plain,.txt,.log"
                    multiple
                    onchange={manejarSeleccionArchivos}
                    disabled={cargandoArchivos}
                  />
                </label>
              {/if}

              <div class="barra-limite">
                <div class="barra-llenado" style:width="{porcentajeBytes}%"></div>
              </div>
              <span class="mono texto-tamano">
                {adjuntos.length}/3 archivos — {formatearTamano(bytesUsados)} de 3 MiB
              </span>
            </div>

            {#if adjuntos.length > 0}
              <ul class="lista-adjuntos">
                {#each adjuntos as a, i}
                  <li class="item-adjunto">
                    <span class="adjunto-icono"><Icono nombre="libro" /></span>
                    <span class="adjunto-nombre" title={a.nombre}>{a.nombre}</span>
                    <span class="adjunto-tamano mono">{formatearTamano(a.tamano)}</span>
                    <button
                      type="button"
                      class="btn-quitar"
                      aria-label="Eliminar {a.nombre}"
                      onclick={() => eliminarAdjunto(i)}
                    >
                      <Icono nombre="cerrar" />
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          </fieldset>

          <!-- Contacto voluntario -->
          <fieldset class="campo-grupo contacto-grupo">
            <legend class="campo-label">Contacto (totalmente opcional)</legend>
            <p class="campo-ayuda">
              Si deseas que el equipo te responda o te haga consultas sobre este reporte, puedes indicar tus datos.
            </p>

            <div class="fila-dos">
              <div class="campo">
                <label for="nombre" class="campo-label">Nombre o alias</label>
                <input
                  id="nombre"
                  type="text"
                  class="input-texto"
                  placeholder="Tu nombre"
                  maxlength="80"
                  bind:value={name}
                />
              </div>
              <div class="campo">
                <label for="correo" class="campo-label">Correo electrónico</label>
                <input
                  id="correo"
                  type="email"
                  class="input-texto"
                  placeholder="tu@correo.com"
                  maxlength="120"
                  bind:value={email}
                />
              </div>
            </div>

            <label class="checkbox-label">
              <input type="checkbox" bind:checked={consent} />
              <span>Autorizo a que el equipo de Castor se comunique conmigo respecto a este reporte.</span>
            </label>
          </fieldset>

          <!-- Botón de envío -->
          <div class="pie-formulario">
            <button type="submit" class="btn-principal grande" disabled={enviando || !title.trim() || !description.trim()}>
              {#if enviando}
                <span>Enviando reporte seguro…</span>
              {:else}
                <Icono nombre="enviar" />
                <span>Enviar reporte y recibir comprobante</span>
              {/if}
            </button>
          </div>
        </form>
      {/if}
    {/if}

    <!-- PESTAÑA: CONSULTAR SEGUIMIENTO -->
    {#if pestana === 'seguimiento'}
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
              type="password"
              class="input-texto mono"
              placeholder="Token de 64 caracteres"
              required
              bind:value={trackToken}
            />
          </div>

          {#if errorSeguimiento}
            <div class="alerta-error" role="alert">{errorSeguimiento}</div>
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
    {/if}
  </main>
</div>

<style>
  .portal-escucha {
    max-width: 860px;
    margin: 0 auto;
    padding: var(--s5) var(--s4) var(--s7);
    color: var(--tx);
    font-family: var(--sans);
  }

  .portal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s4);
    margin-bottom: var(--s5);
  }

  .portal-marca {
    display: flex;
    align-items: center;
    gap: var(--s3);
  }

  .marca-icono {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    color: var(--lima);
  }

  .marca-titulo {
    margin: 0;
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .marca-sub {
    margin: 2px 0 0;
    font-size: 13px;
    color: var(--tx-2);
  }

  .portal-acciones {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }

  .portal-nav {
    display: flex;
    gap: var(--s2);
    border-bottom: 1px solid var(--line);
    margin-bottom: var(--s5);
    padding-bottom: var(--s2);
  }

  .nav-tab {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    padding: var(--s2) var(--s4);
    border-radius: var(--r-sm);
    font-weight: 600;
    font-size: 13.5px;
    color: var(--tx-2);
    transition: all var(--t-rapido) var(--e-out);
  }

  .nav-tab:hover {
    background: var(--hover);
    color: var(--tx);
  }

  .nav-tab.activo {
    background: var(--bloque);
    color: var(--lima);
    box-shadow: var(--sombra-blq);
    border: 1px solid var(--line);
  }

  .tarjeta {
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    padding: var(--s6);
    box-shadow: var(--sombra-blq);
  }

  .campo {
    display: flex;
    flex-direction: column;
    gap: var(--s1);
    margin-bottom: var(--s4);
  }

  .campo-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .campo-label {
    font-size: 13px;
    font-weight: 600;
    color: var(--tx);
  }

  .contador-caracteres {
    font-size: 11px;
    color: var(--tx-3);
  }

  .campo-ayuda {
    margin: var(--s1) 0 var(--s3);
    font-size: 12px;
    color: var(--tx-2);
  }

  .input-texto {
    width: 100%;
    padding: 10px 12px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    color: var(--tx);
    font-size: 13.5px;
    transition: border-color var(--t-rapido) var(--e-out);
  }

  .input-texto:focus {
    outline: none;
    border-color: var(--lima);
  }

  .textarea {
    resize: vertical;
    line-height: 1.5;
  }

  .fila-dos {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--s4);
  }

  @media (max-width: 640px) {
    .fila-dos {
      grid-template-columns: 1fr;
    }
  }

  /* Selector de tipo */
  .selector-tipo {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--s3);
    margin-top: var(--s2);
  }

  @media (max-width: 700px) {
    .selector-tipo {
      grid-template-columns: 1fr;
    }
  }

  .opcion-tipo {
    display: flex;
    flex-direction: column;
    padding: var(--s3) var(--s4);
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    cursor: pointer;
    transition: all var(--t-rapido) var(--e-out);
  }

  .opcion-tipo input {
    position: absolute;
    opacity: 0;
  }

  .opcion-tipo strong {
    font-size: 13px;
    color: var(--tx);
  }

  .opcion-tipo span {
    font-size: 11.5px;
    color: var(--tx-3);
    margin-top: 2px;
  }

  .opcion-tipo.seleccionado {
    border-color: var(--lima);
    background: var(--hover);
  }

  /* Adjuntos */
  .zona-archivos {
    display: flex;
    flex-direction: column;
    gap: var(--s2);
    margin-top: var(--s2);
  }

  .btn-subir {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s2);
    padding: var(--s3) var(--s4);
    background: var(--bloque-2);
    border: 1px dashed var(--line-2);
    border-radius: var(--r-md);
    cursor: pointer;
    font-weight: 500;
    transition: all var(--t-rapido) var(--e-out);
  }

  .btn-subir:hover {
    background: var(--hover);
    border-color: var(--lima);
  }

  .btn-subir input {
    display: none;
  }

  .barra-limite {
    width: 100%;
    height: 4px;
    background: var(--line);
    border-radius: 2px;
    overflow: hidden;
  }

  .barra-llenado {
    height: 100%;
    background: var(--lima);
    transition: width var(--t-medio) var(--e-out);
  }

  .texto-tamano {
    font-size: 11.5px;
    color: var(--tx-3);
  }

  .lista-adjuntos {
    list-style: none;
    margin: var(--s3) 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--s2);
  }

  .item-adjunto {
    display: flex;
    align-items: center;
    gap: var(--s3);
    padding: var(--s2) var(--s3);
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    font-size: 12.5px;
  }

  .adjunto-nombre {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .adjunto-tamano {
    color: var(--tx-3);
    font-size: 11px;
  }

  .btn-quitar {
    color: var(--tx-3);
    padding: 4px;
    border-radius: 4px;
  }

  .btn-quitar:hover {
    color: #e53935;
    background: rgba(229, 57, 53, 0.1);
  }

  /* Contacto y consentimiento */
  .checkbox-label {
    display: flex;
    align-items: flex-start;
    gap: var(--s2);
    margin-top: var(--s3);
    font-size: 12.5px;
    color: var(--tx-2);
    cursor: pointer;
  }

  .checkbox-label input {
    margin-top: 3px;
    accent-color: var(--lima);
  }

  /* Botones principales */
  .btn-principal {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s2);
    padding: 10px 18px;
    background: var(--lima);
    color: #0b2414;
    font-weight: 600;
    border-radius: var(--r-md);
    transition: opacity var(--t-rapido) var(--e-out);
  }

  .btn-principal:hover:not(:disabled) {
    opacity: 0.9;
  }

  .btn-principal:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-principal.grande {
    width: 100%;
    padding: 14px;
    font-size: 14.5px;
  }

  .btn-secundario {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--s2);
    padding: 8px 14px;
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    color: var(--tx);
    font-weight: 500;
  }

  .btn-secundario:hover {
    background: var(--hover);
  }

  .btn-icono {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    border-radius: var(--r-sm);
    border: 1px solid var(--line);
    background: var(--bloque);
    color: var(--tx-2);
  }

  .btn-icono:hover {
    color: var(--tx);
    background: var(--hover);
  }

  .alerta-error {
    padding: var(--s3) var(--s4);
    background: rgba(229, 57, 53, 0.12);
    border: 1px solid rgba(229, 57, 53, 0.3);
    color: #d32f2f;
    border-radius: var(--r-sm);
    font-size: 13px;
    margin-bottom: var(--s4);
  }

  /* Comprobante de éxito */
  .comprobante-exito {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: var(--s7) var(--s6);
  }

  .icono-exito {
    width: 56px;
    height: 56px;
    border-radius: 50%;
    background: rgba(124, 179, 66, 0.15);
    color: var(--lima);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: var(--s4);
  }

  .exito-desc {
    max-width: 500px;
    color: var(--tx-2);
    font-size: 14px;
    margin: var(--s2) 0 var(--s5);
  }

  .aviso-seguridad {
    max-width: 580px;
    padding: var(--s3) var(--s4);
    background: var(--ambar-bg);
    border: 1px solid rgba(185, 121, 30, 0.3);
    border-radius: var(--r-sm);
    color: var(--ambar);
    font-size: 13px;
    margin-bottom: var(--s5);
    text-align: left;
  }

  .bloque-clave {
    width: 100%;
    max-width: 580px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    padding: var(--s4);
    display: flex;
    flex-direction: column;
    gap: var(--s3);
    text-align: left;
    margin-bottom: var(--s6);
  }

  .campo-dato {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .etiqueta-dato {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--tx-3);
  }

  .valor-dato {
    padding: 6px 10px;
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: 6px;
    font-size: 12.5px;
    word-break: break-all;
  }

  .valor-dato.token {
    color: var(--lima);
    font-weight: 600;
  }

  .acciones-comprobante {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s3);
    justify-content: center;
    margin-bottom: var(--s5);
  }

  .enlace-accion {
    color: var(--tx-2);
    font-size: 13px;
    margin-top: var(--s2);
  }

  .enlace-accion:hover {
    color: var(--tx);
  }

  /* Seguimiento */
  .seguimiento-cabecera {
    margin-bottom: var(--s5);
  }

  .seguimiento-cabecera h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 700;
  }

  .seguimiento-desc {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--tx-2);
  }

  .zona-importar-comprobante {
    display: flex;
    align-items: center;
    gap: var(--s3);
    margin-bottom: var(--s5);
    padding-bottom: var(--s4);
    border-bottom: 1px dashed var(--line);
  }

  .btn-archivo {
    cursor: pointer;
  }

  .btn-archivo input {
    display: none;
  }

  .o-divisor {
    font-size: 12px;
    color: var(--tx-3);
  }

  .resultado-seguimiento {
    margin-top: var(--s6);
    padding-top: var(--s5);
    border-top: 1px solid var(--line);
  }

  .resultado-cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s4);
    margin-bottom: var(--s3);
  }

  .badge-tipo {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--tx-3);
  }

  .resultado-titulo {
    margin: 4px 0 0;
    font-size: 18px;
    font-weight: 700;
  }

  .badge-estado {
    padding: 6px 12px;
    border-radius: var(--r-sm);
    font-size: 12.5px;
    font-weight: 600;
  }

  .badge-estado[data-estado='nuevo'] {
    background: var(--hover);
    color: var(--tx);
  }

  .badge-estado[data-estado='en_revision'] {
    background: rgba(79, 127, 166, 0.15);
    color: var(--azul);
  }

  .badge-estado[data-estado='planificado'] {
    background: var(--ambar-bg);
    color: var(--ambar);
  }

  .badge-estado[data-estado='resuelto'] {
    background: rgba(124, 179, 66, 0.15);
    color: var(--lima);
  }

  .badge-estado[data-estado='cerrado'] {
    background: var(--line);
    color: var(--tx-3);
  }

  .fechas-info {
    display: flex;
    gap: var(--s2);
    font-size: 12px;
    color: var(--tx-3);
    margin-bottom: var(--s4);
  }

  .barra-monitoreo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: var(--s2) var(--s3);
    background: var(--bloque-2);
    border-radius: var(--r-sm);
    margin-bottom: var(--s5);
  }

  .switch-monitoreo {
    display: flex;
    align-items: center;
    gap: var(--s2);
    font-size: 12.5px;
    cursor: pointer;
  }

  .switch-monitoreo input {
    accent-color: var(--lima);
  }

  .ultima-hora {
    font-size: 11px;
    color: var(--tx-3);
  }

  .historial-bloque h4 {
    margin: 0 0 var(--s3);
    font-size: 14px;
    font-weight: 600;
  }

  .linea-tiempo {
    list-style: none;
    margin: 0;
    padding: 0 0 0 var(--s3);
    border-left: 2px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: var(--s3);
  }

  .item-tiempo {
    position: relative;
  }

  .punto-tiempo {
    position: absolute;
    left: calc(-1 * var(--s3) - 5px);
    top: 4px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--lima);
  }

  .contenido-tiempo {
    display: flex;
    align-items: baseline;
    gap: var(--s3);
  }

  .estado-tiempo {
    font-size: 13px;
  }

  .fecha-tiempo {
    font-size: 11.5px;
    color: var(--tx-3);
  }

  .aviso-privacidad {
    display: flex;
    align-items: flex-start;
    gap: var(--s3);
    margin-top: var(--s6);
    padding: var(--s3) var(--s4);
    background: var(--bloque-2);
    border-radius: var(--r-sm);
    font-size: 12px;
    color: var(--tx-2);
  }

  .icono-candado {
    color: var(--tx-3);
    margin-top: 2px;
  }
</style>
