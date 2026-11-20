<script lang="ts">
  // Compositor accesible del chat: Enter envía, Shift+Enter inserta salto de línea.
  import Icono from '$lib/ui/Icono.svelte';

  let {
    deshabilitado = false,
    enviando = false,
    placeholder = 'Escribe qué quieres construir o consultar (ej. «crm para tienda de empanadas», «estado»)...',
    mostrarSugerencias = false,
    onEnviar,
  }: {
    deshabilitado?: boolean;
    enviando?: boolean;
    placeholder?: string;
    mostrarSugerencias?: boolean;
    onEnviar: (texto: string) => Promise<void>;
  } = $props();

  let texto = $state('');
  let area: HTMLTextAreaElement | undefined = $state();

  const sugerencias = [
    'crm para tienda de empanadas',
    'estado',
    'informe',
    'ayuda',
  ];

  async function enviar() {
    const limpio = texto.trim();
    if (!limpio || deshabilitado || enviando) return;
    texto = '';
    await onEnviar(limpio);
    requestAnimationFrame(() => area?.focus());
  }

  function alPresionarTecla(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      void enviar();
    }
  }

  function aplicarSugerencia(s: string) {
    texto = s;
    requestAnimationFrame(() => area?.focus());
  }
</script>

<div class="compositor">
  {#if mostrarSugerencias && !deshabilitado}
    <div class="sugerencias" aria-label="Ejemplos rápidos">
      {#each sugerencias as s (s)}
        <button type="button" class="chip" onclick={() => aplicarSugerencia(s)}>
          {s}
        </button>
      {/each}
    </div>
  {/if}

  <form
    class="caja"
    onsubmit={(e) => {
      e.preventDefault();
      void enviar();
    }}
  >
    <label class="sr-only" for="compositor-chat-entrada">Mensaje para el orquestador</label>
    <textarea
      id="compositor-chat-entrada"
      bind:this={area}
      bind:value={texto}
      rows="2"
      disabled={deshabilitado || enviando}
      {placeholder}
      onkeydown={alPresionarTecla}
    ></textarea>
    <div class="acciones">
      <span class="ayuda-teclado mono">Enter envía · Shift+Enter nueva línea</span>
      <button
        type="submit"
        class="btn btn-pri"
        disabled={deshabilitado || enviando || !texto.trim()}
        aria-label="Enviar mensaje"
      >
        {#if enviando}
          <Icono nombre="girando" clase="gira" />
          Procesando…
        {:else}
          <Icono nombre="enviar" />
          Enviar
        {/if}
      </button>
    </div>
  </form>
</div>

<style>
  .compositor {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .sugerencias {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    padding: 5px 10px;
    border-radius: 999px;
    background: var(--bloque-2);
    box-shadow: inset 0 0 0 1px var(--line);
    color: var(--tx-2);
    font-size: 12px;
    transition: background-color 0.2s, color 0.2s;
  }
  .chip:hover {
    background: var(--line-2);
    color: var(--tx);
  }
  .caja {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--bloque);
    box-shadow: var(--sombra-blq), 0 0 0 1px var(--line-2);
  }
  .caja textarea {
    width: 100%;
    border: 0;
    background: transparent;
    resize: none;
    color: var(--tx);
    font: inherit;
    line-height: 1.45;
    outline: none;
  }
  .caja textarea:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
  .acciones {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .ayuda-teclado {
    color: var(--tx-3);
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
  }
</style>
