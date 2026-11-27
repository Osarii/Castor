<script lang="ts">
  // Vista principal del chat de orquestación por proyecto.
  import ContextoChat from './ContextoChat.svelte';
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
    irPestana,
    nav,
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
  import { gitHead } from '$lib/servicios/vistaFases';
  import ListaMensajes from './ListaMensajes.svelte';
  import CabeceraPanel from '$lib/ui/CabeceraPanel.svelte';
  import CompositorChat from './CompositorChat.svelte';
  import AvanceObjetivo from './AvanceObjetivo.svelte';
  import MensajesEnCola from './MensajesEnCola.svelte';
  import TarjetaAprobacion from '$lib/shell/TarjetaAprobacion.svelte';
  import { tareasVisibles } from '$lib/estado';

  const proyecto = $derived(
    proyectos.lista.find((p) => p.id === chats.activoProyectoId) ?? proyectos.lista[0] ?? null,
  );

  const conversacion = $derived(
    proyecto ? (chats.porProyecto[proyecto.id] ?? null) : null,
  );
  const tareaActual = $derived(tareasVisibles().find((t) => t.id === nav.tarea));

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
    editandoContexto = false;
  });

  $effect(() => {
    const repoLimpio = repo.trim();
    if (!repoLimpio || baseCommit.trim()) return;
    let cancelado = false;
    void gitHead(repoLimpio)
      .then((sha) => {
        const limpio = (sha ?? '').trim();
        if (!cancelado && limpio && !baseCommit.trim() && repo.trim() === repoLimpio) {
          baseCommit = limpio;
          if (proyecto) {
            guardarContextoLocal(proyecto.id, {
              repo: repoLimpio,
              base_commit: limpio,
              archivos_codigo: archivosCodigo,
              archivos_pruebas: archivosPruebas,
              carpeta_docs: carpetaDocs,
              test_command: testCommand,
            });
          }
        }
      })
      .catch(() => {
        // Si git_head falla, se deja base_commit vacío sin mostrar error ruidoso.
      });
    return () => {
      cancelado = true;
    };
  });

  const archivosCodigo = $derived(parsearListaRutas(archivosCodigoTexto));
  const archivosPruebas = $derived(parsearListaRutas(archivosPruebasTexto));

  const contextoActual = $derived({
    proyecto_id: proyecto?.trabajo_id ?? proyecto?.id ?? '',
    repo,
    base_commit: baseCommit,
    archivos_codigo: archivosCodigo,
    archivos_pruebas: archivosPruebas,
    carpeta_docs: carpetaDocs,
    test_command: testCommand,
    objetivo_id: nav.tarea ?? conversacion?.objetivoActivoId ?? undefined,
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
    if (!proyecto || enviando) return false;
    const esControl = esMensajeControl(texto);
    const val = esControl ? validacionBase : validacionConstruir;
    if (!val.ok) {
      editandoContexto = true;
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: val.mensaje,
      });
      return false;
    }

    enviando = true;
    agregarMensajeChat(proyecto.id, { rol: 'usuario', texto, objetivoId: nav.tarea });
    chats.borradores[proyecto.id] = '';

    try {
      const res = await servicioChatCastor.enviar(texto, val.contexto);
      const objetivoDestino = res.objetivo_id ?? nav.tarea ?? conversacion?.objetivoActivoId ?? null;
      const accionCritica = requiereConfirmacionAccion(res.intencion) ? res.intencion : null;

      agregarMensajeChat(proyecto.id, {
        rol: 'asistente',
        texto: res.respuesta || 'Respuesta recibida de Quimera.',
        intencion: res.intencion,
        plan: esRespuestaConPlan(res) ? res.plan : null,
        objetivoId: objetivoDestino,
        accionPendiente: accionCritica && objetivoDestino
          ? { intencion: accionCritica, objetivoId: objetivoDestino, estado: 'pendiente' }
          : null,
      });
      refrescarAvance += 1;
      return true;
    } catch (err) {
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: `No se pudo completar la consulta: ${err instanceof Error ? err.message : String(err)}`,
      });
      return false;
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
    if (intencion === 'continuar') { irPestana('fases'); return; }
    try {
      await servicioObjetivos.cancelar(objetivoId);
      actualizarMensajeChat(proyecto.id, mensajeId, {
        accionPendiente: { intencion, objetivoId, estado: 'confirmada' },
      });
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: `Objetivo ${objetivoId.slice(0, 8)} cancelado en el orquestador.`,
      });
      refrescarAvance += 1;
    } catch (err) {
      agregarMensajeChat(proyecto.id, {
        rol: 'sistema',
        texto: `No se pudo cancelar el objetivo: ${err instanceof Error ? err.message : String(err)}`,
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
    <button type="button" class="ver-proyecto" onclick={() => abrirEnLienzo(proyecto.id)}>Ver proyecto</button>
    <ContextoChat bind:abierto={editandoContexto} bind:repo bind:baseCommit bind:archivosCodigoTexto bind:archivosPruebasTexto bind:carpetaDocs bind:testCommand {validacionConstruir} {guardarContexto} />

    <section class="blq chat-panel" aria-label="Conversación del proyecto {proyecto.nombre}">
      <CabeceraPanel titulo="Conversación" detalle={proyecto.nombre} icono="chat" />
      <ListaMensajes
        mensajes={nav.tarea ? (conversacion?.mensajes ?? []).filter((m) => m.objetivoId === nav.tarea || m.planObjetivoCreadoId === nav.tarea) : conversacion?.mensajes ?? []}
        {enviando}
        onEnviarPlan={manejarEnviarPlan}
        onConfirmarAccion={manejarConfirmarAccion}
        onDescartarAccion={manejarDescartarAccion}
      />

      {#if tareaActual?.estado === 'necesita' && tareaActual.objetivo.tareas.some((f) => f.estado === 'esperando_aprobacion' || (f.estado === 'pendiente' && f.revision_manual && f.intentos === 0))}<TarjetaAprobacion objetivo={tareaActual.objetivo} />{/if}

      <MensajesEnCola objetivoId={nav.tarea ?? conversacion?.objetivoActivoId ?? null} />
      <CompositorChat
        borrador={proyecto ? chats.borradores[proyecto.id] ?? '' : ''}

        {enviando}
        mostrarSugerencias={(conversacion?.mensajes.length ?? 0) === 0}
        onEnviar={manejarEnvioMensaje}
      />
    </section>

    <AvanceObjetivo
      trabajoId={proyecto.trabajo_id ?? proyecto.id}
      objetivoActivoId={nav.tarea ?? conversacion?.objetivoActivoId ?? null}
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
  .ver-proyecto { align-self: flex-end; font-size: 0.75rem; color: var(--txt3); padding: 2px 6px; }
  .ver-proyecto:hover { color: var(--txt); }
  .chat-panel {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 0 16px 16px;
    border: 1px solid var(--linea2);
    border-radius: 14px;
    background: var(--panel);
    box-shadow: var(--sombra-tarjeta);
    min-height: 360px;
    flex-shrink: 0;
  }
  /* El panel crece con su contenido; solo la lista de mensajes se desplaza. */
  .chat-panel > :global(*) { flex-shrink: 0; }
  .chat-panel > :global(.lista-mensajes) { flex: 1 0 auto; max-height: 46vh; }
  .chat-panel :global(.cabecera-panel) { margin:0 -16px; flex-shrink:0; }
  .sin-proyecto {
    padding: 28px;
  }
</style>
