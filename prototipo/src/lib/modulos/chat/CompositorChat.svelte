<script lang="ts">
  // El envío que consume cuota requiere pulsar el botón Continuar.
  import Icono from '$lib/ui/Icono.svelte';

  let {
    deshabilitado = false,
    enviando = false,
    placeholder = 'Escribe qué quieres construir o consultar (ej. «crm para tienda de empanadas», «estado»)...',
    mostrarSugerencias = false,
    borrador = '',
    onEnviar,
  }: {
    deshabilitado?: boolean;
    enviando?: boolean;
    placeholder?: string;
    mostrarSugerencias?: boolean;
    borrador?: string;
    onEnviar: (texto: string) => Promise<boolean>;
  } = $props();

  let texto = $state('');
  let area: HTMLTextAreaElement | undefined = $state();
  $effect(() => { if (borrador) texto = borrador; });

  const sugerencias = [
    'crm para tienda de empanadas',
    'estado',
    'informe',
    'ayuda',
  ];

  async function enviar() {
    const limpio = texto.trim();
    if (!limpio || deshabilitado || enviando) return;
    if (await onEnviar(limpio)) texto = '';
    requestAnimationFrame(() => area?.focus());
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
    <div class="compositor-titulo"><Icono nombre="chat" /><span>Mensaje a Quimera</span></div>
    <label class="sr-only" for="compositor-chat-entrada">Mensaje para el orquestador</label>
    <textarea
      id="compositor-chat-entrada"
      bind:this={area}
      bind:value={texto}
      rows="2"
      disabled={deshabilitado || enviando}
      {placeholder}
    ></textarea>
    <div class="acciones">
      <span class="ayuda-teclado mono">Continuar consulta al agente y consume cuota.</span>
      <button
        type="submit"
        class="btn btn-pri"
        disabled={deshabilitado || enviando || !texto.trim()}
        aria-label="Continuar y enviar mensaje al agente"
      >
        {#if enviando}
          <Icono nombre="girando" clase="gira" />
          Procesando…
        {:else}
          <Icono nombre="enviar" />
          Continuar
        {/if}
      </button>
    </div>
  </form>
</div>

<style>
  .compositor-titulo { display:flex; align-items:center; gap:7px; font-size:.75rem; font-weight:600; color:var(--txt2); }
  .compositor-titulo :global(.ic) { width:15px; height:15px; color:var(--pri-t); }
  .acciones .btn { border-radius:999px; flex-shrink:0; }
  .ayuda-teclado { font-size:.625rem; line-height:1.5; }
  @media(max-width:480px) { .acciones { flex-wrap:wrap; } .acciones .btn { margin-left:auto; } }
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
    border-radius: 8px;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea);
    color: var(--txt2);
    font-size: 0.75rem;
    transition: background-color 0.2s, color 0.2s;
  }
  .chip:hover {
    background: var(--linea2);
    color: var(--txt);
  }
  .caja {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 16px;
    border-radius: var(--r-md);
    background: var(--campo);
    border: 1px solid var(--linea2);
    box-shadow: none;
  }
  .caja textarea {
    width: 100%;
    border: 0;
    background: transparent;
    resize: none;
    color: var(--txt);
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
    color: var(--txt3);
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
  }
  .caja:focus-within { outline: 2px solid var(--pri-t); outline-offset: 2px; }
  .caja textarea { min-height: 68px; }
</style>
