<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import {
    servicioObjetivos,
    validarShaGit,
    type CasoMemoria,
  } from '$lib/servicios/objetivos';

  let {
    proyectoInicial = '',
    baseCommitInicial = '',
    alCerrar,
  }: {
    proyectoInicial?: string;
    baseCommitInicial?: string;
    alCerrar: () => void;
  } = $props();

  let proyecto = $state('');
  let baseCommit = $state('');
  $effect(() => {
    if (proyectoInicial) proyecto = proyectoInicial;
    if (baseCommitInicial) baseCommit = baseCommitInicial;
  });
  let consultando = $state(false);
  let casos = $state<CasoMemoria[] | null>(null);
  let error = $state<string | null>(null);

  async function consultar(e: SubmitEvent) {
    e.preventDefault();
    const p = proyecto.trim();
    const b = baseCommit.trim();

    if (!p) {
      error = 'Especifique el identificador de proyecto.';
      return;
    }
    if (!validarShaGit(b)) {
      error = 'El base commit debe ser un SHA-1 válido de 40 caracteres hexadecimales.';
      return;
    }

    consultando = true;
    error = null;
    casos = null;

    try {
      casos = await servicioObjetivos.memoria(p, b);
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      consultando = false;
    }
  }
</script>

<div class="modal-telon" role="dialog" aria-modal="true" aria-labelledby="mem-titulo">
  <div class="modal-caja">
    <div class="modal-cab">
      <div>
        <span class="mono">BASE DE CONOCIMIENTO</span>
        <h2 id="mem-titulo">Memoria de soluciones integradas</h2>
      </div>
      <button type="button" class="btn-ic" onclick={alCerrar} aria-label="Cerrar modal">
        <Icono nombre="cerrar" />
      </button>
    </div>

    <p class="modal-desc">
      Consulta las soluciones verificadas e integradas en la base Git del proyecto para reutilizar patrones validados.
    </p>

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{error}</span>
      </div>
    {/if}

    <form class="form-memoria" onsubmit={consultar}>
      <label class="campo">
        <span class="etiqueta">Identificador del proyecto:</span>
        <input
          type="text"
          placeholder="ej: mi-proyecto-web"
          bind:value={proyecto}
          disabled={consultando}
          required
        />
      </label>

      <label class="campo">
        <span class="etiqueta">Base commit Git (SHA-1 de 40 hex):</span>
        <input
          type="text"
          placeholder="0000000000000000000000000000000000000000"
          bind:value={baseCommit}
          disabled={consultando}
          pattern="[0-9a-fA-F]{40}"
          required
        />
      </label>

      <div class="acciones-form">
        <button
          type="submit"
          class="btn-pri"
          disabled={consultando || !proyecto.trim() || !baseCommit.trim()}
        >
          {consultando ? 'Consultando…' : 'Consultar memoria'}
        </button>
      </div>
    </form>

    <div class="resultado-memoria">
      {#if consultando}
        <div class="vacio">
          <Icono nombre="girando" clase="gira" />
          <p>Consultando soluciones verificadas…</p>
        </div>
      {:else if casos !== null}
        {#if casos.length === 0}
          <div class="vacio">
            <Icono nombre="libro" />
            <b>Sin soluciones previas en esta base</b>
            <p>No hay soluciones integradas registradas para el proyecto «{proyecto}» en el commit especificado.</p>
          </div>
        {:else}
          <ul class="lista-casos">
            {#each casos as caso, i (i)}
              <li class="item-caso">
                <strong>{caso.objetivo}</strong>
                <p class="criterio-caso">{caso.criterio}</p>
                <span class="mono">Misión: {caso.mision}</span>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </div>

    <div class="modal-pie">
      <button type="button" class="btn-sec" onclick={alCerrar}>Cerrar</button>
    </div>
  </div>
</div>

<style>
  .modal-telon {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    display: grid;
    place-items: center;
    padding: 20px;
    z-index: 1000;
  }
  .modal-caja {
    width: 100%;
    max-width: 600px;
    max-height: 85vh;
    overflow-y: auto;
    background: var(--bloque);
    border-radius: var(--r-lg);
    box-shadow: var(--sombra);
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    border: 1px solid var(--line-2);
  }
  .modal-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .modal-cab h2 {
    font-size: 18px;
    margin: 4px 0 0;
    color: var(--tx);
  }
  .modal-desc {
    margin: 0;
    font-size: 13.5px;
    color: var(--tx-2);
    line-height: 1.45;
  }
  .alerta.error {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    background: var(--ambar-bg);
    color: var(--ambar);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
  }
  .form-memoria {
    display: grid;
    gap: 12px;
  }
  .campo {
    display: grid;
    gap: 4px;
  }
  .etiqueta {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--tx);
  }
  input {
    width: 100%;
    height: 38px;
    padding: 0 12px;
    border-radius: 9px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
    font: 13.5px var(--sans);
  }
  input[pattern] {
    font-family: var(--mono);
    font-size: 12px;
  }
  .vacio {
    padding: 30px 20px;
    text-align: center;
    display: grid;
    place-items: center;
    gap: 8px;
    color: var(--tx-2);
  }
  .lista-casos {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 10px;
  }
  .item-caso {
    background: var(--bloque-2);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    padding: 12px;
    display: grid;
    gap: 4px;
  }
  .criterio-caso {
    margin: 0;
    font-size: 13px;
    color: var(--tx-2);
  }
  .modal-pie {
    display: flex;
    justify-content: flex-end;
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
  .btn-pri {
    height: 36px;
    padding: 0 16px;
    border-radius: 9px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 13px;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-sec {
    height: 34px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--bloque-2);
    border: 1px solid var(--line-2);
    color: var(--tx);
    font-weight: 600;
    font-size: 13px;
  }
  .btn-pri:disabled, .btn-sec:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
