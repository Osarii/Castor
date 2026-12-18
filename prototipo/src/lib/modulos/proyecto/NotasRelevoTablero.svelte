<script lang="ts">
  import type { NotaRelevoFase } from '$lib/servicios/planVivo';
  import { nombreProveedor } from '../persistente/resumenFases';

  let { notas }: { notas: NotaRelevoFase[] } = $props();
  const formatoHora = new Intl.DateTimeFormat('es', { dateStyle: 'short', timeStyle: 'short' });
</script>

<section aria-label="Notas de los agentes">
  <h4>Notas de los agentes</h4>
  {#each notas as nota}
    {@const fecha = nota.hora_ms === null ? null : new Date(nota.hora_ms)}
    {@const horaValida = fecha && Number.isFinite(fecha.getTime()) ? fecha : null}
    <article>
      <p class="autor">
        {nota.agente ? nombreProveedor(nota.agente) : 'Agente sin identificar'}
        {#if horaValida}<time datetime={horaValida.toISOString()}>{formatoHora.format(horaValida)}</time>{/if}
      </p>
      <p class="texto">{nota.texto}</p>
    </article>
  {:else}
    <p class="autor">Todavía no hay notas.</p>
  {/each}
</section>

<style>
  h4, p { margin:0; }
  h4 { font-size:inherit; }
  article { margin-top:8px; }
  .autor { color:var(--txt2); font-size:var(--f-etiqueta); }
  time { display:block; }
  .texto { white-space:pre-wrap; overflow-wrap:anywhere; margin-top:4px; }
</style>
