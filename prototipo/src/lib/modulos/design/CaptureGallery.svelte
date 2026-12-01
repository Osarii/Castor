<script lang="ts">
  import { suave } from '$lib/ui/transicion';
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
  <h2>Capturas · {captures.length}</h2>
  <label
    >Antes<select aria-label="Captura anterior" bind:value={before}
      ><option value="">Elegir captura</option>{#each captures as c}<option
          value={c.id}>{c.comment || c.original.title}</option
        >{/each}</select
    ></label
  >
  <label
    >Después<select aria-label="Captura posterior" bind:value={after}
      ><option value="">Elegir captura</option>{#each captures as c}<option
          value={c.id}>{c.comment || c.original.title}</option
        >{/each}</select
    ></label
  >
  {#if a && b}{#if comparable(a.original, b.original)}<div class="compare">
        <figure>
          <CaptureView capture={a} />
          <figcaption>Antes</figcaption>
        </figure>
        <figure>
          <CaptureView capture={b} />
          <figcaption>Después</figcaption>
        </figure>
      </div>{:else}<p transition:suave|global role="alert">
        Las capturas tienen distintas URL o dimensiones. Repite la captura con
        el mismo viewport antes de compararlas.
      </p>{/if}{/if}
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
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
  h2 {
    font-size: 0.9375rem;
  }
  article {
    border: 1px solid var(--linea);
    padding: 10px;
    border-radius: 8px;
    margin: 12px 0;
  }
  p,
  small {
    font-size: 0.75rem;
    overflow-wrap: anywhere;
  }
  label {
    display: block;
    font-size: 0.75rem;
    margin: 8px 0;
  }
  select,
  button {
    font: inherit;
    max-width: 100%;
    padding: 7px;
    border: 1px solid var(--linea);
    border-radius: 6px;
    background: var(--panel);
    color: inherit;
  }
  .compare {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  figure {
    margin: 0;
  }
  figcaption {
    font-size: 0.6875rem;
  }
</style>
