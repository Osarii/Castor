<script lang="ts">
  // Vista principal del chat de orquestación por proyecto.
  import Icono from '$lib/ui/Icono.svelte';
  import {
    abrirEnLienzo,
    actualizarMensajeChat,
    agregarMensajeChat,
    asegurarConversacion,
    chats,
    guardarContextoLocal,
    obtenerContextoLocal,
    proyectos,
    seleccionarChatProyecto,
  } from '$lib/estado';
  import {
    esMensajeControl,
    esRespuestaConPlan,
    parsearListaRutas,
    requiereConfirmacionAccion,
    servicioChatCastor,
    validarContextoChat,
  } from '$lib/servicios/chatCastor';
  import { servicioObjetivos, type NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import ListaMensajes from './ListaMensajes.svelte';
  import CompositorChat from './CompositorChat.svelte';
  import AvanceObjetivo from './AvanceObjetivo.svelte';

  const proyecto = $derived(
    proyectos.lista.find((p) => p.id === chats.activoProyectoId) ?? proyectos.lista[0] ?? null,
  );

  const conversacion = $derived(
    proyecto ? (chats.porProyecto[proyecto.id] ?? null) : null,
  );

  let repo = $state('');
  let baseCommit = $state('');
  let archivosCodigoTexto = $state('');
  let archivosPruebasTexto = $state('');
  let carpetaDocs = $state('');
  let testCommand = $state('');
  let editandoContexto = $state(false);
  let enviando = $state(false);
  let refrescarAvance = $state(0);

  $effect(() => {
    if (!proyecto) return;
    if (chats.activoProyectoId !== proyecto.id) {
      seleccionarChatProyecto(proyecto.id);
    } else {
      asegurarConversacion(proyecto.id);
    }
    const ctx = obtenerContextoLocal(proyecto.id);
    repo = ctx.repo;
    baseCommit = ctx.base_commit;
    archivosCodigoTexto = ctx.archivos_codigo.join('\n');
    archivosPruebasTexto = ctx.archivos_pruebas.join('\n');
    carpetaDocs = ctx.carpeta_docs ?? '';
    testCommand = ctx.test_command ?? '';
    editandoContexto = !ctx.repo || !ctx.base_commit || ctx.archivos_codigo.length === 0 || ctx.archivos_pruebas.length === 0;
  });

  const archivosCodigo = $derived(parsearListaRutas(archivosCodigoTexto));
  const archivosPruebas = $derived(parsearListaRutas(archivosPruebasTexto));

  const contextoActual = $derived({
    proyecto_id: proyecto?.trabajo_id ?? '',
    repo,
    base_commit: baseCommit,
    archivos_codigo: archivosCodigo,
    archivos_pruebas: archivosPruebas,
    carpeta_docs: carpetaDocs,
    test_command: testCommand,
    objetivo_id: conversacion?.objetivoActivoId ?? undefined,
  });

  // Validación base (permite controles como estado/informe/ayuda sin exigir listas de archivos)
  const validacionBase = $derived(validarContextoChat(contextoActual, false));
  // Validación completa para construir (exige archivos_codigo y archivos_pruebas)
  const validacionConstruir = $derived(validarContextoChat(contextoActual, true));

  function guardarContexto() {
    if (!proyecto) return;
    guardarContextoLocal(proyecto.id, {
      repo,
      base_commit: baseCommit,
      archivos_codigo: archivosCodigo,
      archivos_pruebas: archivosPruebas,
      carpeta_docs: carpetaDocs,
      test_command: testCommand,
    });
    if (validacionConstruir.ok) {
      editandoContexto = false;
    }
  }

  async function manejarEnvioMensaje(texto: string) {
    if (!proyecto || enviando) return;
    const esControl = esMensajeControl(texto);
    const val = esControl ? validacionBase : validacionConstruir;
    if (!val.ok) {
      editandoContexto = true;
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: val.mensaje,
      });
      return;
    }

    enviando = true;
    agregarMensajeChat(proyecto.id, { rol: 'usuario', texto });

    try {
      const res = await servicioChatCastor.enviar(texto, val.contexto);
      const objetivoDestino = res.objetivo_id ?? conversacion?.objetivoActivoId ?? null;
      const accionCritica = requiereConfirmacionAccion(res.intencion) ? res.intencion : null;

      agregarMensajeChat(proyecto.id, {
        rol: 'asistente',
        texto: res.respuesta || 'Respuesta recibida de Castor.',
        intencion: res.intencion,
        plan: esRespuestaConPlan(res) ? res.plan : null,
        objetivoId: objetivoDestino,
        accionPendiente: accionCritica && objetivoDestino
          ? { intencion: accionCritica, objetivoId: objetivoDestino, estado: 'pendiente' }
          : null,
      });
      refrescarAvance += 1;
    } catch (err) {
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: `No se pudo completar la consulta: ${err instanceof Error ? err.message : String(err)}`,
      });
    } finally {
      enviando = false;
    }
  }

  async function manejarEnviarPlan(mensajeId: string, planEditado: NuevoObjetivoInput) {
    if (!proyecto) return;
    const creado = await servicioObjetivos.crear(planEditado);
    actualizarMensajeChat(proyecto.id, mensajeId, {
      plan: planEditado,
      planEnviado: true,
      planObjetivoCreadoId: creado.id,
    });
    agregarMensajeChat(proyecto.id, {
      rol: 'sistema',
      texto: `Objetivo creado en pausa (${creado.id.slice(0, 8)}) y enviado al orquestador Fiber. No se ejecuta nada hasta que lo continúes.`,
      objetivoId: creado.id,
    });
    refrescarAvance += 1;
  }

  async function manejarConfirmarAccion(mensajeId: string, objetivoId: string, intencion: 'cancelar' | 'continuar') {
    if (!proyecto) return;
    try {
      if (intencion === 'continuar') await servicioObjetivos.continuar(objetivoId, true);
      else await servicioObjetivos.cancelar(objetivoId);
      actualizarMensajeChat(proyecto.id, mensajeId, {
        accionPendiente: { intencion, objetivoId, estado: 'confirmada' },
      });
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: intencion === 'continuar'
          ? `Objetivo ${objetivoId.slice(0, 8)} autorizado para continuar.`
          : `Objetivo ${objetivoId.slice(0, 8)} cancelado en el orquestador.`,
      });
      refrescarAvance += 1;
    } catch (err) {
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: `No se pudo ${intencion === 'continuar' ? 'continuar' : 'cancelar'} el objetivo: ${err instanceof Error ? err.message : String(err)}`,
      });
    }
  }

  function manejarDescartarAccion(mensajeId: string) {
    if (!proyecto || !conversacion) return;
    const msg = conversacion.mensajes.find((m) => m.id === mensajeId);
    if (!msg?.accionPendiente) return;
    actualizarMensajeChat(proyecto.id, mensajeId, {
      accionPendiente: { ...msg.accionPendiente, estado: 'descartada' },
    });
  }
</script>

<main class="tablero chat-tablero">
  {#if !proyecto}
    <section class="blq sin-proyecto">
      <h1>Chats de orquestación</h1>
      <p class="sub">No hay proyectos cargados todavía. Crea o abre un proyecto para iniciar su chat.</p>
    </section>
  {:else}
    <header class="chat-cab">
      <div class="chat-identidad">
        <span class="mini" style:background={proyecto.color}>{proyecto.iniciales}</span>
        <div>
          <h1>{proyecto.nombre}</h1>
          <p class="sub-chat">
            {#if proyecto.trabajo_id}
              Trabajo vinculado: <code class="mono">{proyecto.trabajo_id}</code>
            {:else}
              Sin trabajo vinculado
            {/if}
          </p>
        </div>
      </div>

      <div class="chat-acciones-cab">
        {#if proyecto.trabajo_id}
          <button
            type="button"
            class="btn"
            aria-expanded={editandoContexto}
            onclick={() => { editandoContexto = !editandoContexto; }}
          >
            {editandoContexto ? 'Ocultar contexto' : 'Contexto y alcance'}
          </button>
        {/if}
        <button type="button" class="btn" onclick={() => abrirEnLienzo(proyecto.id)}>
          <Icono nombre="nodo" />
          Ver proyecto
        </button>
      </div>
    </header>

    {#if !proyecto.trabajo_id}
      <section class="blq aviso-vinculo" role="alert">
        <div class="aviso-icono"><Icono nombre="alerta" /></div>
        <div class="aviso-cuerpo">
          <h2>Este proyecto aún no está vinculado a un trabajo</h2>
          <p>
            Para usar el chat de orquestación, abre la vista del proyecto y elige un trabajo en el selector
            <strong>«Vincular a un trabajo»</strong>. Mientras no esté vinculado, no se enviará nada al orquestador.
          </p>
          <button type="button" class="btn btn-pri" onclick={() => abrirEnLienzo(proyecto.id)}>
            Ir a la vista del proyecto
          </button>
        </div>
      </section>
    {:else}
      {#if editandoContexto || !validacionBase.ok}
        <section class="blq contexto-panel" aria-label="Contexto del repositorio y alcance">
          <div class="ctx-grid">
            <label>
              <span class="mono">REPOSITORIO (repo)</span>
              <input
                type="text"
                bind:value={repo}
                placeholder="/ruta/al/repositorio"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">COMMIT BASE (base_commit)</span>
              <input
                type="text"
                bind:value={baseCommit}
                placeholder="SHA-1 de 40 caracteres"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">COMANDO DE PRUEBAS (test_command)</span>
              <input
                type="text"
                bind:value={testCommand}
                placeholder="bun test (por defecto cargo test)"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">CARPETA DE DOCUMENTOS (carpeta_docs)</span>
              <input
                type="text"
                bind:value={carpetaDocs}
                placeholder="docs/fases"
                onchange={guardarContexto}
              />
            </label>
          </div>

          <div class="ctx-rutas">
            <label>
              <span class="mono">ARCHIVOS DE CÓDIGO (uno por línea · obligatorio para construir)</span>
              <textarea
                rows="3"
                bind:value={archivosCodigoTexto}
                placeholder="src/crm/clientes.ts&#10;src/crm/pedidos.ts"
                onchange={guardarContexto}
              ></textarea>
            </label>
            <label>
              <span class="mono">ARCHIVOS DE PRUEBAS (uno por línea · obligatorio para construir)</span>
              <textarea
                rows="3"
                bind:value={archivosPruebasTexto}
                placeholder="tests/crm/clientes.test.ts"
                onchange={guardarContexto}
              ></textarea>
            </label>
          </div>

          <p class="ctx-ayuda">
            Rutas exactas relativas al repositorio dentro de <code>src/</code>, <code>tests/</code>,
            <code>workflows/</code> o <code>docs/</code> (sin comodines ni rutas repetidas entre código y pruebas).
          </p>

          <div class="ctx-pie">
            {#if !validacionConstruir.ok}
              <div class="ctx-errores" role="alert">
                {#each validacionConstruir.errores as err (err)}
                  <span class="ctx-falta">
                    <Icono nombre="alerta" />
                    {err}
                  </span>
                {/each}
              </div>
            {:else}
              <span class="ctx-ok mono">Contexto y alcance listos para construir y consultar.</span>
            {/if}
            <button type="button" class="btn" onclick={guardarContexto}>Guardar contexto</button>
          </div>
        </section>
      {/if}
    {/if}

    <section class="blq chat-panel" aria-label="Conversación del proyecto {proyecto.nombre}">
      <ListaMensajes
        mensajes={conversacion?.mensajes ?? []}
        {enviando}
        onEnviarPlan={manejarEnviarPlan}
        onConfirmarAccion={manejarConfirmarAccion}
        onDescartarAccion={manejarDescartarAccion}
      />

      <CompositorChat
        deshabilitado={!proyecto.trabajo_id || !validacionBase.ok}
        {enviando}
        mostrarSugerencias={(conversacion?.mensajes.length ?? 0) === 0}
        onEnviar={manejarEnvioMensaje}
      />
    </section>

    <AvanceObjetivo
      trabajoId={proyecto.trabajo_id}
      objetivoActivoId={conversacion?.objetivoActivoId ?? null}
      refrescarClave={refrescarAvance}
    />
  {/if}
</main>

<style>
  .chat-tablero {
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .chat-cab {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }
  .chat-identidad {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .chat-identidad h1 {
    font-size: 26px;
    line-height: 1.1;
  }
  .mini {
    width: 38px;
    height: 38px;
    border-radius: 11px;
    display: grid;
    place-items: center;
    font: 700 14px var(--sans);
    color: #0b2414;
    flex: none;
  }
  .sub-chat {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: var(--tx-2);
  }
  .chat-acciones-cab {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .aviso-vinculo {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    background: var(--ambar-bg);
  }
  .aviso-icono {
    color: var(--ambar);
    margin-top: 2px;
  }
  .aviso-cuerpo {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }
  .aviso-cuerpo p {
    margin: 0;
    color: var(--tx-2);
    line-height: 1.45;
  }
  .contexto-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
  }
  .ctx-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
    gap: 10px;
  }
  .ctx-rutas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 10px;
  }
  .ctx-grid label,
  .ctx-rutas label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ctx-grid label span,
  .ctx-rutas label span {
    color: var(--tx-3);
  }
  .ctx-grid input,
  .ctx-rutas textarea {
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
    font: inherit;
  }
  .ctx-rutas textarea {
    resize: vertical;
    font-family: var(--mono);
    font-size: 12px;
    line-height: 1.45;
  }
  .ctx-ayuda {
    margin: 0;
    font-size: 12px;
    color: var(--tx-3);
  }
  .ctx-ayuda code {
    font-family: var(--mono);
  }
  .ctx-pie {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .ctx-errores {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
    min-width: 240px;
  }
  .ctx-falta {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--ambar);
    font-size: 12.5px;
  }
  .ctx-ok {
    color: var(--ac);
  }
  .chat-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 360px;
    max-height: 62vh;
  }
  .sin-proyecto {
    padding: 28px;
  }
</style>
