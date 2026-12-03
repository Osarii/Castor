<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import type { ValidacionContexto } from '$lib/servicios/chatQuimera';
  let { abierto = $bindable(false), repo = $bindable(''), baseCommit = $bindable(''), archivosCodigoTexto = $bindable(''), archivosPruebasTexto = $bindable(''), carpetaDocs = $bindable(''), testCommand = $bindable(''), validacionConstruir, guardarContexto }: { abierto: boolean; repo: string; baseCommit: string; archivosCodigoTexto: string; archivosPruebasTexto: string; carpetaDocs: string; testCommand: string; validacionConstruir: ValidacionContexto; guardarContexto: () => void } = $props();
</script>
<button type="button" class="contexto-toggle" aria-expanded={abierto} onclick={() => abierto = !abierto}>Contexto y alcance</button>
{#if abierto}
        <section transition:suave class="tarjeta contexto-panel" aria-label="Contexto del repositorio y alcance">
          <div class="ctx-grid">
            <label>
              <span class="mono">REPOSITORIO (repo)</span>
              <input
                type="text"
                bind:value={repo}
                placeholder="/ruta/al/repositorio"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">COMMIT BASE (base_commit)</span>
              <input
                type="text"
                bind:value={baseCommit}
                placeholder="SHA-1 de 40 caracteres"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">COMANDO DE PRUEBAS (test_command)</span>
              <input
                type="text"
                bind:value={testCommand}
                placeholder="bun test (por defecto cargo test)"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span class="mono">CARPETA DE DOCUMENTOS (carpeta_docs)</span>
              <input
                type="text"
                bind:value={carpetaDocs}
                placeholder="docs/fases"
                onchange={guardarContexto}
              />
            </label>
          </div>

          <div class="ctx-rutas">
            <label>
              <span class="mono">ARCHIVOS DE CÓDIGO (uno por línea · obligatorio para construir)</span>
              <textarea
                rows="3"
                bind:value={archivosCodigoTexto}
                placeholder="src/crm/clientes.ts&#10;src/crm/pedidos.ts"
                onchange={guardarContexto}
              ></textarea>
            </label>
            <label>
              <span class="mono">ARCHIVOS DE PRUEBAS (uno por línea · obligatorio para construir)</span>
              <textarea
                rows="3"
                bind:value={archivosPruebasTexto}
                placeholder="tests/crm/clientes.test.ts"
                onchange={guardarContexto}
              ></textarea>
            </label>
          </div>

          <p class="ctx-ayuda">
            Rutas exactas relativas al repositorio dentro de <code>src/</code>, <code>tests/</code>,
            <code>workflows/</code> o <code>docs/</code> (sin comodines ni rutas repetidas entre código y pruebas).
          </p>

          <div class="ctx-pie">
            {#if !validacionConstruir.ok}
              <div transition:suave|global class="ctx-errores" role="alert">
                {#each validacionConstruir.errores as err (err)}
                  <span class="ctx-falta">
                    <Icono nombre="alerta" />
                    {err}
                  </span>
                {/each}
              </div>
            {:else}
              <span class="ctx-ok mono">Contexto y alcance listos para construir y consultar.</span>
      {/if}
            <button type="button" class="b" onclick={guardarContexto}>Guardar contexto</button>
          </div>
        </section>
{/if}

<style>
.contexto-toggle{align-self:flex-start;font-size: 0.75rem;color:var(--txt3);padding:3px 6px}.contexto-toggle:hover{color:var(--txt)}
  .contexto-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
  }
  .ctx-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
    gap: 10px;
  }
  .ctx-rutas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 10px;
  }
  .ctx-grid label,
  .ctx-rutas label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ctx-grid label span,
  .ctx-rutas label span {
    color: var(--txt3);
  }
  .ctx-grid input,
  .ctx-rutas textarea {
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
    font: inherit;
  }
  .ctx-rutas textarea {
    resize: vertical;
    font-family: var(--mono);
    font-size: 0.75rem;
    line-height: 1.45;
  }
  .ctx-ayuda {
    margin: 0;
    font-size: 0.75rem;
    color: var(--txt3);
  }
  .ctx-ayuda code {
    font-family: var(--mono);
  }
  .ctx-pie {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .ctx-errores {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
    min-width: 240px;
  }
  .ctx-falta {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--atn);
    font-size: 0.78125rem;
  }
  .ctx-ok {
    color: var(--pri-t);
  }
</style>
