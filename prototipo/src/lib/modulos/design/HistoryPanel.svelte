<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { command, type Operation } from "./service";
  let {
    project,
    operations,
    onchange,
  }: {
    project: string;
    operations: Operation[];
    onchange: () => Promise<void>;
  } = $props();
  let diff = $state(""),
    error = $state(""),
    pending = $state<string | null>(null),
    busy = $state(false);
  async function act(fn: () => Promise<void>) {
    busy = true;
    error = "";
    try {
      await fn();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<section aria-label="Historial de cambios">
  <h2>Historial</h2>
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
  {#each operations as operation}<article>
      <strong>{operation.summary}</strong>
      <p>
        {new Date(operation.created_at * 1000).toLocaleString()} · {operation.status}
      </p>
      <ul>
        {#each operation.files as file}<li><code>{file.path}</code></li>{/each}
      </ul>
      <button
        disabled={busy}
        onclick={() =>
          act(async () => {
            diff = await command(project, "operation_diff", {
              id: operation.id,
            });
          })}>Ver diferencias</button
      >
      {#if operation.status === "recorded"}<button
          disabled={busy}
          onclick={() => (pending = operation.id)}>Revertir</button
        >{:else if operation.status === "running"}<button
          disabled={busy}
          onclick={() =>
            act(async () => {
              await command(project, "operation_finish", {
                id: operation.id,
                verification: { status: "operator_closed", verified: false },
              });
              await onchange();
            })}>Cerrar registro interrumpido</button
        >{/if}
      <details use:plegable>
        <summary>Evidencia de verificación</summary>
        <pre>{JSON.stringify(operation.verification, null, 2)}</pre>
      </details>
    </article>{/each}
  {#if pending}<div transition:suave|global role="alert">
      <p>
        Se restaurarán los archivos de esta operación únicamente si conservan la
        versión registrada. Los cambios posteriores bloquean la reversión.
      </p>
      <button
        disabled={busy}
        onclick={() =>
          act(async () => {
            await command(project, "operation_revert", { id: pending });
            pending = null;
            await onchange();
          })}>Confirmar reversión</button
      ><button onclick={() => (pending = null)}>Cancelar</button>
    </div>{/if}
  {#if diff}<details use:plegable open>
      <summary>Diferencias de archivos</summary>
      <pre>{diff}</pre>
    </details>{/if}
  {#if !operations.length}<p>
      Las ejecuciones de Fiber registran aquí sus archivos y resultados.
    </p>{/if}
</section>

<style>
  h2 {
    font-size: 0.9375rem;
  }
  article {
    padding: 12px;
    border: 1px solid var(--linea);
    border-radius: 8px;
    margin: 10px 0;
  }
  button {
    font: inherit;
    background: var(--panel);
    color: inherit;
    border: 1px solid var(--linea);
    padding: 8px;
    border-radius: 6px;
    margin: 3px;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    max-height: 400px;
    overflow: auto;
    font-size: 0.6875rem;
  }
  p {
    font-size: 0.75rem;
  }
  ul {
    padding-left: 18px;
  }
  code {
    font-size: 0.6875rem;
  }
</style>
