<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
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
  {#if error}<p role="alert">{error}</p>{/if}
  {#each operations as operation}<article>
      <strong>{operation.summary}</strong>
      <p>
        {new Date(operation.created_at * 1000).toLocaleString("es-CR")} · {operation.status}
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
        <p>La comprobación de esta operación quedó guardada junto con sus cambios.</p>
      </details>
    </article>{/each}
  {#if pending}<div role="alert">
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
      Todavía no hay cambios aplicados desde Diseño.
    </p>{/if}
</section>

<style>
  ul { margin:4px 0; padding:0; list-style:none; }
  article > button { margin-inline-start:-12px; }
  pre { max-height:400px; overflow:auto; }
  p[role='alert'] { color:var(--hoy-rojo-texto); }
</style>
