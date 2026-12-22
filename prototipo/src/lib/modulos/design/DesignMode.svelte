<script lang="ts">
  import InspectorDiseno from './InspectorDiseno.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { abrirChat, nav } = usarNavegacion();
  import "./design-mode.css";
  import BrowserHub from "./BrowserHub.svelte";
  import Pestanas from "../internet/Pestanas.svelte";
  import BarraDiseno from "./BarraDiseno.svelte";
  import CargaEscritorio from "$lib/ui/CargaEscritorio.svelte";
  import { servidoresVista } from "./servidoresVista.svelte";
  import { createPreviewOwner } from "./previewOwner";
  import { previewVisibility } from "./previewVisibility.svelte";
  import { exportPreview } from "./exportPreview";
  import { getContext, onMount, untrack } from "svelte";
  import { open as abrirDialogo } from "@tauri-apps/plugin-dialog";
  import { relleno } from '$lib/ui/movimiento';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { alCompletarAgente } from './eventosAgente';
  import DynamicPreview from "./DynamicPreview.svelte";
  import VistaNativa from "./VistaNativa.svelte";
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
  import { errorAgente, paraGuardar, quedoAplicada, type Edicion, type Muestra } from "./edicionModelo";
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
  let home = $state(true), nativa = $state(false);
  // Arranca con la página sola: los paneles se abren al anotar o desde «Más».
  let explorerVisible = $state(false), inspectorVisible = $state(false), configurando = $state(false), protecciones = $state(false);
  let viewport = $state("ajustar"), hoja = $state({ ancho: 0, alto: 0 });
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
  let tab = $state("anotar"),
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
  let abrirImportado = $state(false), intentado = $state('');
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  const estadoPreview = $derived(estadoVistaPrevia(ready, !!page, abrirImportado || conectando || (serverStarted && !page) || (ready && !consultado)));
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
    // Entrar a Diseño basta para ver la página: abre el proyecto y la inicia una sola vez.
    if (!project || !repo || ready || busy || !visible() || nav.pestana !== 'diseno' || intentado === `${project}\n${repo}`) return;
    abrirImportado = false;
    intentado = `${project}\n${repo}`;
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
    abrirImportado = false; intentado = ''; edicionHecha = null;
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
    if (visualPending) { exportMessage = "Guardá o descartá el cambio antes de elegir otra cosa."; return; }
    exportMessage = "";
    selected = element;
    styles = css;
    candidates = [];
    selectorText = element.selector;
    // Con el panel abierto, tocar la página siempre elige; el puntero solo dibuja un contorno.
    enabled = true;
    if (tab !== "inspector") tab = "anotar";
    inspectorVisible = true;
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
    ready = true; configurando = false; expired = false; if (!resuming) resumeUrl = null;
    page = restored.page ?? null;
    home = !page;
    serverStarted = restored.server_running ?? false;
    landingPath = restored.landing_path ?? "";
    staticProject = !!restored.static_url;
    nativa = !!restored.native;
    comandoDetectado = restored.dev_command ?? "";
    comandoBackend = restored.dev_backend ?? "";
    // Con comando propio se inicia en su dirección: la habitual puede ser de otro proyecto.
    consultado = staticProject || !!comandoDetectado;
    if (restored.static_url) url = restored.static_url;
    else if (!resuming) url = esperada;
    agent = restored.agent ?? { status: "idle" };
    if (page) {
      url = page.url;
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
    try { if (await open() && !page && !staticProject && devCommand) await iniciarServidor(); }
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
    if (serverStarted) return void await mirarServidor();
    serverMessage = serverOutput = "";
    try {
      const result = await command<{ started: boolean; url?: string | null }>(project, "server_start");
      serverStarted = result.started;
      if (result.url) { serverUrl = result.url; await navigate(result.url); }
    } catch (e) {
      const [titulo, ...detalle] = String(e).replace(/^Error:\s*/, "").split("\n");
      serverMessage = titulo; serverOutput = detalle.join("\n");
    }
  }
  /** Compilar puede tardar: se consulta hasta que la página responda o se cierre. */
  async function mirarServidor() {
    const id = project;
    const estado = await command<{ running: boolean; url?: string | null; output?: string }>(id, "server_status").catch(() => null);
    if (!estado || project !== id) return;
    serverStarted = estado.running;
    serverOutput = estado.output ?? "";
    if (estado.running && estado.url && !page && estado.url !== serverUrl) {
      serverUrl = estado.url;
      await navigate(estado.url);
    } else if (!estado.running && !page) serverMessage = "La página del proyecto se cerró antes de abrir.";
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
    if (nav.pestana !== 'diseno' || project !== id || esperada !== direccion || consultandoInforme || !ready || comandoDetectado || expired || busy || page || filePath) return;
    consultado = true;
    if (!responde) return;
    conectando = true;
    try { await run(() => navigate(direccion)); }
    finally { conectando = false; }
  }, 2500, () => nav.pestana === 'diseno' && ready && !comandoDetectado && !consultandoInforme && !expired && !staticProject && !page && !filePath);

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
    selected = null;
    browserTabs = await command(project, "tabs");
  }
  async function refreshData() {
    annotations = await command(project, "annotations");
    captures = await command(project, "captures");
    operations = await command(project, "operations");
  }
  /** Con foto solo cuando hace falta la imagen: dibujar encima o exportarla. */
  async function refresh(photo = false) {
    if (expired) return navigate(url);
    page = await command<Snapshot>(project, "refresh", { photo });
    selected = null;
  }
  async function executeAgent() {
    const ids = annotations.filter((a) => !excludedAnnotations.includes(a.id) && a.status !== "completed").map((a) => a.id);
    const prepared = await command<{ objective: string }>(project, "prepare_context", {
      annotation_ids: ids,
      capture_ids: captures.filter((c) => !excludedCaptures.includes(c.id)).map((c) => c.id),
    });
    // El proyecto dice dónde está el código y en qué punto va; no hay que configurar nada.
    const alcance = await command<{ base_commit: string; files: string[] }>(project, "mission_scope", { annotation_ids: ids });
    const files = alcance.files.length ? alcance.files : [...new Set(chats.contextos[project]?.archivos_codigo ?? [])];
    if (!files.length) throw new Error("No encontré en el código lo que elegiste. Tocá algo con texto o un bloque más grande.");
    const manifest = {
      schema: "orchestor.mission/v1",
      name: "Cambio desde Diseño",
      project: { id: source?.trabajo_id ?? project, repo, base_commit: alcance.base_commit, test_command: chats.contextos[project]?.test_command || undefined },
      objective: prepared.objective,
      assignments: [{ id: "design-edit", agent: "codex", write_scope: files }],
      authorized_files: files,
      budget: { max_provider_invocations: 3, max_repairs: 0, timeout_per_invocation_ms: 300000 },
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
    agent = await command<Record<string, unknown>>(project, "agent_start", {
      manifest,
      annotation_ids: ids,
      confirmed: true,
      before_capture_id: beforeCaptureId,
    }).catch((e) => { throw new Error(errorAgente(e)); });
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
          // still present; otherwise clear the stale selection. The native
          // view sends no list: it follows the selector inside the page.
          if (selected && !nativa) {
            const refreshed = page.elements.find(e => e.node === selected!.node);
            if (refreshed) selected = refreshed;
            else selected = null;
          }
        }
      })
      .catch((e) => (error = String(e)))
      .finally(() => (polling = false));
  }, 1500, () => nav.pestana === "diseno" && ready && !!page && !home && !draw && !enabled && !previewInteracting && !selected, false);
  let vueltas = 0;
  sondearVisible(async () => {
    if (!ready || busy || previewInteracting || !serverStarted || (page && ++vueltas % 6)) return;
    await run(mirarServidor);
  }, 1000, () => ready && serverStarted, false);
  // La página se dibuja al tamaño de la hoja; con un panel abierto conserva el suyo.
  $effect(() => {
    if (nativa || viewport !== "ajustar" || !page || busy || expired || previewInteracting || inspectorVisible || explorerVisible || filePath || home) return;
    const width = Math.min(2560, Math.max(320, hoja.ancho)), height = Math.min(1440, Math.max(240, hoja.alto));
    if (!hoja.ancho || (Math.abs(page.width - width) < 2 && Math.abs(page.height - height) < 2)) return;
    const reloj = setTimeout(() => void run(() => browserAction("viewport", { width, height, scale: window.devicePixelRatio })), 180);
    return () => clearTimeout(reloj);
  });

  // Edición directa: se prueba en la página y se escribe en el código sin usar agentes.
  let edicionHecha = $state<{ id: string; archivos: string[]; guardada: boolean } | null>(null);
  async function probar(edicion: Edicion | null): Promise<Muestra | null> {
    if (!page) return null;
    const { result, page: vista } = await command<{ result: Muestra; page: Snapshot }>(project, "edit_preview", { edit: edicion });
    page = vista;
    // El cambio puede mover el elemento: el marco lo sigue.
    if (selected && result.rect) selected = { ...selected, rect: result.rect };
    return edicion ? result : null;
  }
  /** Tras desplazarse, lo elegido sigue elegido: solo cambia dónde está. */
  async function reubicar(vista: Snapshot) {
    page = vista;
    const elegido = selected;
    if (!elegido) return;
    const { element } = await command<{ element: Element }>(project, "inspect", { point: { selector: elegido.selector }, session_id: vista.session_id }).catch(() => ({ element: null }));
    if (element && selected?.selector === elegido.selector) selected = { ...selected, rect: element.rect };
  }
  /** Devuelve por qué no se pudo escribir, o null si quedó. */
  async function guardar(edicion: Edicion, muestra: Muestra): Promise<string | null> {
    let motivo: string | null = null;
    await run(async () => {
      if (!selected || !page) return;
      const datos = { node: selected.node, session_id: page.session_id, edit: paraGuardar(edicion, muestra) };
      let hecha: { id: string; files: string[]; saved: boolean };
      try { hecha = await command(project, "edit_apply", datos); }
      catch (e) { motivo = String(e).replace(/^Error:\s*/, "").replace(/\.$/, ""); return; }
      visualPending = false;
      await probar(null).catch(() => {});
      const elemento = await comprobar(edicion, muestra);
      if (!elemento) {
        await command(project, "operation_revert", { id: hecha.id });
        motivo = "Lo probé en el código y la página no cambió, así que lo dejé como estaba";
        await refresh();
        return;
      }
      edicionHecha = { id: hecha.id, archivos: hecha.files, guardada: hecha.saved };
      operations = await command(project, "operations");
      selected = null;
      enabled = true;
    }, true);
    return motivo;
  }
  async function comprobar(edicion: Edicion, muestra: Muestra): Promise<Element | null> {
    for (let i = 0; i < 9; i++) {
      await new Promise(r => setTimeout(r, 350));
      // Un proyecto sin recarga propia necesita volver a cargar para mostrar el archivo nuevo.
      page = await command<Snapshot>(project, i === 4 || (i === 0 && staticProject) ? "navigate" : "refresh", { url, width: 1000 });
      const visto = await command<{ element: Element }>(project, "inspect", { point: { selector: edicion.selector } }).catch(() => null);
      if (visto && quedoAplicada(visto.element, edicion, muestra)) return visto.element;
    }
    return null;
  }
  let verSalida = $state(false);
  const deshacer = () => run(async () => {
    if (!edicionHecha) return;
    await command(project, "operation_revert", { id: edicionHecha.id });
    edicionHecha = null; selected = null;
    operations = await command(project, "operations");
    await new Promise(r => setTimeout(r, 500));
    if (staticProject) await navigate(url); else await refresh();
  });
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
  const viendoHistorial = $derived(tab === "captures" || tab === "history");
  const anotando = $derived(inspectorVisible && !viendoHistorial);
  function alternarAnotar() {
    if (anotando) {
      inspectorVisible = enabled = false;
      if (visualPending) void probar(null).catch(() => {});
      visualPending = false;
      selected = null;
      return;
    }
    tab = "anotar";
    inspectorVisible = enabled = true;
  }
  function salirUnPaso() {
    if (editing) editing = null;
    else if (selected) { if (visualPending) void probar(null).catch(() => {}); visualPending = false; selected = null; }
    else inspectorVisible = enabled = false;
  }
  function verHistorial() {
    if (!viendoHistorial) tab = "captures";
    enabled = false;
    inspectorVisible = true;
  }
  const detenerServidor = () => run(async () => {
    await command(project, "server_stop");
    serverStarted = false;
    consultado = true;
    serverMessage = "";
    page = selected = null;
    serverOutput = "";
    serverUrl = "";
  });
  const cancelarCarga = () => void command(project, "cancel").then(() => (page = selected = null)).catch((e) => (error = String(e)));
</script>
<svelte:window
  onkeydowncapture={(e) => {
    if (e.key === "Escape" && draw) {
      e.preventDefault();
      draw = false;
    } else if (e.key === "Escape" && (enabled || selected || editing)) {
      e.preventDefault();
      salirUnPaso();
    }
  }}
/>
<section class="design-workspace vista-escritorio" aria-busy={busy} aria-label="Diseño">
  {#if ready}
    <BarraDiseno conPagina={!!page} conProtecciones={!nativa} bloqueado={blocked} ocupado={busy} bind:url bind:tamano={viewport} {anotando} explorador={explorerVisible}
      conPaneles={explorerVisible || inspectorVisible} pestanas={browserTabs.length} corriendo={serverStarted} puedeAbrirFuera={serverStarted || staticProject || !!devCommand} {configurando}
      alAtras={() => void run(() => browserAction("history_back"))} alAdelante={() => void run(() => browserAction("history_forward"))}
      alRecargar={() => void run(() => navigate(url, index))} alIr={() => void run(() => navigate())}
      alTamano={() => void run(async () => {
        if (nativa || viewport === "ajustar") return;
        const [width, height] = viewport.split("x").map(Number);
        await browserAction("viewport", { width, height, scale: window.devicePixelRatio });
      })}
      alAnotar={alternarAnotar} alCancelar={cancelarCarga} alHistorial={verHistorial}
      alDibujar={() => void run(async () => { await refresh(true); drawPage = page; draw = true; })}
      alExportar={() => void run(async () => { if (nativa) await refresh(true); exportMessage = await exportPreview(page, null); })}
      alActualizar={() => void run(() => refresh())} alExplorador={() => (explorerVisible = !explorerVisible)}
      alSoloPagina={() => { explorerVisible = inspectorVisible = enabled = false; }}
      alPestana={() => void run(() => browserAction("tab_new", { url }))} alAbrirFuera={() => void run(abrirEnNavegadorExterno)}
      alSalida={() => (verSalida = !verSalida)} alInicio={() => (home = true)} alProtecciones={() => (protecciones = true)} alDetener={() => void detenerServidor()}
      alConfigurar={() => (configurando = !configurando)} />
    {#if browserTabs.length > 1}<Pestanas tabs={browserTabs} ocupado={blocked} limite={5} puedeCrear={!!page}
      alAbrir={id => void run(() => browserAction("tab_switch", { id }))}
      alCerrar={id => void run(() => browserAction("tab_close", { id }))}
      alCrear={() => void run(() => browserAction("tab_new", { url }))} />{/if}
  {/if}
  {#if error}<p role="alert" class="aviso error"><span><strong>No se pudo completar la acción.</strong> {error}</span>
    <button class="control-vista fantasma" onclick={() => (error = "")}>Cerrar aviso</button></p>{/if}
  {#if exportMessage}<p class="aviso" role="status">{exportMessage}</p>
  {:else if edicionHecha}<p class="aviso" role="status"><span>Listo. Quedó en {edicionHecha.archivos.join(" y ")}{edicionHecha.guardada ? "" : ", sin guardar en el historial del proyecto"}.</span>
    <button class="control-vista" disabled={blocked} onclick={deshacer}>Deshacer</button><button class="control-vista fantasma" onclick={() => (edicionHecha = null)}>Cerrar</button></p>{/if}
  {#if verSalida && page}<pre class="server-output" aria-label="Mensajes del proyecto">{serverOutput || "Todavía no hay mensajes."}</pre>{/if}
  {#if ready && directoryListing && landingPath}<p class="aviso"><LandingNotice path={landingPath} disabled={blocked} open={() => void run(() => navigate(landingUrl(url, landingPath)))} /></p>{/if}
  {#if (!ready && !busy && estadoPreview !== 'conectando') || configurando}
    <section class="configurar" class:sola={!ready} aria-label="Configuración de la vista previa">
      {#if !ready}<h2>Abrí la página del proyecto</h2><p>Quimera la muestra acá para que la recorrás y anotés cambios.</p>{/if}
      <div class="campos">
        <label>Proyecto<select disabled={blocked} bind:value={project}
          onchange={(event) => {
            const id = event.currentTarget.value;
            resetView();
            repo = proyectos.lista.find((p) => p.id === id)?.repo ?? chats.contextos[id]?.repo ?? "";
          }}>
          <option value="">Elegí un proyecto</option>
          {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
        </select></label>
        <label class="grow">Carpeta del proyecto<input disabled={blocked} bind:value={repo} placeholder="Ruta de la carpeta" oninput={() => (ready = false)} /></label>
      </div>
      <div class="acciones-diseno">
        <button use:relleno class="control-vista primaria-vista" disabled={!project || !repo || blocked} onclick={() => run(conectarProyecto)}>Abrir proyecto</button>
        <button class="control-vista fantasma" disabled={blocked} onclick={() => void elegirRepositorio()}>Elegir otra carpeta</button>
      </div>
    </section>
  {/if}
  <div class="panels" hidden={!ready && estadoPreview !== 'conectando'}>
    <aside class="explorer" aria-label="Archivos y elementos" hidden={!ready || !explorerVisible}>
      <nav aria-label="Explorador">
        <button aria-pressed={explorerTab === "files"} onclick={() => (explorerTab = "files")}>Archivos</button>
        <button aria-pressed={explorerTab === "elements"} onclick={() => (explorerTab = "elements")}>Elementos</button>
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
          >{/each}{:else}
        {#if page}{#each page.elements as element}<button
              class:active={selected?.node === element.node}
              onclick={() => {
                selectElement(element, element.computed);
              }}><code>{element.selector}</code></button
            >{/each}{:else}<p>
            Abrí una página para ver sus elementos.
          </p>{/if}
      {/if}
    </aside>
    <main><BrowserHub {project} {ready} protege={!nativa} {blocked} bind:home bind:protecciones hasPage={!!page || !!filePath} name={source?.nombre ?? ""} address={url} {history} onopen={(target) => run(() => navigate(target))}>
      {#snippet sinPagina()}
        <section class="conexion-preview" aria-label="Conexión de la vista previa">
          {#if estadoPreview === 'conectando'}
            <p><CargaEscritorio mensaje="Abriendo la página…" forma="cifra" /> <span aria-hidden="true">Abriendo la página…</span></p>
            {#if serverOutput}<p class="ultimo-mensaje">{serverOutput.trim().split("\n").at(-1)}</p>{/if}
          {:else if estadoPreview === 'sin-servidor'}
            {#if !devCommand && !landingPath}
              <h2>Todavía no hay una página</h2>
              <p>Creá una página inicial para verla y anotarla desde acá.</p>
            {:else}
              <h2>{serverMessage ? "La página no abrió" : "La página está detenida"}</h2>
              {#if serverMessage}<p>{serverMessage}</p>{#if serverOutput}<pre class="server-output" aria-label="Mensajes del proyecto">{serverOutput}</pre>{/if}
              {:else if devCommand}<p>Iniciala para verla y cambiarla desde acá.</p>
              {:else}<p>No encontré cómo iniciarla. Si ya está abierta en otra dirección, escribila arriba.</p>{/if}
            {/if}
            <div class="acciones-diseno">
              {#if devCommand && !serverStarted}
                <button use:relleno class="control-vista primaria-vista" onclick={() => run(iniciarServidor)} disabled={blocked}>{serverMessage ? "Intentar de nuevo" : "Iniciar la página"}</button>
              {:else if !devCommand && !landingPath}
                <button use:relleno class="control-vista primaria-vista" onclick={() => run(crearPaginaInicial)} disabled={blocked}>Crear página inicial</button>
              {/if}
              <button class="control-vista fantasma" onclick={abrirTerminal} disabled={blocked || !repo}>Abrir en Terminal</button>
            </div>
          {:else}
            <p>Abrí el proyecto para ver su página.</p>
          {/if}
        </section>
      {/snippet}
      {#snippet children()}
      {#if filePath}<section class="source-view">
          <header>
            <code>{filePath}</code><button class="control-vista"
              onclick={() => {
                filePath = "";
                fileText = "";
              }}>Volver a la página</button
            >
          </header>
          <pre>{fileText}</pre>
        </section>{:else if page && nativa}{#key project}<VistaNativa {project} titulo={page.title} tamano={viewport} {enabled} {selected}
          onselect={selectElement} onescape={salirUnPaso} onerror={(e) => (error = e)} />{/key}
      {:else if page?.screenshot}<DynamicPreview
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
          onscroll={reubicar}
          onerror={(e) => (error = e)}
          onactivity={(active) => (previewInteracting = active)}
          ontamano={(ancho, alto) => (hoja = { ancho, alto })}
        />{/if}
      {/snippet}</BrowserHub>
    </main>
    <InspectorDiseno
      {project}
      {ready}
      {inspectorVisible}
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
      alCerrar={() => { if (anotando) alternarAnotar(); else inspectorVisible = enabled = false; }}
      {probar}
      {guardar}
    />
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
      inspectorVisible = true;
    }}
  />{/if}
