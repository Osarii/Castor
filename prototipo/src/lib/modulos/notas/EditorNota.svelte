<script lang="ts">
  import { tick } from 'svelte';

  let { texto, alEditar, alSalir, onkeydown }: {
    texto: string;
    alEditar: (texto: string) => void;
    alSalir?: () => void;
    onkeydown?: (evento: KeyboardEvent) => void;
  } = $props();
  const corte = $derived(/\r?\n/u.exec(texto));
  const titulo = $derived(corte ? texto.slice(0, corte.index) : texto);
  const salto = $derived(corte?.[0] ?? '\n');
  const inicioCuerpo = $derived(titulo.length + salto.length);
  const cuerpo = $derived(corte ? texto.slice(inicioCuerpo) : '');
  let campoTitulo: HTMLTextAreaElement;
  let campoCuerpo: HTMLTextAreaElement;
  let campoActual: HTMLTextAreaElement | undefined;
  const atajos = 'Meta+Shift+D Control+Shift+D Escape';

  // Las versiones de WebKit sin field-sizing necesitan medir el texto al cambiar el ancho.
  function ajustarAltura(campo: HTMLTextAreaElement, _texto: string) {
    if (CSS.supports('field-sizing', 'content')) return;
    let ancho = 0;
    async function ajustar() {
      await tick();
      if (!campo.isConnected) return;
      campo.style.height = 'auto';
      campo.style.height = `${campo.scrollHeight + 1}px`;
    }
    const observador = new ResizeObserver(([entrada]) => {
      if (entrada.contentRect.width === ancho) return;
      ancho = entrada.contentRect.width;
      void ajustar();
    });
    observador.observe(campo);
    void document.fonts.ready.then(ajustar);
    return { update: ajustar, destroy: () => observador.disconnect() };
  }

  export function enfocar() { (campoActual ?? campoTitulo)?.focus(); }

  export function cursor() {
    return campoActual === campoCuerpo
      ? inicioCuerpo + campoCuerpo.selectionEnd
      : campoTitulo.selectionEnd;
  }

  export function textoParaInsertar() {
    return !corte && campoActual === campoCuerpo ? texto + salto : texto;
  }

  export function ubicar(posicion: number, enfocarCampo = false) {
    const enCuerpo = !!corte && posicion >= inicioCuerpo;
    const campo = enCuerpo ? campoCuerpo : campoTitulo;
    const cursor = enCuerpo ? posicion - inicioCuerpo : posicion;
    if (enfocarCampo) campo.focus();
    campo.setSelectionRange(cursor, cursor);
  }

  async function editarTitulo(evento: Event & { currentTarget: HTMLTextAreaElement }) {
    const campo = evento.currentTarget;
    const valor = campo.value;
    const posicion = campo.selectionEnd;
    alEditar(valor + (corte ? salto + cuerpo : ''));
    if (valor.includes('\n')) {
      await tick();
      campo.value = titulo;
      ubicar(posicion, true);
    }
  }

  async function teclaCuerpo(evento: KeyboardEvent) {
    if (evento.defaultPrevented || evento.isComposing || evento.key !== 'Backspace'
      || evento.metaKey || evento.ctrlKey || evento.altKey || evento.shiftKey
      || campoCuerpo.selectionStart !== 0 || campoCuerpo.selectionEnd !== 0) return;
    evento.preventDefault();
    const posicion = titulo.length;
    if (corte) alEditar(titulo + cuerpo);
    await tick();
    ubicar(posicion, true);
  }
</script>

<div class="hoja-nota">
  <textarea class="titulo" aria-label="Primera línea de la nota" placeholder="Sin título" rows="1"
    bind:this={campoTitulo} value={titulo} use:ajustarAltura={titulo} aria-keyshortcuts={atajos}
    onfocus={() => campoActual = campoTitulo} oninput={editarTitulo} onblur={alSalir} {onkeydown}></textarea>
  <textarea class="cuerpo" aria-label="Texto de la nota" placeholder="Escribí lo que querés recordar…" rows="5"
    bind:this={campoCuerpo} value={cuerpo} use:ajustarAltura={cuerpo} aria-keyshortcuts={atajos}
    onfocus={() => campoActual = campoCuerpo} oninput={e => alEditar(titulo + salto + e.currentTarget.value)}
    onblur={alSalir} onkeydown={e => { onkeydown?.(e); void teclaCuerpo(e); }}></textarea>
</div>

<style>
  .hoja-nota { display:grid; gap:16px; min-width:0; }
  textarea {
    display:block; box-sizing:border-box; inline-size:100%; field-sizing:content;
    padding:0; resize:none; overflow:hidden; border:0; background:transparent; color:var(--txt);
    overflow-wrap:anywhere; user-select:text;
  }
  textarea:focus { outline:0; }
  textarea:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:6px; border-radius:4px; }
  textarea::placeholder { color:var(--txt2); opacity:1; }
  .titulo { font:700 clamp(32px,5cqi,56px)/1.08 var(--titulo); padding-block-end:2px; letter-spacing:-.025em; color:var(--hoy-titulo); }
  .cuerpo { font:17px/1.65 var(--sans); min-block-size:12rem; }
</style>
