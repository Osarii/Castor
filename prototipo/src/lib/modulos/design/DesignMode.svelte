<script lang="ts">
  import "./design-mode.css";
  import BrowserHub from "./BrowserHub.svelte";
  import VisualStyles from "./VisualStyles.svelte";
  import { createPreviewOwner } from "./previewOwner";
  import { previewVisibility } from "./previewVisibility.svelte";
  import { exportPreview } from "./exportPreview";
  import { onMount } from "svelte";
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { listen } from "@tauri-apps/api/event";
  import DynamicPreview from "./DynamicPreview.svelte";
  import ScreenshotEditor from "./ScreenshotEditor.svelte";
  import CaptureGallery from "./CaptureGallery.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import LandingNotice from "./LandingNotice.svelte";
  import { isDirectoryListing, landingUrl } from "./landing";
  import { proyectos } from "$lib/estado/proyectos.svelte";
  import { chats, seleccionarChatProyecto, agregarMensajeChat } from "$lib/estado/chats.svelte";
  import { abrirChat, nav } from "$lib/estado/navegacion.svelte";
  import { servicioChatCastor } from "$lib/servicios/chatCastor";
  import { command, type Snapshot, type Element, type Annotation, type Candidate, type Capture, type Drawing, type Operation } from "./service";
  import { publicarSesionDiseno } from "$lib/servicios/capturaFase";
  let project = $state(""),
    repo = $state(""),
    url = $state("http://127.0.0.1:5173"),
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
  let engine = $state("cdp"),
    tab = $state("visual"),
    draw = $state(false),
    styles = $state<unknown>(null),
    captures = $state<Capture[]>([]),
    operations = $state<Operation[]>([]),
    confirmRun = $state(false),
    agent = $state<Record<string, unknown>>({ status: "idle" }),
    serverStarted = $state(false);
  let landingPath = $state("");
  let directoryListing = $derived(page ? isDirectoryListing(page) : false);
  let history = $state<string[]>([]),
    index = $state(-1);
  let source = $derived(proyectos.lista.find((p) => p.id === project));
  $effect(() => {
    if (nav.proyecto && nav.proyecto !== project) {
      project = nav.proyecto;
      repo = proyectos.lista.find((p) => p.id === project)?.repo ?? chats.contextos[project]?.repo ?? '';
      resetView();
    }
  });
  async function run(task: () => Promise<unknown>, rethrow = false) {
    if (busy && rethrow)
      throw new Error("Espera a que termine la acción actual.");
    if (busy) return;
    busy = true;
    error = "";
    try {
      await task();
    } catch (e) {
      error = String(e);
      if (rethrow) throw e;
    } finally {
      busy = false;
    }
  }
  const preview = createPreviewOwner(command);
  let expired = false;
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
    home = true;
    exportMessage = "";
    enabled = false;
    landingPath = "";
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
    enabled = true;
    if (page) page.elements = [...page.elements.filter(old => old.node !== element.node), element];
  }
  async function open(resuming = false) {
    const loaded = await preview.open(project, repo, engine);
    if (!loaded) return false;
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
    if (!restored.page && landingPath) {
      url = landingUrl(url, landingPath);
    }
    agent = restored.agent ?? { status: "idle" };
    if (page && engine === "cdp") {
      url = page.url;
      viewport = `${page.width}x${page.height}`;
      browserTabs = await command(project, "tabs");
    }
    selected = null;
    history = [];
    index = -1;
    return true;
  }
  async function navigate(target = url, position?: number) {
    if (expired) { if (!await open()) return; expired = false; }
    const next = await command<Snapshot>(project, "navigate", {
      url: target,
      width: 1000,
    });
    page = next;
    home = false;
    filePath = "";
    url = next.url;
    selected = null;
    candidates = [];
    if (engine === "cdp") browserTabs = await command(project, "tabs");
    if (position !== undefined) index = position;
    else {
      history = [...history.slice(0, index + 1), url];
      index = history.length - 1;
    }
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
    const context = chats.contextos[project];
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
    const response = await servicioChatCastor.enviar(message, {
      ...context,
      repo,
      proyecto_id: source?.trabajo_id ?? project,
      objetivo_id: nav.tarea ?? undefined,
    });
    seleccionarChatProyecto(project);
    agregarMensajeChat(project, { rol: "usuario", texto: message, objetivoId: nav.tarea });
    agregarMensajeChat(project, {
      rol: "asistente",
      texto: response.respuesta,
      intencion: response.intencion,
      plan: response.plan,
      objetivoId: response.objetivo_id ?? nav.tarea,
    });
    abrirChat();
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
    if (engine === "cdp") {
      page = await command<Snapshot>(project, "refresh");
      selected = null;
    } else await navigate(url, index);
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
  let completionPending = false;
  onMount(() => {
    let closed = false,
      unlisten: (() => void) | undefined;
    void listen<{ project_id: string }>("agent:completed", (event) => {
      if (event.payload.project_id === project) completionPending = true;
    })
      .then((fn) => {
        if (closed) fn();
        else unlisten = fn;
      })
      .catch(() => {});
    return () => { closed = true; preview.dispose(); unlisten?.(); };
  });
  let polling = false;
  sondearVisible(async () => {
    if (
      nav.pantalla !== "design" ||
      !ready ||
      busy ||
      engine !== "cdp" ||
      !page ||
      home ||
      draw ||
      polling ||
      previewInteracting ||
      visualPending ||
      enabled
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
          if (!enabled) selected = null;
          else if (selected) page.elements = [...page.elements.filter(e => e.node !== selected!.node), selected];
        }
      })
      .catch((e) => (error = String(e)))
      .finally(() => (polling = false));
  }, 1500, undefined, false);
  sondearVisible(async () => {
    if (!ready || busy || !serverStarted) return;
    const current = project;
    await command<{ running: boolean }>(project, "server_status")
      .then((status) => {
        if (project === current) serverStarted = status.running;
      })
      .catch(() => {});
  }, 5000, undefined, false);
  sondearVisible(async () => {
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
  }, 1500, undefined, false);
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
  class="design-workspace"
  class:focus-browser={focusBrowser}
  aria-busy={busy}
>
  <details class="project-setup" open={!ready}>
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
      <button disabled={!project || !repo || blocked} onclick={() => run(open)}
        >Abrir proyecto</button
      >
    </div>
  </details>
  {#if ready}<div class="project-bar server-controls">
      <button
        disabled={blocked || serverStarted}
        onclick={() =>
          run(async () => {
            await command(project, "server_start");
            serverStarted = true;
          })}>Iniciar servidor</button
      ><button
        disabled={blocked || !serverStarted}
        onclick={() =>
          run(async () => {
            await command(project, "server_stop");
            serverStarted = false;
          })}>Detener servidor</button
      ><small>Abre la dirección local de tu proyecto.</small>
    </div>{/if}
  {#if ready && engine === "cdp"}<nav
      class="toolbar browser-tabs"
      aria-label="Pestañas del navegador"
    >
      {#each browserTabs as browserTab}<button
          disabled={blocked}
          aria-pressed={browserTab.active}
          onclick={() =>
            run(() => browserAction("tab_switch", { id: browserTab.id }))}
          >{browserTab.title || "Proyecto"}</button
        ><button
          aria-label={`Cerrar ${browserTab.title || "pestaña"}`}
          disabled={blocked || browserTabs.length <= 1}
          onclick={() =>
            run(() => browserAction("tab_close", { id: browserTab.id }))}
          >×</button
        >{/each}<button
        disabled={blocked || browserTabs.length >= 5 || !page}
        onclick={() => run(() => browserAction("tab_new", { url }))}
        >Nueva pestaña</button
      >
    </nav>{/if}
  <div class="toolbar browser-navigation" hidden={!ready}>
    <button
      aria-label="Atrás"
      disabled={blocked || (engine === "cdp" ? !page : index <= 0)}
      onclick={() =>
        run(() =>
          engine === "cdp"
            ? browserAction("history_back")
            : navigate(history[index - 1], index - 1),
        )}>←</button
    >
    <button
      aria-label="Adelante"
      disabled={blocked ||
        (engine === "cdp" ? !page : index >= history.length - 1)}
      onclick={() =>
        run(() =>
          engine === "cdp"
            ? browserAction("history_forward")
            : navigate(history[index + 1], index + 1),
        )}>→</button
    >
    <button
      aria-label="Recargar"
      disabled={blocked || !page}
      onclick={() => run(() => navigate(url, index))}>↻</button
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
    <button
      disabled={!page}
      aria-pressed={enabled}
      onclick={() => {
        enabled = !enabled;
        if (!enabled) selected = null;
      }}>Anotar</button
    >
    <label
      >Tamaño<select
        bind:value={viewport}
        disabled={blocked || !page || engine !== "cdp"}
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
    <button
      disabled={!page || blocked}
      onclick={() => run(async () => {
        exportMessage = await exportPreview(page, null);
      })}>Exportar captura</button
    ><button
      disabled={!page || blocked}
      onclick={() =>
        run(async () => {
          await refresh();
          drawPage = page;
          draw = true;
        })}>Dibujar sobre captura</button
    ><button disabled={!page || blocked} onclick={() => run(refresh)}
      >Actualizar vista</button
    >
    {#if busy}<button
        onclick={() =>
          command(project, "cancel")
            .then(() => (page = selected = null))
            .catch((e) => (error = String(e)))}>Cancelar</button
      >{/if}
  </div>
  {#if exportMessage}<p role="status">{exportMessage}</p>{/if}
  <div class="browser-context">
    <span>{page?.title || "Vista previa"}</span>
    <div>
      <button class="quiet-button" aria-label="Mostrar u ocultar explorador" aria-pressed={explorerVisible && !focusBrowser} onclick={() => { explorerVisible = !explorerVisible; focusBrowser = false; }}>Explorador</button><button class="quiet-button" aria-label="Mostrar u ocultar panel inspector" aria-pressed={inspectorVisible && !focusBrowser} onclick={() => { inspectorVisible = !inspectorVisible; focusBrowser = false; }}>Inspector</button>
      {#if page}<span class="viewport-size">{page.width} × {page.height}</span
        >{/if}<button
        class="quiet-button"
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
      {#if explorerTab === "files"}{#each files as file}<button
            onclick={() =>
              run(async () => {
                fileText = await command<string>(project, "read_file", {
                  path: file.path,
                });
                filePath = file.path;
                home = false;
              })}><code>{file.path}</code></button
          >{/each}{:else}<h2>Elementos</h2>
        {#if page}{#each page.elements as element}<button
              class:active={selected?.node === element.node}
              onclick={() => {
                void run(async () => {
                  const result = await command<{ element: Element; styles: unknown }>(project, "inspect", { point: { selector: element.selector } });
                  selectElement(result.element, result.styles);
                });
              }}><code>{element.selector}</code></button
            >{/each}{:else}<p>
            Abre un proyecto y carga su servidor local.
          </p>{/if}
      {/if}
    </aside>
    <main><BrowserHub {project} {ready} {blocked} bind:home hasPage={!!page || !!filePath} name={source?.nombre ?? ""} address={url} {history} onopen={(target) => run(() => navigate(target))}>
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
    <aside class="inspector" hidden={!ready || !inspectorVisible || focusBrowser}>
      <nav aria-label="Panel de diseño">
        <button onclick={() => (tab = "visual")} aria-pressed={tab === "visual"}
          >Estilos</button
        >
        <button
          onclick={() => (tab = "inspector")}
          aria-pressed={tab === "inspector"}>Inspector</button
        ><button
          onclick={() => (tab = "captures")}
          aria-pressed={tab === "captures"}>Capturas</button
        ><button
          onclick={() => (tab = "history")}
          aria-pressed={tab === "history"}>Historial</button
        >
      </nav>
      <div hidden={tab !== "visual"}>
        <VisualStyles
          element={selected}
          disabled={blocked}
          onpending={(pending) => (visualPending = pending)}
          onsave={(instruction) =>
            run(async () => {
              if (!selected || !page)
                throw new Error("Selecciona un elemento.");
              await command(project, "annotate", {
                node: selected.node,
                session_id: page.session_id,
                comment: instruction,
              });
              annotations = await command(project, "annotations");
            }, true)}
        />
      </div>
      {#if tab === "captures"}<CaptureGallery
          {captures}
          excluded={excludedCaptures}
          onexclude={(id, exclude) => {
            excludedCaptures = exclude
              ? [...excludedCaptures, id]
              : excludedCaptures.filter((value) => value !== id);
          }}
          ondelete={(id) =>
            run(async () => {
              await command(project, "capture_delete", { id });
              await refreshData();
            })}
        />{:else if tab === "history"}<HistoryPanel
          {project}
          {operations}
          onchange={refreshData}
        />{:else}{#if tab !== "visual"}<h2>Inspector</h2>
          <label
            >Selector CSS<input
              bind:value={selectorText}
              placeholder="#boton o [data-testid=guardar]"
            /></label
          ><button
            disabled={blocked ||
              !page ||
              engine !== "cdp" ||
              !selectorText.trim()}
            onclick={() =>
              run(async () => {
                const result = await command<{
                  element: Element;
                  styles: unknown;
                }>(project, "inspect", { point: { selector: selectorText } });
                selectElement(result.element, result.styles);
              })}>Inspeccionar selector</button
          >
          {#if selected}<strong>{selected.selector}</strong>
            <p>
              {Math.round(selected.rect.width)} × {Math.round(
                selected.rect.height,
              )} px
            </p>
            <button
              onclick={() =>
                run(async () => {
                  if (engine === "cdp" && selected) {
                    const result = await command<{
                      element: Element;
                      styles: unknown;
                    }>(project, "inspect", {
                      point: { selector: selected.selector, parent: true },
                    });
                    selectElement(result.element, result.styles);
                  } else
                    selected =
                      page?.elements.find((e) => e.node === selected?.parent) ??
                      null;
                })}>Seleccionar padre</button
            >
            <details>
              <summary>HTML acotado y saneado</summary>
              <pre>{selected.html}</pre>
            </details>
            <details open>
              <summary>Estilos computados</summary>
              <dl>
                {#each Object.entries(selected.computed) as [key, value]}<dt>
                    {key}
                  </dt>
                  <dd>{value}</dd>{/each}
              </dl>
            </details>
            <button
              disabled={blocked || engine !== "cdp"}
              onclick={() =>
                run(async () => {
                  drawPage = await command<Snapshot>(
                    project,
                    "element_capture",
                    {
                      node: selected!.node,
                    },
                  );
                  draw = true;
                })}>Anotar elemento</button
            >
            <button disabled={blocked} onclick={() => run(async () => {
              const capture = await command<Snapshot>(project, "element_capture", { node: selected!.node });
              exportMessage = await exportPreview(capture, null);
            })}>Exportar elemento</button>
            <button
              onclick={() =>
                navigator.clipboard
                  .writeText(JSON.stringify(selected, null, 2))
                  .catch((e) => (error = String(e)))}>Copiar elemento</button
            >
            <details>
              <summary>Inline, valores del padre y reglas del proyecto</summary>
              <pre>{JSON.stringify(styles, null, 2)}</pre>
            </details>
            <button onclick={() => run(locate)} disabled={blocked}
              >Localizar código</button
            >
            {#each candidates as c}<p>
                <code>{c.file}:{c.line}</code><small
                  >Coincidencia candidata; revisar antes de editar.</small
                >
              </p>{/each}
          {:else}<p>Activa «Anotar» y selecciona un elemento.</p>{/if}
          <label
            >Instrucción<textarea
              bind:value={comment}
              rows="4"
              placeholder="Describe el cambio que necesitas"
              maxlength="8000"
            ></textarea></label
          >
          <button
            disabled={blocked || !comment.trim() || (!selected && !editing)}
            onclick={() => run(save)}
            >{editing ? "Guardar comentario" : "Crear anotación"}</button
          >
        {/if}
        <h2>Anotaciones · {annotations.length}</h2>
        {#each annotations as a}<article>
            <label
              ><input
                type="checkbox"
                checked={!excludedAnnotations.includes(a.id)}
                onchange={(e) => {
                  excludedAnnotations = e.currentTarget.checked
                    ? excludedAnnotations.filter((id) => id !== a.id)
                    : [...excludedAnnotations, a.id];
                }}
              />Incluir en solicitud</label
            ><strong>{a.element.selector}</strong>
            <p>{a.comment}</p>
            <small>{a.status} · {a.page_url}</small>
            <div>
              <button
                onclick={() => {
                  editing = a.id;
                  comment = a.comment;
                }}>Editar</button
              ><button
                onclick={() =>
                  run(async () => {
                    await command(project, "delete", { id: a.id });
                    annotations = await command(project, "annotations");
                  })}>Eliminar</button
              ><button
                onclick={() =>
                  run(async () => {
                    await navigate(a.page_url);
                    selected =
                      page?.elements.find(
                        (e) => e.selector === a.element.selector,
                      ) ?? null;
                    if (!selected)
                      throw new Error(
                        "El elemento ya no coincide con la página.",
                      );
                    enabled = true;
                  })}>Volver</button
              >
            </div>
          </article>{/each}
        <label><input type="checkbox" bind:checked={incluirDetallesPagina} />Incluir detalles de la página</label><button
          class="primary"
          disabled={blocked ||
            (annotations.length === 0 && captures.length === 0)}
          onclick={() => run(send)}>Continuar · enviar anotaciones (consume cuota)</button
        >
        <button
          class="quiet-button"
          disabled={blocked ||
            agent.status === "running" ||
            (annotations.length === 0 && captures.length === 0)}
          onclick={() => (confirmRun = true)}>Preparar ejecución con Fiber</button
        >
        {#if confirmRun}<div role="alert">
            <p>
              Fiber modificará los archivos autorizados y utilizará cuota de los
              proveedores configurados.
            </p>
            <button disabled={blocked} onclick={() => run(executeAgent)}
              >Continuar · ejecutar (consume cuota)</button
            ><button onclick={() => (confirmRun = false)}>Cancelar</button>
          </div>{/if}
        <p role="status">
          Agente · {(
            {
              idle: "En espera",
              running: "En ejecución",
              VERIFIED: "Verificado",
              FAILED: "Falló",
              BLOCKED: "Bloqueado",
              cancelled: "Cancelado",
            } as Record<string, string>
          )[String(agent.status)] ?? String(agent.status)}
        </p>
        {#if agent.status === "running"}<button
            onclick={() =>
              run(async () => {
                await command(project, "agent_cancel");
              })}>Cancelar misión</button
          >{/if}
        <details>
          <summary>Progreso y resultado</summary>
          <pre>{JSON.stringify(agent, null, 2)}</pre>
        </details>
        <small
          >Las anotaciones y capturas se conservan. El historial registra los
          archivos anteriores y posteriores a la ejecución.</small
        >{/if}
    </aside>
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
