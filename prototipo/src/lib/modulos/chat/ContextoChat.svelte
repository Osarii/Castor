<script lang="ts">
  import type { ValidacionContexto } from '$lib/servicios/chatQuimera';
  let { repo = $bindable(''), baseCommit = $bindable(''), archivosCodigoTexto = $bindable(''), archivosPruebasTexto = $bindable(''), carpetaDocs = $bindable(''), testCommand = $bindable(''), validacionConstruir, guardarContexto }: { repo: string; baseCommit: string; archivosCodigoTexto: string; archivosPruebasTexto: string; carpetaDocs: string; testCommand: string; validacionConstruir: ValidacionContexto; guardarContexto: () => void } = $props();
</script>
        <section class="contexto-panel" aria-label="Contexto del repositorio y alcance">
          <div class="ctx-grid">
            <label>
              <span>Repositorio</span>
              <input
                type="text"
                bind:value={repo}
                placeholder="/ruta/al/repositorio"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span>Commit base</span>
              <input
                type="text"
                bind:value={baseCommit}
                placeholder="SHA-1 de 40 caracteres"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span>Comando de pruebas</span>
              <input
                type="text"
                bind:value={testCommand}
                placeholder="bun test (por defecto cargo test)"
                onchange={guardarContexto}
              />
            </label>
            <label>
              <span>Carpeta de documentos</span>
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
              <span>Archivos de código, uno por línea. Hacen falta para construir.</span>
              <textarea
                rows="3"
                bind:value={archivosCodigoTexto}
                placeholder="src/crm/clientes.ts&#10;src/crm/pedidos.ts"
                onchange={guardarContexto}
              ></textarea>
            </label>
            <label>
              <span>Archivos de pruebas, uno por línea. Hacen falta para construir.</span>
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
              <div class="ctx-errores" role="alert">
                {#each validacionConstruir.errores as err (err)}
                  <span class="ctx-falta">
                    {err}
                  </span>
                {/each}
              </div>
            {:else}
              <span class="ctx-ok">Todo listo para construir y consultar.</span>
      {/if}
            <button type="button" class="control-vista" onclick={guardarContexto}>Guardar contexto</button>
          </div>
        </section>

<style>
  .contexto-panel { display:flex; flex-direction:column; gap:14px; padding:4px 2px; font-size:14px; }
  .ctx-grid, .ctx-rutas { display:grid; grid-template-columns:repeat(auto-fit, minmax(230px, 1fr)); gap:14px; }
  label { display:flex; flex-direction:column; gap:5px; color:var(--hoy-titulo); font-weight:600; }
  :is(input, textarea) { inline-size:100%; padding:9px 12px; border:0; border-radius:12px; background:var(--hoy-fila); color:var(--txt); font:15px/1.4 var(--sans); }
  :is(input, textarea)::placeholder { color:var(--txt2); opacity:1; }
  :is(input, textarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  textarea { resize:vertical; font-family:var(--mono); font-size:13px; }
  .ctx-ayuda { margin:0; color:var(--txt2); }
  .ctx-pie { display:flex; flex-wrap:wrap; align-items:flex-start; justify-content:space-between; gap:12px; }
  .ctx-errores { display:flex; flex:1; flex-direction:column; gap:4px; min-width:240px; }
  .ctx-falta { color:var(--hoy-rojo-texto); }
  .ctx-ok { color:var(--txt2); }
</style>
