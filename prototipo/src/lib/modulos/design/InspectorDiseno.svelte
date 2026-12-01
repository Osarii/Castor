<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import VisualStyles from './VisualStyles.svelte';
  import CaptureGallery from './CaptureGallery.svelte';
  import HistoryPanel from './HistoryPanel.svelte';
  import { exportPreview } from './exportPreview';
  import { command, type Element, type Snapshot, type Annotation, type Capture, type Operation, type Candidate } from './service';
  let { project, ready, inspectorVisible, focusBrowser, blocked, tab = $bindable(), visualPending = $bindable(), selected = $bindable(), page, annotations = $bindable(), captures, operations, excludedAnnotations = $bindable(), excludedCaptures = $bindable(), selectorText = $bindable(), engine, drawPage = $bindable(), draw = $bindable(), styles, candidates, comment = $bindable(), editing = $bindable(), exportMessage = $bindable(), error = $bindable(), enabled = $bindable(), incluirDetallesPagina = $bindable(), confirmRun = $bindable(), agent, run, refreshData, selectElement, navigate, locate, save, send, executeAgent }: {
    project: string;
    ready: boolean;
    inspectorVisible: boolean;
    focusBrowser: boolean;
    blocked: boolean;
    tab: string;
    visualPending: boolean;
    selected: Element | null;
    page: Snapshot | null;
    annotations: Annotation[];
    captures: Capture[];
    operations: Operation[];
    excludedAnnotations: string[];
    excludedCaptures: string[];
    selectorText: string;
    engine: string;
    drawPage: Snapshot | null;
    draw: boolean;
    styles: unknown;
    candidates: Candidate[];
    comment: string;
    editing: string | null;
    exportMessage: string;
    error: string;
    enabled: boolean;
    incluirDetallesPagina: boolean;
    confirmRun: boolean;
    agent: Record<string, unknown>;
    run: (task: () => Promise<unknown>, rethrow?: boolean) => Promise<void>;
    refreshData: () => Promise<void>;
    selectElement: (element: Element, css: unknown) => void;
    navigate: (target?: string, position?: number) => Promise<void>;
    locate: () => Promise<void>;
    save: () => Promise<void>;
    send: () => Promise<void>;
    executeAgent: () => Promise<void>;
  } = $props();
</script>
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
            <details use:plegable>
              <summary>HTML acotado y saneado</summary>
              <pre>{selected.html}</pre>
            </details>
            <details use:plegable open>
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
            <details use:plegable>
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
        {#if confirmRun}<div transition:suave|global role="alert">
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
        <details use:plegable>
          <summary>Progreso y resultado</summary>
          <pre>{JSON.stringify(agent, null, 2)}</pre>
        </details>
        <small
          >Las anotaciones y capturas se conservan. El historial registra los
          archivos anteriores y posteriores a la ejecución.</small
        >{/if}
    </aside>
