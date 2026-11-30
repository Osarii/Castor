<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    servicioObjetivos,
    type PropuestaDivision,
  } from '$lib/servicios/objetivos';

  let {
    objetivoId,
    tareaId,
    revision,
    alCerrar,
    alAplicar,
  }: {
    objetivoId: string;
    tareaId: string;
    revision: number;
    alCerrar: () => void;
    alAplicar: () => void;
  } = $props();

  let grupos = $state(2);
  let proponiendo = $state(false);
  let aplicando = $state(false);
  let propuesta = $state<PropuestaDivision | null>(null);
  let error = $state<string | null>(null);

  async function proponer() {
    proponiendo = true;
    error = null;
    propuesta = null;
    try {
      propuesta = await servicioObjetivos.proponerDivision(
        objetivoId,
        tareaId,
        revision,
        grupos,
      );
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      proponiendo = false;
    }
  }

  async function aplicar() {
    if (!propuesta) return;
    aplicando = true;
    error = null;
    try {
      await servicioObjetivos.aplicarDivision(
        objetivoId,
        tareaId,
        revision,
        propuesta.huella,
        propuesta.subtareas,
      );
      alAplicar();
      alCerrar();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      aplicando = false;
    }
  }
</script>

<Portal>
<div class="modal-telon" transition:suave|global role="dialog" tabindex="-1" use:focoDialogo={alCerrar} aria-modal="true" aria-labelledby="div-titulo">
  <div class="modal-caja">
    <div class="modal-cab">
      <div>
        <span class="mono">DIVISIÓN POR ALCANCE</span>
        <h2 id="div-titulo">Dividir tarea «{tareaId}»</h2>
      </div>
      <button type="button" class="btn-ic" onclick={alCerrar} aria-label="Cerrar modal">
        <Icono nombre="cerrar" />
      </button>
    </div>

    <p class="modal-desc">
      Divide una tarea grande en grupos de archivos independientes para ejecutar en etapas consecutivas.
      Cada etapa ejecuta pruebas completas y exige integrar su base antes de pasar a la siguiente.
    </p>

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{error}</span>
      </div>
    {/if}

    <form class="form-division" onsubmit={(e) => { e.preventDefault(); void proponer(); }}>
      <label class="campo">
        <span class="etiqueta">Grupos sugeridos (incluyendo cierre):</span>
        <input
          type="number"
          min="2"
          max="8"
          bind:value={grupos}
          disabled={proponiendo || aplicando}
          required
        />
      </label>

      <div class="acciones-form">
        <button
          type="submit"
          class="btn-sec"
          disabled={proponiendo || aplicando}
        >
          {proponiendo ? 'Calculando propuesta…' : 'Proponer división'}
        </button>
      </div>
    </form>

    {#if propuesta}
      <div class="propuesta-resultado" aria-live="polite">
        <div class="prop-cab">
          <span class="mono">HUELLA CRIPTOGRÁFICA</span>
          <code class="huella">{propuesta.huella}</code>
        </div>

        {#if propuesta.mensaje}
          <p class="prop-msg">{propuesta.mensaje}</p>
        {/if}

        {#if propuesta.subtareas?.length}
          <h3 class="prop-subt">Subtareas calculadas</h3>
          <ul class="lista-subtareas">
            {#each propuesta.subtareas as st (st.id)}
              <li>
                <strong>{st.id}</strong>
                <span class="mono">({st.archivos.length} archivos)</span>
                {#if st.archivos.length}
                  <ul class="lista-archivos">
                    {#each st.archivos as f (f)}
                      <li><code>{f}</code></li>
                    {/each}
                  </ul>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}

        {#if propuesta.archivos_para_el_cierre?.length}
          <p class="cierre-info">
            <strong>Archivos para el cierre:</strong>
            <code>{propuesta.archivos_para_el_cierre.join(', ')}</code>
          </p>
        {/if}

        <div class="prop-pie">
          <button
            type="button"
            class="btn-pri"
            disabled={aplicando}
            onclick={aplicar}
          >
            {aplicando ? 'Aplicando división…' : 'Aplicar división al plan'}
          </button>
          <button
            type="button"
            class="btn-sec"
            disabled={aplicando}
            onclick={alCerrar}
          >
            Cancelar
          </button>
        </div>
      </div>
    {/if}
  </div>
</div>
</Portal>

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
    max-height: 90vh;
    overflow-y: auto;
    background: var(--panel);
    border-radius: var(--r-lg);
    box-shadow: var(--sombra-panel);
    padding: 24px;
    display: grid;
    gap: 16px;
    border: 1px solid var(--linea2);
  }
  .modal-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .modal-cab h2 {
    font-size: 1.25rem;
    margin: 4px 0 0;
    color: var(--txt);
  }
  .modal-desc {
    margin: 0;
    font-size: 0.84375rem;
    color: var(--txt2);
    line-height: 1.45;
  }
  .alerta {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
  }
  .alerta.error {
    background: var(--atnf);
    color: var(--atn);
    border: 1px solid color-mix(in srgb, var(--atn) 25%, transparent);
  }
  .form-division {
    display: grid;
    gap: 12px;
  }
  .campo {
    display: grid;
    gap: 6px;
  }
  .etiqueta {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--txt);
  }
  input[type='number'] {
    width: 100%;
    height: 38px;
    padding: 0 12px;
    border-radius: 9px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
    font: 0.875rem var(--mono);
  }
  .propuesta-resultado {
    background: var(--panel);
    padding: 16px;
    border-radius: var(--r-md);
    border: 1px solid var(--linea);
    display: grid;
    gap: 12px;
  }
  .huella {
    font: 0.71875rem var(--mono);
    word-break: break-all;
    color: var(--pri-t);
  }
  .prop-subt {
    margin: 8px 0 4px;
    font-size: 0.875rem;
  }
  .lista-subtareas {
    margin: 0;
    padding-left: 20px;
    display: grid;
    gap: 8px;
  }
  .lista-archivos {
    margin: 4px 0 0;
    padding-left: 16px;
    font-size: 0.75rem;
    color: var(--txt2);
  }
  .prop-pie {
    display: flex;
    gap: 10px;
    margin-top: 8px;
  }
  .btn-pri {
    height: 36px;
    padding: 0 16px;
    border-radius: 9px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.8125rem;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-sec {
    height: 36px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
  }
  .btn-pri:disabled, .btn-sec:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
