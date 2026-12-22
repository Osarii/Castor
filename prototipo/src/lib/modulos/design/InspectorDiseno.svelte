<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import EditorElemento from './EditorElemento.svelte';
  import { nombreElemento, type Edicion, type Muestra } from './edicionModelo';
  import CaptureGallery from './CaptureGallery.svelte';
  import HistoryPanel from './HistoryPanel.svelte';
  import { exportPreview } from './exportPreview';
  import { command, type Element, type Snapshot, type Annotation, type Capture, type Operation, type Candidate } from './service';
  let { project, ready, inspectorVisible, blocked, tab = $bindable(), visualPending = $bindable(), selected = $bindable(), page, annotations = $bindable(), captures, operations, excludedAnnotations = $bindable(), excludedCaptures = $bindable(), selectorText = $bindable(), drawPage = $bindable(), draw = $bindable(), styles, candidates, comment = $bindable(), editing = $bindable(), exportMessage = $bindable(), error = $bindable(), enabled = $bindable(), incluirDetallesPagina = $bindable(), confirmRun = $bindable(), agent, run, refreshData, selectElement, navigate, locate, save, send, executeAgent, alCerrar, probar, guardar }: {
    project: string;
    ready: boolean;
    inspectorVisible: boolean;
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
    alCerrar: () => void;
    probar: (edicion: Edicion | null) => Promise<Muestra | null>;
    guardar: (edicion: Edicion, muestra: Muestra) => Promise<string | null>;
  } = $props();
  const historial = $derived(tab === 'captures' || tab === 'history');
  const modos = $derived(historial ? [['captures', 'Capturas'], ['history', 'Historial']] : [['anotar', 'Editar'], ['inspector', 'Detalles']]);
</script>
    <aside class="lado-diseno" aria-label={historial ? 'Capturas e historial' : 'Editar'} hidden={!ready || !inspectorVisible}>
      <div class="modos-panel">
        <div role="group" aria-label="Qué ver en el panel">
          {#each modos as [id, texto] (id)}<button type="button" onclick={() => (tab = id)} aria-pressed={tab === id}>{texto}</button>{/each}
        </div>
        <button type="button" class="control-vista icono-vista" aria-label="Cerrar panel" title="Cerrar panel" onclick={alCerrar}><Icono nombre="cerrar" /></button>
      </div>
      <div hidden={tab !== "anotar" || !!editing}>
        <EditorElemento elemento={selected} bloqueado={blocked} bind:pedido={comment} alProbar={probar} alGuardar={guardar}
          alPendiente={(pendiente) => (visualPending = pendiente)} alAnotar={() => void run(save)}
          alPedir={() => void run(async () => { await save(); confirmRun = true; })} />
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
        />{:else}{#if tab === "inspector"}
          <label
            >Selector CSS<input
              bind:value={selectorText}
              placeholder="#boton o [data-testid=guardar]"
            /></label
          ><button
            disabled={blocked ||
              !page ||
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
                  if (selected) {
                    const result = await command<{
                      element: Element;
                      styles: unknown;
                    }>(project, "inspect", {
                      point: { selector: selected.selector, parent: true },
                    });
                    selectElement(result.element, result.styles);
                  }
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
              disabled={blocked}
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
          {:else}<p>Elegí algo de la página o buscalo por su selector.</p>{/if}
        {:else if editing}
          <h2>Editar anotación</h2>
          <label>Qué querés cambiar<textarea bind:value={comment} rows="4" maxlength="8000"></textarea></label>
          <div class="acciones-diseno">
            <button class="control-vista primaria-vista" use:relleno disabled={blocked || !comment.trim()} onclick={() => run(save)}>Guardar anotación</button>
            <button class="control-vista fantasma" onclick={() => { editing = null; comment = ''; }}>Cancelar</button>
          </div>
        {/if}
        {#if annotations.length}<h2>Pedidos anotados <small>{annotations.length}</small></h2>{/if}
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
              />Incluir</label
            ><strong>{nombreElemento(a.element)}</strong>
            <p>{a.comment}</p>
            <small>{({ pending: 'Sin pedir', running: 'En curso', completed: 'Listo', failed: 'No se pudo', cancelled: 'Cancelado' } as Record<string, string>)[a.status] ?? a.status}</small>
            <div>
              <button
                onclick={() => {
                  editing = a.id;
                  comment = a.comment;
                  tab = 'anotar';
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
        {#if annotations.length || captures.length}
        <label><input type="checkbox" bind:checked={incluirDetallesPagina} />Incluir detalles de la página</label>
        <div class="acciones-diseno"><button
          class="control-vista" title="Usa cuota del agente."
          disabled={blocked ||
            (annotations.length === 0 && captures.length === 0)}
          onclick={() => run(send)}>Llevar al chat</button
        >
        <button
          class="control-vista fantasma"
          disabled={blocked ||
            agent.status === "running" ||
            (annotations.length === 0 && captures.length === 0)}
          onclick={() => (confirmRun = true)}>Pedir a Quimera</button
        >
        </div>
                {/if}
        {#if confirmRun}<div role="alert">
            <p>
              Quimera cambia el código y prueba el proyecto. Usa cuota de tus agentes.
            </p>
            <button disabled={blocked} onclick={() => run(executeAgent)}
              >Empezar</button
            ><button onclick={() => (confirmRun = false)}>Cancelar</button>
          </div>{/if}
        <p role="status" class="estado-agente" class:quieto={agent.status === "idle"}>
          {(
            {
              idle: "En espera",
              running: "Quimera está haciendo el cambio…",
              VERIFIED: "Cambio listo y comprobado.",
              failed: "No se pudo hacer el cambio.",
              FAILED: "No se pudo hacer el cambio.",
              BLOCKED: "El cambio quedó detenido.",
              cancelled: "Cancelado",
            } as Record<string, string>
          )[String(agent.status)] ?? String(agent.status)}
        </p>
        {#if agent.status === "running"}<button
            onclick={() =>
              run(async () => {
                await command(project, "agent_cancel");
              })}>Cancelar pedido</button
          >{/if}
{/if}
    </aside>
