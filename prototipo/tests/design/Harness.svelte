<script lang="ts">
  import EditorElemento from "../../src/lib/modulos/design/EditorElemento.svelte";
  import ScreenshotEditor from "../../src/lib/modulos/design/ScreenshotEditor.svelte";
  import LodgePreview from "../../src/lib/modulos/design/LodgePreview.svelte";
  import CaptureGallery from "../../src/lib/modulos/design/CaptureGallery.svelte";
  import type {
    Snapshot,
    Element,
    Drawing,
    Capture,
  } from "../../src/lib/modulos/design/service";
  let editor = $state(false),
    enabled = $state(false),
    selected = $state<Element | null>(null),
    saved = $state(""),
    pedido = $state(""),
    fail = $state(false);
  const element: Element = {
    node: 1,
    parent: null,
    tag: "button",
    selector: "#save",
    attributes: { id: "save" },
    text: "Guardar",
    html: '<button id="save">Guardar</button>',
    rect: { x: 30, y: 30, width: 160, height: 50 },
    computed: { color: "rgb(0,0,0)" },
    inline: "",
  };
  const page: Snapshot = {
    session_id: "fixture",
    url: "http://localhost/example",
    title: "Proyecto de prueba",
    width: 700,
    height: 400,
    elements: [element],
    paint: [
      {
        node: 1,
        rect: element.rect,
        text: null,
        color: "#d3ddee",
        font_size: null,
      },
    ],
  };
  const captures: Capture[] = [
    {
      id: "before",
      project_id: "p",
      original: page,
      drawings: [],
      comment: "Antes",
    },
    {
      id: "after",
      project_id: "p",
      original: { ...page, width: 800 },
      drawings: [],
      comment: "Después incompatible",
    },
  ];
</script>

<button id="open-editor" onclick={() => (editor = true)}>Abrir editor</button
><label
  ><input id="fail" type="checkbox" bind:checked={fail} />Simular fallo de
  persistencia</label
>
<button id="toggle" aria-pressed={enabled} onclick={() => (enabled = !enabled)}
  >Design Mode</button
>
<div style="width:700px;height:400px">
  <LodgePreview {page} {enabled} {selected} onselect={(e) => (selected = e)} />
</div>
<output id="selection">{selected?.selector ?? "Sin selección"}</output>
<pre id="saved">{saved}</pre>
<div style="width:310px;padding:12px;background:var(--bloque)">
  <EditorElemento elemento={selected} bloqueado={false} bind:pedido
    alProbar={async (edicion) => !edicion ? null : Object.values(edicion.estilos).includes("incorrecto")
      ? { invalido: "font-size", estilos: {}, texto: null }
      : { texto: null, estilos: Object.fromEntries(Object.entries(edicion.estilos).map(([n, v]) => [n, { regla: "#save", iguales: 1, calculado: v }])) }}
    alGuardar={async (edicion) => { if (fail) return "No se pudo guardar"; saved = JSON.stringify(edicion.estilos); return null; }}
    alPedir={() => {}} alAnotar={() => {}} alPendiente={() => {}} />
</div>
<CaptureGallery {captures} ondelete={async () => {}} />
{#if editor}<ScreenshotEditor
    {page}
    onclose={() => (editor = false)}
    onsave={async (drawings: Drawing[], comment: string) => {
      if (fail) throw new Error("No se pudo guardar");
      saved = JSON.stringify({ drawings, comment });
    }}
  />{/if}
