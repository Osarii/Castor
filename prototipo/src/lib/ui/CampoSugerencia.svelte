<!-- Portado de chatcn Inline Suggestion (chatcn.dev) -->
<script lang="ts">
  import { untrack } from 'svelte';
  import {
    claveDescarte,
    fantasmaRestante,
    fantasmaVisible,
  } from './campoSugerenciaModelo';

  let {
    value = $bindable(''),
    sugerencia,
    placeholder = '',
    disabled = false,
    readonly = false,
    required = false,
    id,
    'aria-label': ariaLabel,
    'aria-describedby': ariaDescribedby,
    alAceptar,
    alDescartar,
    alCambiarVisible,
    pista = true,
    maxAlto,
  }: {
    value?: string;
    sugerencia?: string;
    placeholder?: string;
    disabled?: boolean;
    readonly?: boolean;
    required?: boolean;
    id?: string;
    'aria-label'?: string;
    'aria-describedby'?: string;
    alAceptar?: (texto: string) => void;
    alDescartar?: (texto: string) => void;
    alCambiarVisible?: (visible: boolean) => void;
    pista?: boolean;
    maxAlto?: number | string;
  } = $props();

  let area = $state<HTMLTextAreaElement>();
  let enfocado = $state(false);
  let componiendo = $state(false);
  let cursorAlFinal = $state(true);
  let descartado = $state('');
  let ancla = $state('');
  let ultimaSugerencia: string | undefined;

  $effect.pre(() => {
    const actual = sugerencia;
    if (actual !== ultimaSugerencia) {
      ultimaSugerencia = actual;
      ancla = untrack(() => value);
    }
  });

  const fantasmaBase = $derived(fantasmaRestante(value, ancla, sugerencia));
  const fantasmaActivo = $derived(
    fantasmaVisible({
      fantasma: fantasmaBase,
      enfocado,
      deshabilitado: disabled,
      soloLectura: readonly,
      componiendo,
      cursorAlFinal,
      descartado,
      texto: value,
    }),
  );

  const estiloMaxAlto = $derived(
    maxAlto === undefined || maxAlto === ''
      ? undefined
      : `--max-alto: ${typeof maxAlto === 'number' ? `${maxAlto}px` : maxAlto};`,
  );

  function actualizarCursor() {
    if (!area) {
      cursorAlFinal = false;
      return;
    }
    const largo = area.value.length;
    cursorAlFinal = area.selectionStart === largo && area.selectionEnd === largo;
  }

  $effect(() => {
    if (!enfocado) return;
    const alCambiarSeleccion = () => actualizarCursor();
    document.addEventListener('selectionchange', alCambiarSeleccion);
    return () => document.removeEventListener('selectionchange', alCambiarSeleccion);
  });

  $effect(() => {
    alCambiarVisible?.(Boolean(fantasmaActivo));
  });

  function aceptar() {
    if (!area || !fantasmaActivo) return;
    const textoInsertado = fantasmaActivo;
    area.focus();
    const fin = area.value.length;
    area.setSelectionRange(fin, fin);
    let insertado = false;
    try {
      insertado =
        typeof document.execCommand === 'function' &&
        document.execCommand('insertText', false, textoInsertado);
    } catch {
      insertado = false;
    }
    if (!insertado) {
      area.setRangeText(textoInsertado, fin, fin, 'end');
      area.dispatchEvent(new Event('input', { bubbles: true }));
    }
    value = area.value;
    descartado = '';
    actualizarCursor();
    alAceptar?.(textoInsertado);
  }

  function descartar() {
    if (!fantasmaActivo) return;
    const textoDescartado = fantasmaActivo;
    descartado = claveDescarte(value, fantasmaBase);
    alDescartar?.(textoDescartado);
  }

  function alTecla(evento: KeyboardEvent) {
    if (componiendo || evento.isComposing) return;
    if (
      evento.key === 'Tab' &&
      !evento.shiftKey &&
      !evento.ctrlKey &&
      !evento.metaKey &&
      !evento.altKey &&
      fantasmaActivo
    ) {
      evento.preventDefault();
      aceptar();
      return;
    }
    if (evento.key === 'Escape' && fantasmaActivo) {
      evento.preventDefault();
      evento.stopPropagation();
      descartar();
    }
  }
</script>

<div
  class="campo-sugerencia"
  class:con-max-alto={Boolean(estiloMaxAlto)}
  class:deshabilitado={disabled}
  style={estiloMaxAlto}
>
  <div class="campo-rejilla">
    <div class="espejo" aria-hidden="true">
      <span class="espejo-escrito"
        >{value}{#if !fantasmaActivo && (!value || value.endsWith('\n'))}{'\u200b'}{/if}</span
      >{#if fantasmaActivo}<span class="espejo-fantasma">{fantasmaActivo}</span>{#if pista}<span
            class="espejo-tab">Tab</span
          >{/if}{/if}
    </div>
    <textarea
      bind:this={area}
      bind:value
      {id}
      rows={1}
      {placeholder}
      {disabled}
      {readonly}
      {required}
      aria-label={ariaLabel}
      aria-describedby={ariaDescribedby}
      onfocus={() => {
        enfocado = true;
        actualizarCursor();
      }}
      onblur={() => {
        enfocado = false;
      }}
      oninput={() => {
        actualizarCursor();
      }}
      onkeyup={() => {
        actualizarCursor();
      }}
      onmouseup={() => {
        actualizarCursor();
      }}
      oncompositionstart={() => {
        componiendo = true;
      }}
      oncompositionend={() => {
        componiendo = false;
        actualizarCursor();
      }}
      onkeydown={alTecla}
    ></textarea>
  </div>
  <span class="solo-lector" aria-live="polite" aria-atomic="true">
    {#if fantasmaActivo}Sugerencia: {fantasmaActivo}. Presiona Tab para aceptarla.{/if}
  </span>
</div>

<style>
  .campo-sugerencia {
    position: relative;
    width: 100%;
    min-width: 0;
    max-width: 100%;
    box-sizing: border-box;
    border: 1px solid var(--linea2);
    border-radius: var(--r-control);
    background: var(--campo);
    color: var(--txt);
    overflow-x: hidden;
  }
  .campo-sugerencia.con-max-alto {
    max-height: var(--max-alto);
    overflow-y: auto;
  }
  .campo-sugerencia.deshabilitado {
    opacity: .55;
  }
  .campo-sugerencia:focus-within {
    border-color: var(--focus-line);
  }
  .campo-sugerencia:has(textarea:focus-visible) {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }
  .campo-rejilla {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    width: 100%;
    min-width: 0;
  }
  .espejo,
  textarea {
    grid-column: 1 / 2;
    grid-row: 1 / 2;
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    margin: 0;
    border: 0;
    padding: 12px 14px;
    font-family: var(--sans);
    font-size: 0.9375rem;
    line-height: 1.5rem;
    font-weight: 400;
    letter-spacing: normal;
    white-space: pre-wrap;
    overflow-wrap: break-word;
    word-break: break-word;
  }
  .espejo {
    pointer-events: none;
    user-select: none;
    -webkit-user-select: none;
    color: transparent;
  }
  .espejo-escrito {
    color: transparent;
  }
  .espejo-fantasma {
    color: var(--txt3);
  }
  .espejo-tab {
    display: inline-block;
    margin-left: 6px;
    padding: 0 5px;
    border: 1px solid var(--linea2);
    border-radius: 4px;
    background: var(--panel);
    color: var(--txt2);
    font-family: var(--mono);
    font-size: 0.6875rem;
    line-height: 1.35;
    vertical-align: baseline;
  }
  textarea {
    border-radius: 0;
    background: transparent;
    color: var(--txt);
    resize: none;
    overflow: hidden;
    outline: none;
    box-shadow: none;
    appearance: none;
    -webkit-appearance: none;
  }
  textarea:disabled {
    opacity: 1;
  }
  textarea:focus-visible {
    outline: none;
  }
  .solo-lector {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
