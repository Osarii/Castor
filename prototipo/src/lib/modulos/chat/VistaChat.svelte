<script lang="ts">
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav } = usarNavegacion();

  // Vista principal del chat de orquestación por proyecto.
  import { interfaz } from '$lib/shell/escritorio.svelte';
  import { tick, untrack } from 'svelte';
  import { asegurarBorrador } from '$lib/estado/chats.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import ContextoChat from './ContextoChat.svelte';
  import { actualizarMensajeChat, agregarMensajeChat, asegurarConversacion, cargarTareas, chats, guardarContextoLocal, obtenerContextoLocal, proyectos } from '$lib/estado';
  import {
    esMensajeControl,
    esRespuestaConPlan,
    parsearListaRutas,
    requiereConfirmacionAccion,
    servicioChatQuimera,
    validarContextoChat,
  } from '$lib/servicios/chatQuimera';
  import { servicioObjetivos, type NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import { gitHead } from '$lib/servicios/vistaFases';
  import ListaMensajes from './ListaMensajes.svelte';
  import CompositorChat from './CompositorChat.svelte';
  import type { MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  let { comentariosPasados }: { comentariosPasados?: MarcaConfirmacion } = $props();

  const proyecto = $derived(
    proyectos.lista.find((p) => p.id === nav.proyecto) ?? null,
  );

  const conversacion = $derived(
    proyecto ? (chats.porProyecto[proyecto.id] ?? null) : null,
  );

  const borradorClave = untrack(() => asegurarBorrador(nav.proyecto ?? '', nav.tarea));
  $effect(() => {
    const ajuste = interfaz.ajuste;
    if (!ajuste || nav.tarea !== ajuste.tarea || nav.pestana !== 'chat') return;
    untrack(() => {
      interfaz.ajuste = undefined;
      if (!chats.borradores[borradorClave].trim()) chats.borradores[borradorClave] = `En la fase ${ajuste.fase}, ajusta `;
      void tick().then(() => {
        const campo = document.querySelector<HTMLTextAreaElement>('#seccion-activa textarea');
        campo?.focus();
        campo?.setSelectionRange(campo.value.length, campo.value.length);
      });
    });
  });
  let repo = $state('');
  let baseCommit = $state('');
  let archivosCodigoTexto = $state('');
  let archivosPruebasTexto = $state('');
  let carpetaDocs = $state('');
  let testCommand = $state('');
  let editandoContexto = $state(false);
  let enviando = $state(false);
  let borradorPlan = $state<{ titulo: string; pedido: string }>();

  $effect(() => {
    if (!proyecto) return;
    untrack(() => { asegurarConversacion(proyecto.id); });
    const ctx = untrack(() => obtenerContextoLocal(proyecto.id));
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
    const proyectoId = proyecto.id;
    const tareaId = nav.tarea;
    const esControl = esMensajeControl(texto);
    if (!esControl) {
      borradorPlan = { titulo: texto.trim().slice(0, 200), pedido: texto };
      return true;
    }
    const val = validacionBase;
    if (!val.ok) {
      editandoContexto = true;
      agregarMensajeChat(proyectoId, {
        objetivoId: tareaId,
        rol: 'sistema',
        texto: val.mensaje,
      });
      return false;
    }

    const objetivoActivo = conversacion?.objetivoActivoId;
    enviando = true;
    agregarMensajeChat(proyectoId, { rol: 'usuario', texto, objetivoId: tareaId });

    try {
      const res = await servicioChatQuimera.enviar(texto, val.contexto);
      const objetivoDestino = res.objetivo_id ?? tareaId ?? objetivoActivo ?? null;
      const accionCritica = requiereConfirmacionAccion(res.intencion) ? res.intencion : null;

      agregarMensajeChat(proyectoId, {
        rol: 'asistente',
        texto: res.respuesta || 'Respuesta recibida de Quimera.',
        intencion: res.intencion,
        plan: esRespuestaConPlan(res) ? res.plan : null,
        objetivoId: objetivoDestino,
        accionPendiente: accionCritica && objetivoDestino
          ? { intencion: accionCritica, objetivoId: objetivoDestino, estado: 'pendiente' }
          : null,
      });
      return true;
    } catch (err) {
      agregarMensajeChat(proyectoId, {
        rol: 'sistema',
        objetivoId: tareaId,
        texto: `No se pudo completar la consulta: ${err instanceof Error ? err.message : String(err)}`,
      });
      return false;
    } finally {
      enviando = false;
    }
  }

  async function manejarEnviarPlan(mensajeId: string, planEditado: NuevoObjetivoInput) {
    if (!proyecto) return;
    const original = conversacion?.mensajes.find(m => m.id === mensajeId);
    borradorPlan = { titulo: planEditado.titulo, pedido: original?.plan?.titulo ?? planEditado.titulo };
  }

  async function manejarConfirmarAccion(mensajeId: string, objetivoId: string, intencion: 'cancelar' | 'continuar') {
    if (!proyecto) return;
    const proyectoId = proyecto.id;
    try {
      if (intencion === 'continuar') {
        await servicioObjetivos.continuar(objetivoId, true);
        await cargarTareas(true);
      } else await servicioObjetivos.cancelar(objetivoId);
      actualizarMensajeChat(proyectoId, mensajeId, {
        accionPendiente: { intencion, objetivoId, estado: 'confirmada' },
      });
      agregarMensajeChat(proyectoId, {
        rol: 'sistema',
        objetivoId,
        texto: intencion === 'continuar' ? 'Proyecto reanudado.' : 'Objetivo cancelado.',
      });
    } catch (err) {
      agregarMensajeChat(proyectoId, {
        rol: 'sistema',
        objetivoId,
        texto: `No se pudo ${intencion === 'continuar' ? 'reanudar' : 'cancelar'} el objetivo. ${err instanceof Error ? err.message : String(err)}`,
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

<section class="chat-tablero">
  {#if !proyecto}
    <section class="tarjeta sin-proyecto">
      <h1>Chats de orquestación</h1>
      <p class="sub">No hay proyectos cargados todavía. Crea o abre un proyecto para iniciar su chat.</p>
    </section>
  {:else}
    <ContextoChat bind:abierto={editandoContexto} bind:repo bind:baseCommit bind:archivosCodigoTexto bind:archivosPruebasTexto bind:carpetaDocs bind:testCommand {validacionConstruir} {guardarContexto} />


    <section class="chat-panel" aria-label="Conversación del proyecto {proyecto.nombre}">
      <ListaMensajes
        mensajes={nav.tarea ? (conversacion?.mensajes ?? []).filter((m) => m.objetivoId === nav.tarea || m.planObjetivoCreadoId === nav.tarea) : conversacion?.mensajes ?? []}
        {enviando}
        onEnviarPlan={manejarEnviarPlan}
        onConfirmarAccion={manejarConfirmarAccion}
        onDescartarAccion={manejarDescartarAccion}
      />

      <CompositorChat
        bind:borrador={chats.borradores[borradorClave]}
        {comentariosPasados}
        {enviando}
        objetivoId={nav.tarea ?? conversacion?.objetivoActivoId ?? null}
        onEnviar={manejarEnvioMensaje}
      />
    </section>
  {/if}
</section>

{#if borradorPlan && proyecto}
  <NuevaTarea abierto proyectoInicial={proyecto.id} tituloInicial={borradorPlan.titulo}
    criterioInicial={borradorPlan.pedido} alCerrar={() => (borradorPlan = undefined)} />
{/if}

<style>
  .chat-tablero { height:100%; min-height:0; display:flex; flex-direction:column; gap:8px; padding:6px 14px 0; }
  .chat-tablero > :global(.contexto-panel) { flex:none; max-height:40%; overflow:auto; }
  .chat-panel { display:flex; flex:1; flex-direction:column; gap:8px; min-height:0; width:min(100%, 52rem); margin-inline:auto; }
  .sin-proyecto { padding:28px; }
</style>
