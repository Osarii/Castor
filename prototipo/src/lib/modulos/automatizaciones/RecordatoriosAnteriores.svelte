<script lang="ts">
  import { automatizaciones } from './estado';
  import { plegable } from '$lib/ui/transicion';

  let confirmar = $state<string | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  async function cambiar(accion: () => Promise<void>) {
    ocupado = true;
    error = '';
    try { await accion(); confirmar = null; }
    catch (e) { error = String(e); }
    finally { ocupado = false; }
  }
</script>

{#if $automatizaciones.lista.length}
  <details use:plegable>
    <summary>Anteriores (recordatorios)</summary>
    {#each $automatizaciones.lista as a (a.id)}
      <section class="auto-bloque">
        <strong>{a.titulo}</strong>
        <div class="auto-controles">
          <button class="control-vista" disabled={ocupado} onclick={() => cambiar(() => automatizaciones.pausar(a.id))}>{a.pausada ? 'Reanudar' : 'Pausar'}</button>
          <button class="control-vista" disabled={ocupado} aria-expanded={confirmar === a.id} onclick={() => { confirmar = confirmar === a.id ? null : a.id; error = ''; }}>Borrar…</button>
        </div>
        {#if confirmar === a.id}
          <p>¿Borrar «{a.titulo}» y su historial?</p>
          <div class="auto-controles">
            <button class="control-vista auto-peligro" disabled={ocupado} onclick={() => cambiar(() => automatizaciones.borrar(a.id))}>Confirmar borrado</button>
            <button class="control-vista" disabled={ocupado} onclick={() => confirmar = null}>Conservar</button>
          </div>
        {/if}
      </section>
    {/each}
    {#if error || $automatizaciones.error}
      <p class="auto-error seleccionable" role="alert">{error || $automatizaciones.error}</p>
      {#if $automatizaciones.error}<button class="control-vista" disabled={ocupado} onclick={() => cambiar(automatizaciones.revisar)}>Reintentar</button>{/if}
    {/if}
  </details>
{/if}

<style>
  details { border-top:1px solid var(--linea); }
  summary { cursor:default; padding:9px 12px; color:var(--txt2); font-weight:600; }
  p { margin:0; }
</style>
