<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import Logo from '$lib/ui/Logo.svelte';
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import "./escucha-publico.css";
  import { onDestroy, onMount } from 'svelte';
  import { sondear } from '$lib/util/sondeo';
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
  let temporizadorMonitoreo: (() => void) | null = null;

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
    temporizadorMonitoreo = sondear(async () => {
      if (trackId && trackToken && seguimiento) {
        await consultarSeguimiento(true);
      }
    }, 15000, false);
  }

  function detenerMonitoreo() {
    if (temporizadorMonitoreo) {
      temporizadorMonitoreo();
      temporizadorMonitoreo = null;
    }
  }
</script>

<div class="portal-escucha">
  <!-- Cabecera principal -->
  <header class="portal-header">
    <div class="portal-marca">
      <span class="marca-icono" aria-hidden="true"><Logo /></span>
      <div>
        <h1 class="marca-titulo"><NombreMarca /> · Escucha</h1>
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
        <section transition:suave|global class="tarjeta comprobante-exito" role="alert" aria-live="assertive">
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
            <div transition:suave|global class="alerta-error" role="alert">{errorEnvio}</div>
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
          <details use:plegable class="bloque-desplegable">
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
              <span>Autorizo a que el equipo de Quimera se comunique conmigo respecto a este reporte.</span>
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
            <div transition:suave|global class="alerta-error" role="alert">{errorSeguimiento}</div>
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
