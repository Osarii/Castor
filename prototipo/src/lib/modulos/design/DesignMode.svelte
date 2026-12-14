<script lang="ts">
  import InspectorDiseno from './InspectorDiseno.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { abrirChat, nav } = usarNavegacion();
  import "./design-mode.css";
  import BrowserHub from "./BrowserHub.svelte";
  import Pestanas from "../internet/Pestanas.svelte";
  import Icono from "$lib/ui/Icono.svelte";
  import CargaEscritorio from "$lib/ui/CargaEscritorio.svelte";
  import { servidoresVista } from "./servidoresVista.svelte";
  import { createPreviewOwner } from "./previewOwner";
  import { previewVisibility } from "./previewVisibility.svelte";
  import { exportPreview } from "./exportPreview";
  import { getContext, onMount, untrack } from "svelte";
  import { open as abrirDialogo } from "@tauri-apps/plugin-dialog";
  import { relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { alCompletarAgente } from './eventosAgente';
  import DynamicPreview from "./DynamicPreview.svelte";
  import ScreenshotEditor from "./ScreenshotEditor.svelte";
  import LandingNotice from "./LandingNotice.svelte";
  import { isDirectoryListing, landingUrl } from "./landing";
  import { proyectos } from "$lib/estado/proyectos.svelte";
  import { chats, agregarMensajeChat } from "$lib/estado/chats.svelte";
  import { servicioChatQuimera } from "$lib/servicios/chatQuimera";
  import { command, type Snapshot, type Element, type Annotation, type Candidate, type Capture, type Drawing, type Operation } from "./service";
  import { publicarSesionDiseno } from "$lib/servicios/capturaFase";
  import { abrirTerminalHumana } from "$lib/modulos/terminal/servicio";
  import { comandoProyecto, direccionPredeterminada, direccionProyecto, estadoVistaPrevia, nombreArchivoCorto } from "./vistaPreviaModelo";
  import type { Informe } from '../importacion/importacionModelo';
  let project = $state(""),
    repo = $state(""),
    url = $state(direccionPredeterminada),
    enabled = $state(false);
  let page = $state<Snapshot | null>(null),
    selected = $state<Element | null>(null),
    annotations = $state<Annotation[]>([]),
    candidates = $state<Candidate[]>([]);
  $effect(() => publicarSesionDiseno(project, page, url));
  let comment = $state(""),
    error = $state(""),
    busy = $state(false),
    ready = $state(false),
    editing = $state<string | null>(null);
  let exportMessage = $state("");
  let visualPending = $state(false);
  let previewInteracting = $state(false);
  let incluirDetallesPagina = $state(true);
  const blocked = $derived(busy || previewInteracting);
  let focusBrowser = $state(false), home = $state(true); let explorerVisible = $state(true), inspectorVisible = $state(true);
  let viewport = $state("1000x700");
  let files = $state<{ path: string; bytes: number }[]>([]),
    fileText = $state(""),
    filePath = $state(""),
    explorerTab = $state("files");
  let excludedAnnotations = $state<string[]>([]),
    excludedCaptures = $state<string[]>([]);
  let browserTabs = $state<
    { id: string; title: string; url: string; active: boolean }[]
  >([]);
  let selectorText = $state("");
  let drawPage = $state<Snapshot | null>(null);
  let tab = $state("visual"),
    draw = $state(false),
    styles = $state<unknown>(null),
    captures = $state<Capture[]>([]),
    operations = $state<Operation[]>([]),
    confirmRun = $state(false),
    agent = $state<Record<string, unknown>>({ status: "idle" }),
    serverStarted = $state(false);
  let landingPath = $state("");
  let staticProject = $state(false), comandoDetectado = $state(""), comandoBackend = $state("");
  let serverMessage = $state("");
  let serverOutput = $state("");
  let serverUrl = $state("");
  let informe = $state<Informe>(), consultandoInforme = $state(false);
  const devCommand = $derived(comandoProyecto(informe?.ejecucion ?? "", comandoDetectado));
  const esperada = $derived.by(() => {
    const direccion = direccionProyecto(informe?.ejecucion ?? "", informe?.stack ?? [], devCommand);
    return landingPath && direccion === direccionPredeterminada ? landingUrl(direccion, landingPath) : direccion;
  });
  let consultado = $state(false), conectando = $state(false);
  let abrirImportado = $state(false);
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  const estadoPreview = $derived(estadoVistaPrevia(ready, !!page, abrirImportado || conectando || (ready && !consultado)));
  let directoryListing = $derived(page ? isDirectoryListing(page) : false);
  $effect(() => {
    const id = project;
    const direccion = page?.url ?? (serverStarted ? esperada : '');
    if (id && direccion) servidoresVista[id] = direccion;
  });

  let history = $state<string[]>([]),
    index = $state(-1);
  let source = $derived(proyectos.lista.find((p) => p.id === project));
  $effect(() => {
    const id = nav.proyecto;
    if (!id) return;
    untrack(() => {
      if (id === project) return;
      project = id;
      const contexto = chats.contextos[id];
      const importacion = contexto?.importacion;
      repo = importacion?.repo || proyectos.lista.find(p => p.id === id)?.repo || contexto?.repo || '';
      resetView();
      abrirImportado = !!importacion;
    });
  });
  $effect(() => {
    if (!abrirImportado || busy || !visible() || nav.pestana !== 'diseno') return;
    abrirImportado = false;
    untrack(() => void run(() => conectarProyecto()));
  });
  $effect(() => {
    const destino = nav.urlDiseno;
    if (!destino || busy || !visible() || nav.pestana !== 'diseno' || !project) return;
    nav.urlDiseno = null;
    untrack(() => void run(async () => {
      url = destino;
      if (!ready && !await open(false, true)) return;
      await navigate(destino);
    }));
  });
  $effect(() => {
    const carpeta = repo;
    const importado = chats.contextos[project]?.importacion;
    const leer = !!importado && importado.repo === carpeta && importado.estado !== 'analizando';
    informe = undefined;
    consultandoInforme = leer;
    if (!leer) return;
    let vigente = true;
    void import('../importacion/estadoImportacion.svelte').then(m => m.leerInforme(carpeta)).then(analisis => {
      if (vigente) informe = analisis?.informe;
    }).catch(() => {}).finally(() => { if (vigente) consultandoInforme = false; });
    return () => { vigente = false; };
  });
  let direccionAnterior = direccionPredeterminada;
  $effect(() => {
    const direccion = esperada;
    untrack(() => {
      if (ready && !page && !staticProject) {
        if (url === direccionAnterior) url = direccion;
        consultado = false;
      }
      direccionAnterior = direccion;
    });
  });
  async function run(task: () => Promise<unknown>, rethrow = false) {
    if (busy && rethrow)
      throw new Error("Espera a que termine la acción actual.");
    if (busy) return;
    const id = project, carpeta = repo;
    busy = true;
    error = "";
    try {
      await task();
    } catch (e) {
      if (project === id && repo === carpeta) error = String(e);
      if (rethrow) throw e;
    } finally {
      busy = false;
    }
  }
  const preview = createPreviewOwner(command);
  let expired = $state(false);
  let resumeUrl: string | null = null;
  function suspendPreview() {
    resumeUrl = page?.url ?? resumeUrl;
    page = selected = null; browserTabs = []; expired = true; preview.release();
  }
  previewVisibility(() => ready && !busy, suspendPreview, () => {
    if (page || expired) void run(async () => { const target = resumeUrl ?? page?.url; if (!await open(true)) return; expired = false; if (!page && target) await navigate(target); resumeUrl = null; });
  });
  function resetView() {
    preview.release();
    expired = false;
    resumeUrl = null;
    ready = false;
    abrirImportado = false;
    consultado = conectando = false;
    home = true;
    exportMessage = "";
    enabled = false;
    landingPath = "";
    staticProject = false; comandoDetectado = ""; comandoBackend = "";
    serverMessage = "";
    serverOutput = "";
    serverUrl = "";
    styles = null;
    candidates = [];
    history = [];
    index = -1;
    editing = null;
    comment = "";
    page = null;
    selected = null;
    annotations = [];
    captures = [];
    operations = [];
    files = [];
    browserTabs = [];
    serverStarted = false;
    agent = { status: "idle" };
    filePath = "";
    fileText = "";
    error = "";
    excludedAnnotations = [];
    excludedCaptures = [];
  }
  function selectElement(element: Element, css: unknown) {
    selected = element;
    styles = css;
    candidates = [];
    selectorText = element.selector;
    // Picking ends as soon as an element is chosen. Keep the selection pinned
    // so the user can edit it without another pointer move replacing it.
    enabled = false;
    tab = "visual";
    inspectorVisible = true;
    focusBrowser = false;
    if (page) page.elements = [...page.elements.filter(old => old.node !== element.node), element];
  }
  async function open(resuming = false, omitirAutoNavegacion = false) {
    const id = project, carpeta = repo;
    const loaded = await preview.open(id, carpeta, "cdp");
    if (!loaded || project !== id || repo !== carpeta) return false;
    const { restored } = loaded;
    if (resuming && page && restored.page?.session_id === page.session_id) return true;
    ({ annotations, captures, operations, files } = loaded);
    fileText = "";
    filePath = "";
    ready = true; expired = false; if (!resuming) resumeUrl = null;
    page = restored.page ?? null;
    home = !page;
    serverStarted = restored.server_running ?? false;
    landingPath = restored.landing_path ?? "";
    staticProject = !!restored.static_url;
    comandoDetectado = restored.dev_command ?? "";
    comandoBackend = restored.dev_backend ?? "";
    consultado = staticProject;
    if (restored.static_url) url = restored.static_url;
    else if (!resuming) url = esperada;
    agent = restored.agent ?? { status: "idle" };
    if (page) {
      url = page.url;
      viewport = `${page.width}x${page.height}`;
      const tabs = await command<typeof browserTabs>(id, "tabs");
      if (project !== id || repo !== carpeta) return false;
      browserTabs = tabs;
    }
    selected = null;
    history = [];
    index = -1;
    if (!page && restored.static_url && !omitirAutoNavegacion) await navigate(restored.static_url);
    return true;
  }
  async function conectarProyecto() {
    conectando = true;
    try { await open(); }
    finally { conectando = false; }
  }
  async function elegirRepositorio() {
    try {
      const elegido = await abrirDialogo({ directory: true, multiple: false, title: "Elige la carpeta del repositorio" });
      if (typeof elegido === "string") {
        resetView();
        repo = elegido;
      }
    } catch (e) { error = String(e); }
  }
  async function crearPaginaInicial() {
    await command(project, "starter_page");
    await open();
  }
  async function iniciarServidor() {
    const result = await command<{ started: boolean; url?: string | null; output?: string }>(project, "server_start");
    serverStarted = result.started;
    if (result.url) {
      serverUrl = result.url;
      serverMessage = "Vista previa lista.";
      serverOutput = "";
      await navigate(result.url);
    } else {
      serverMessage = "Servidor iniciado, pero no se detectó su dirección. Revisa la salida y abre la URL local desde la barra.";
      serverOutput = result.output ?? "";
    }
  }
  async function navigate(target = url, position?: number) {
    if (expired) {
      const previous = url;
      if (!await open()) return;
      expired = false;
      if (staticProject && target === previous) target = url;
    }
    const id = project, carpeta = repo;
    const next = await command<Snapshot>(id, "navigate", {
      url: target,
      width: 1000,
    });
    if (project !== id || repo !== carpeta || nav.pestana !== 'diseno') return;
    page = next;
    home = false;
    filePath = "";
    url = next.url;
    selected = null;
    candidates = [];
    const tabs = await command<typeof browserTabs>(id, "tabs");
    if (project !== id || repo !== carpeta) return;
    browserTabs = tabs;
    if (position !== undefined) index = position;
    else {
      history = [...history.slice(0, index + 1), url];
      index = history.length - 1;
    }
  }

  sondearVisible(async () => {
    const id = project, direccion = esperada;
    if (busy || filePath) return;
    const responde = await command<boolean>(id, 'preview_probe', { url: direccion }).catch(() => false);
    if (nav.pestana !== 'diseno' || project !== id || esperada !== direccion || consultandoInforme || !ready || expired || busy || page || filePath) return;
    consultado = true;
    if (!responde) return;
    conectando = true;
    try { await run(() => navigate(direccion)); }
    finally { conectando = false; }
  }, 2500, () => nav.pestana === 'diseno' && ready && !consultandoInforme && !expired && !staticProject && !page && !filePath);

  async function abrirTerminal(evento: Event) {
    try { await abrirTerminalHumana(evento, { repo, proyectoId: project, comando: devCommand }); }
    catch (e) { error = String(e); }
  }
  async function save() {
    if (editing) await command(project, "update", { id: editing, comment });
    else {
      if (!selected || !page) return;
      await command(project, "annotate", {
        node: selected.node,
        session_id: page.session_id,
        comment,
      });
    }
    annotations = await command(project, "annotations");
    comment = "";
    editing = null;
  }
  async function locate() {
    if (selected && page)
      candidates = await command(project, "locate", {
        node: selected.node,
        session_id: page.session_id,
      });
  }
  async function send() {
    const tareaDestino = nav.tarea, context = chats.contextos[project];
    if (!context)
      throw new Error(
        "Configura el repositorio, el commit base y los archivos de código y pruebas en el chat del proyecto.",
      );
    const prepared = await command<{ objective: string }>(
      project,
      "prepare_context",
      {
        annotation_ids: annotations
          .filter((a) => !excludedAnnotations.includes(a.id))
          .map((a) => a.id),
        capture_ids: captures
          .filter((c) => !excludedCaptures.includes(c.id))
          .map((c) => c.id),
      },
    );
    const message = incluirDetallesPagina ? prepared.objective : [...annotations.filter((a) => !excludedAnnotations.includes(a.id)).map((a) => a.comment), ...captures.filter((c) => !excludedCaptures.includes(c.id)).map((c) => c.comment)].filter(Boolean).join("\n\n");
    if (!message) throw new Error("Agrega una nota o incluye los detalles de la página antes de enviar.");
    const response = await servicioChatQuimera.enviar(message, {
      ...context,
      repo,
      proyecto_id: source?.trabajo_id ?? project,
      objetivo_id: tareaDestino ?? undefined,
    });
    agregarMensajeChat(project, { rol: "usuario", texto: message, objetivoId: tareaDestino });
    agregarMensajeChat(project, {
      rol: "asistente",
      texto: response.respuesta,
      intencion: response.intencion,
      plan: response.plan,
      objetivoId: response.objetivo_id ?? tareaDestino,
    });
    if (nav.proyecto === project && nav.tarea === tareaDestino) abrirChat();
  }
  async function browserAction(
    action: string,
    data: Record<string, unknown> = {},
  ) {
    if (expired) return navigate(url);
    home = false;
    page = await command<Snapshot>(project, action, data);
    url = page.url;
    viewport = `${page.width}x${page.height}`;
    selected = null;
    browserTabs = await command(project, "tabs");
  }
  async function refreshData() {
    annotations = await command(project, "annotations");
    captures = await command(project, "captures");
    operations = await command(project, "operations");
  }
  async function refresh() {
    if (expired) return navigate(url);
    page = await command<Snapshot>(project, "refresh");
    selected = null;
  }
  async function executeAgent() {
    const context = chats.contextos[project];
    if (!context?.test_command)
      throw new Error(
        "Configura el repositorio, commit base, archivos y comando de pruebas en el chat antes de ejecutar.",
      );
    const prepared = await command<{ objective: string }>(
      project,
      "prepare_context",
      {
        annotation_ids: annotations
          .filter((a) => !excludedAnnotations.includes(a.id))
          .map((a) => a.id),
        capture_ids: captures
          .filter((c) => !excludedCaptures.includes(c.id))
          .map((c) => c.id),
      },
    );
    const files = [
      ...new Set([...context.archivos_codigo, ...context.archivos_pruebas]),
    ];
    const manifest = {
      schema: "orchestor.mission/v1",
      name: "Quimera Design Mode",
      project: {
        id: source?.trabajo_id ?? project,
        repo,
        base_commit: context.base_commit,
        test_command: context.test_command,
      },
      objective: prepared.objective,
      assignments: [{ id: "design-edit", agent: "codex", write_scope: files }],
      authorized_files: files,
      budget: {
        max_provider_invocations: 3,
        max_repairs: 0,
        timeout_per_invocation_ms: 120000,
      },
    };
    let beforeCaptureId: string | undefined;
    if (page) {
      await refresh();
      const before = await command<Capture>(project, "capture_save", {
        session_id: page!.session_id,
        drawings: [],
        comment: "Antes de la ejecución de Fiber",
      });
      beforeCaptureId = before.id;
    }
    agent = await command(project, "agent_start", {
      manifest,
      annotation_ids: annotations
        .filter((a) => !excludedAnnotations.includes(a.id))
        .map((a) => a.id),
      confirmed: true,
      before_capture_id: beforeCaptureId,
    });
    confirmRun = false;
    await refreshData();
  }
  let completionPending = $state(false);
  onMount(() => {
    const detener = alCompletarAgente(id => { if (id === project) completionPending = true; });
    return () => { preview.dispose(); detener(); };
  });
  let polling = false;
  $effect(() => {
    if (!previewInteracting) return;
    const raiz = document.documentElement;
    raiz.dataset.vistaPreviaInteractiva = '';
    return () => { delete raiz.dataset.vistaPreviaInteractiva; };
  });
  sondearVisible(async () => {
    if (
      nav.pestana !== "diseno" ||
      !ready ||
      busy ||
      !page ||
      home ||
      draw ||
      polling ||
      previewInteracting ||
      visualPending ||
      enabled ||
      selected
    )
      return;
    polling = true;
    const requestedProject = project,
      requestedGeneration = page.session_id;
    await command<Snapshot | { preview_closed: true } | null>(project, "poll")
      .then((next) => {
        if (project !== requestedProject || page?.session_id !== requestedGeneration) return;
        if (next && "preview_closed" in next) { suspendPreview(); return; }
        if (next) {
          page = next;
          url = next.url;
          // Polling refreshes the screenshot and element list. Preserve the
          // selected inspector target across those refreshes when its node is
          // still present; otherwise clear the stale selection.
          if (selected) {
            const refreshed = page.elements.find(e => e.node === selected!.node);
            if (refreshed) selected = refreshed;
            else selected = null;
          }
        }
      })
      .catch((e) => (error = String(e)))
      .finally(() => (polling = false));
  }, 1500, () => nav.pestana === "diseno" && ready && !!page && !home && !draw && !enabled && !previewInteracting && !selected, false);
  sondearVisible(async () => {
    if (!ready || busy || previewInteracting || !serverStarted) return;
    const current = project;
    await command<{ running: boolean; url?: string | null; output?: string }>(project, "server_status")
      .then((status) => {
        if (project !== current) return;
        serverStarted = status.running;
        if (status.url && status.running && !page && status.url !== serverUrl) {
          serverUrl = status.url;
          serverMessage = "Vista previa lista.";
          serverOutput = "";
          void run(() => navigate(status.url!));
        }
        if (!status.url && status.output) serverOutput = status.output;
        if (!status.running && !page) {
          serverMessage = "El servidor se detuvo antes de cargar la página. Revisa la salida para ver el error.";
          serverOutput = status.output ?? "";
        }
      })
      .catch(() => {});
  }, 5000, () => ready && serverStarted, false);
  sondearVisible(async () => {
    if (previewInteracting) return;
    if (completionPending && ready && !busy) {
      completionPending = false;
      await run(async () => {
        agent = await command(project, "agent_status");
        await refreshData();
        await refresh();
        const operationId = String(agent.operation_id || "");
        const previous = operations.find((o) => o.id === operationId)
          ?.verification as Record<string, unknown> | null;
        if (page && operationId && !previous?.after_capture_id) {
          const after = await command<Capture>(project, "capture_save", {
            session_id: page.session_id,
            drawings: [],
            comment: "Después de la ejecución de Fiber",
          });
          await command(project, "operation_capture_after", {
            id: operationId,
            capture_id: after.id,
          });
          await refreshData();
        }
      });
      return;
    }
    if (ready && !busy && agent.status === "running")
      await command<Record<string, unknown>>(project, "agent_status")
        .then((value) => {
          if (agent.status === "running" && value.status !== "running")
            completionPending = true;
          agent = value;
        })
        .catch((e) => (error = String(e)));
  }, 1500, () => ready && (completionPending || agent.status === "running"), false);
  async function abrirEnNavegadorExterno() {
    if (!staticProject && devCommand && !serverStarted) {
      await iniciarServidor();
    }
    const destino = (serverUrl || url || "").trim();
    if (!/^https?:\/\/(127\.0\.0\.1|localhost)(:\d+)?(\/|$)/i.test(destino)) {
      error = "No hay una dirección local disponible todavía. Inicia la vista previa primero.";
      return;
    }
    try {
      await (await import("@tauri-apps/plugin-opener")).openUrl(destino);
    } catch {
      window.open(destino, "_blank", "noopener,noreferrer");
    }
  }
</script>
<svelte:window
  onkeydowncapture={(e) => {
    if (e.key === "Escape" && draw) {
      e.preventDefault();
      draw = false;
    } else if (e.key === "Escape" && (enabled || selected || editing)) {
      e.preventDefault();
      selected = null;
      enabled = false;
      editing = null;
    }
  }}
/>
<section
  class="design-workspace vista-escritorio"
  class:focus-browser={focusBrowser}
  aria-busy={busy}
>
  <details use:plegable class="project-setup" open={!ready}>
    <summary
      ><span class="project-mark"
        >{(source?.nombre ?? "P").slice(0, 1).toUpperCase()}</span
      ><span>{source?.nombre ?? "Elegir un proyecto"}</span><span class="setup-caption"
        >{ready ? "Cambiar configuración" : "Configurar"}</span
      ><span class="workspace-status" role="status"
        ><span class="status-dot" class:connected={!!page} class:loading={busy}
        ></span>{busy ? "Cargando…" : page ? "Vista activa" : "Sin conectar"}</span
      ></summary
    >
    <div class="project-bar">
      <label
        >Proyecto<select
          disabled={blocked}
          bind:value={project}
          onchange={(event) => {
            const id = event.currentTarget.value;
            resetView();
            repo =
              proyectos.lista.find((p) => p.id === id)?.repo ??
              chats.contextos[id]?.repo ??
              "";
          }}
          ><option value="">Seleccionar proyecto</option
          >{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option
            >{/each}</select
        ></label
      >
      <label class="grow"
        >Repositorio local<input
          disabled={blocked}
          bind:value={repo}
          placeholder="Ruta del repositorio Git"
          oninput={() => (ready = false)}
        /></label
      >
      <button class="control-vista" disabled={blocked} onclick={() => void elegirRepositorio()}>Elegir carpeta</button>
      <button use:relleno class="control-vista primaria-vista" disabled={!project || !repo || blocked} onclick={() => run(conectarProyecto)}
        >Abrir proyecto</button
      >
    </div>
  </details>
  {#if ready && (staticProject || serverStarted || serverMessage || serverOutput || (!page && (devCommand || !landingPath)))}<div class="project-bar server-controls">
      {#if staticProject}<small>Página estática servida desde la carpeta del proyecto.</small>
      {:else if !serverStarted && !page && devCommand}<small>Inicia la vista previa del proyecto con <code>{devCommand}</code>.</small>
      {:else if !serverStarted && !page && !landingPath}<small>El repositorio todavía no tiene una página de inicio. Crea una página inicial para usar la vista previa.</small>{/if}
      {#if !staticProject && devCommand && !serverStarted}<button use:relleno class="control-vista primaria-vista" disabled={blocked} onclick={() => run(iniciarServidor)}>Iniciar vista previa</button>{/if}
      {#if serverStarted || staticProject || devCommand}<button class="control-vista" disabled={blocked} onclick={() => run(abrirEnNavegadorExterno)}>Abrir en navegador</button>{/if}
      {#if !staticProject && !devCommand && !landingPath}<button class="control-vista" disabled={blocked} onclick={() => run(crearPaginaInicial)}>Crear página inicial</button>{/if}
      {#if serverStarted}<button
        class="control-vista"
        disabled={blocked || !serverStarted}
        onclick={() =>
          run(async () => {
            await command(project, "server_stop");
            serverStarted = false;
            serverMessage = "Servidor detenido.";
            serverOutput = "";
            serverUrl = "";
          })}>Detener servidor</button
      >{/if}
      {#if serverMessage}<small class="server-message" role="status">{serverMessage}</small>{/if}
      {#if serverOutput}<pre class="server-output">{serverOutput}</pre>{/if}
    </div>{/if}
  <div class="browser-frame">
  {#if ready}<Pestanas tabs={browserTabs} ocupado={blocked} limite={5} puedeCrear={!!page} puedeCerrar={browserTabs.length > 1}
    alAbrir={id => void run(() => browserAction("tab_switch", { id }))}
    alCerrar={id => void run(() => browserAction("tab_close", { id }))}
    alCrear={() => void run(() => browserAction("tab_new", { url }))} />{/if}
  <div class="browser-body">
  <div class="toolbar browser-navigation" hidden={!ready}>
    <button
      aria-label="Atrás"
      disabled={blocked || !page}
      onclick={() => run(() => browserAction("history_back"))}><Icono nombre="atras" /></button
    >
    <button
      aria-label="Adelante"
      disabled={blocked || !page}
      onclick={() => run(() => browserAction("history_forward"))}><Icono nombre="sig" /></button
    >
    <button
      aria-label="Recargar"
      disabled={blocked || !page}
      onclick={() => run(() => navigate(url, index))}><Icono nombre="girando" /></button
    >
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void run(() => navigate());
      }}
    >
      <input
        aria-label="Dirección del servidor local"
        bind:value={url}
      /><button disabled={!ready || blocked}>Ir</button>
    </form>
    {#if directoryListing && landingPath}<LandingNotice path={landingPath} disabled={!ready || blocked} open={() => void run(() => navigate(landingUrl(url, landingPath)))} />{/if}
    </div>
    <div class="herramientas-preview" role="group" aria-label="Herramientas de la vista previa">
    <button use:relleno class="control-vista primaria-vista" use:relleno
      disabled={!page}
      aria-pressed={enabled}
      onclick={() => {
        enabled = !enabled;
        if (!enabled) selected = null;
      }}><Icono nombre="cursor" />{enabled ? "Terminar de anotar" : "Anotar"}</button>
    <label
      >Tamaño<select class="control-vista"
        bind:value={viewport}
        disabled={blocked || !page}
        onchange={() =>
          run(async () => {
            const [width, height] = viewport.split("x").map(Number);
            await browserAction("viewport", { width, height });
          })}
        ><option value="390x844">Móvil · 390 × 844</option><option
          value="768x1024">Tableta · 768 × 1024</option
        ><option value="1000x700">Escritorio · 1000 × 700</option><option
          value="1440x900">Amplio · 1440 × 900</option
        ></select
      ></label
    >
    <button class="control-vista"
      disabled={!page || blocked}
      onclick={() => run(async () => {
        exportMessage = await exportPreview(page, null);
      })}><Icono nombre="descargar" />Exportar captura</button
    ><button
      disabled={!page || blocked}
      onclick={() =>
        run(async () => {
          await refresh();
          drawPage = page;
          draw = true;
        })}><Icono nombre="cursor" />Dibujar sobre captura</button
    ><button class="control-vista" disabled={!page || blocked} onclick={() => run(refresh)}
      ><Icono nombre="girando" />Actualizar vista</button
    >
    {#if busy}<button
        onclick={() =>
          command(project, "cancel")
            .then(() => (page = selected = null))
            .catch((e) => (error = String(e)))}>Cancelar</button
      >{/if}
  </div>
  {#if enabled}<p class="selection-hint" role="status">Haz clic en un elemento de la vista para seleccionarlo. Pulsa Esc para salir.</p>{/if}
  {#if exportMessage}<p role="status">{exportMessage}</p>{/if}
  <div class="browser-context">
    <span>{page?.title || "Vista previa"}</span>
    <div>
      <button class="control-vista fantasma" aria-label="Mostrar u ocultar explorador" aria-pressed={explorerVisible && !focusBrowser} onclick={() => { explorerVisible = !explorerVisible; focusBrowser = false; }}><Icono nombre="notas" />Explorador</button><button class="control-vista fantasma" aria-label="Mostrar u ocultar panel inspector" aria-pressed={inspectorVisible && !focusBrowser} onclick={() => { inspectorVisible = !inspectorVisible; focusBrowser = false; }}><Icono nombre="panel" />Inspector</button>
      {#if page}<span class="viewport-size">{page.width} × {page.height}</span
        >{/if}<button
        class="control-vista fantasma"
        disabled={!page}
        aria-pressed={focusBrowser}
        onclick={() => (focusBrowser = !focusBrowser)}
        >{focusBrowser ? "Mostrar paneles" : "Solo navegador"}</button
      >
    </div>
  </div>
  {#if error}<p role="alert" class="error">
      <strong>No se pudo completar la acción.</strong>
      {error}<button
        class="quiet-button"
        onclick={() => (error = "")}
        aria-label="Cerrar mensaje de error">×</button
      >
    </p>{/if}
  <div class="panels">
    <aside class="explorer" hidden={!ready || !explorerVisible || focusBrowser}>
      <nav aria-label="Explorador">
        <button onclick={() => (explorerTab = "files")}>Archivos</button><button
          onclick={() => (explorerTab = "elements")}>Elementos</button
        >
      </nav>
      {#if explorerTab === "files"}{#each files as file (file.path)}<button
            class="archivo-preview" title={file.path} aria-label={file.path}
            onclick={() =>
              run(async () => {
                fileText = await command<string>(project, "read_file", {
                  path: file.path,
                });
                filePath = file.path;
                home = false;
              })}><code>{nombreArchivoCorto(file.path)}</code></button
          >{/each}{:else}<h2>Elementos</h2>
        {#if page}{#each page.elements as element}<button
              class:active={selected?.node === element.node}
              onclick={() => {
                selectElement(element, element.computed);
              }}><code>{element.selector}</code></button
            >{/each}{:else}<p>
            Abre un proyecto y carga su servidor local.
          </p>{/if}
      {/if}
    </aside>
    <main><BrowserHub {project} {ready} {blocked} bind:home hasPage={!!page || !!filePath} name={source?.nombre ?? ""} address={url} {history} onopen={(target) => run(() => navigate(target))}>
      {#snippet sinPagina()}
        <section class="conexion-preview" aria-label="Conexión de la vista previa">
          {#if estadoPreview === 'conectando'}
            <p><CargaEscritorio mensaje="Conectando con la vista previa…" forma="cifra" /> <span aria-hidden="true">Conectando con la vista previa…</span></p>
          {:else if estadoPreview === 'sin-servidor'}
            <h2>La página del proyecto no está corriendo</h2>
            {#if devCommand}
              {#if comandoBackend}
                <p>Inicia el backend desde la carpeta del proyecto.</p>
                <code class="seleccionable">{comandoBackend}</code>
                <p>En otra terminal, inicia la interfaz desde la misma carpeta.</p>
              {:else}
                <p>Inicia el servidor desde la carpeta del proyecto.</p>
              {/if}
              <code class="seleccionable">{devCommand}</code>
            {:else}
              <p>No se pudo identificar el comando para iniciar este proyecto.</p>
            {/if}
            <p>Quimera comprueba <code class="seleccionable">{esperada}</code>. Si el servidor indica otra dirección, escríbela arriba.</p>
            <button use:relleno class="control-vista primaria-vista" use:relleno onclick={abrirTerminal} disabled={blocked || !repo}><EtiquetaRodante>Abrir en Terminal</EtiquetaRodante></button>
          {:else}
            <p>Abre el proyecto para cargar su vista previa.</p>
          {/if}
        </section>
      {/snippet}
      {#snippet children()}
      {#if filePath}<section class="source-view">
          <header>
            <code>{filePath}</code><button
              onclick={() => {
                filePath = "";
                fileText = "";
              }}>Volver a vista previa</button
            >
          </header>
          <pre>{fileText}</pre>
        </section>{:else if page?.screenshot}<DynamicPreview
          {page}
          {project}
          {enabled}
          {selected}
          onselect={selectElement}
          onpage={(p) => {
            page = p;
            url = p.url;
            selected = null;
          }}
          onerror={(e) => (error = e)}
          onactivity={(active) => (previewInteracting = active)}
        />{/if}
      {/snippet}</BrowserHub>
    </main>
    <InspectorDiseno
      {project}
      {ready}
      {inspectorVisible}
      {focusBrowser}
      {blocked}
      bind:tab
      bind:visualPending
      bind:selected
      {page}
      bind:annotations
      {captures}
      {operations}
      bind:excludedAnnotations
      bind:excludedCaptures
      bind:selectorText
      bind:drawPage
      bind:draw
      {styles}
      {candidates}
      bind:comment
      bind:editing
      bind:exportMessage
      bind:error
      bind:enabled
      bind:incluirDetallesPagina
      bind:confirmRun
      {agent}
      {run}
      {refreshData}
      {selectElement}
      {navigate}
      {locate}
      {save}
      {send}
      {executeAgent}
    />
  </div>
  </div>
  </div>
</section>
{#if draw && drawPage}<ScreenshotEditor
    page={drawPage}
    onclose={() => (draw = false)}
    onsave={async (drawings: Drawing[], comment: string) => {
      await command(project, "capture_save", {
        session_id: drawPage!.session_id,
        drawings,
        comment,
      });
      await refreshData();
      tab = "captures";
    }}
  />{/if}
