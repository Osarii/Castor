<script lang="ts">
  import { comparable, type Capture } from "./service";
  import { exportPreview } from "./exportPreview";
  import CaptureView from "./CaptureView.svelte";
  let {
    captures,
    ondelete,
    excluded = [],
    onexclude,
  }: {
    captures: Capture[];
    ondelete: (id: string) => Promise<void>;
    excluded?: string[];
    onexclude?: (id: string, exclude: boolean) => void;
  } = $props();
  let before = $state(""),
    after = $state(""),
    error = $state(""),
    message = $state("");
  const a = $derived(captures.find((c) => c.id === before)),
    b = $derived(captures.find((c) => c.id === after));
</script>

<section aria-label="Capturas y comparación">
  <h2>Capturas{#if captures.length} <small>{captures.length}</small>{/if}</h2>
  {#if !captures.length}<p>Todavía no hay capturas. Hacé una desde «Más», «Dibujar sobre una captura».</p>{:else}
  <label
    >Antes<select aria-label="Captura anterior" bind:value={before}
      ><option value="">Elegí una captura</option>{#each captures as c}<option
          value={c.id}>{c.comment || c.original.title}</option
        >{/each}</select
    ></label
  >
  <label
    >Después<select aria-label="Captura posterior" bind:value={after}
      ><option value="">Elegí una captura</option>{#each captures as c}<option
          value={c.id}>{c.comment || c.original.title}</option
        >{/each}</select
    ></label
  >
  {/if}
  {#if a && b}{#if comparable(a.original, b.original)}<div class="compare">
        <figure>
          <CaptureView capture={a} />
          <figcaption>Antes</figcaption>
        </figure>
        <figure>
          <CaptureView capture={b} />
          <figcaption>Después</figcaption>
        </figure>
      </div>{:else}<p role="alert">
        Las capturas tienen distintas URL o dimensiones. Repetí la captura con
        el mismo tamaño para compararlas.
      </p>{/if}{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if message}<p role="status">{message}</p>{/if}
  {#each captures as capture}<article>
      {#if onexclude}<label
          ><input
            type="checkbox"
            checked={!excluded.includes(capture.id)}
            onchange={(e) => onexclude?.(capture.id, !e.currentTarget.checked)}
          />Incluir en solicitud</label
        >{/if}<CaptureView {capture} />
      <p>{capture.comment}</p>
      <small
        >{capture.original.width} × {capture.original.height} · {capture
          .drawings.length} trazos</small
      ><button onclick={async (event) => {
        try {
          const svg = event.currentTarget.closest("article")?.querySelector("svg") ?? null;
          error = "";
          message = await exportPreview(capture.original, svg);
        } catch (e) { error = String(e); }
      }}>Exportar captura con trazos</button><button
        onclick={async () => {
          try {
            await ondelete(capture.id);
          } catch (e) {
            error = String(e);
          }
        }}>Eliminar captura</button
      >
    </article>{/each}
</section>

<style>
  .compare { display:grid; grid-template-columns:1fr 1fr; gap:8px; margin-top:12px; }
  figure { margin:0; }
  figcaption { color:var(--txt2); font-size:14px; }
  article :global(svg) { margin:8px 0; border-radius:8px; }
  article > button { margin-inline-start:-12px; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
</style>
