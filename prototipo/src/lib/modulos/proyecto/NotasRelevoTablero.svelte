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
      {#each nota.texto.split(/^#{1,6}[ \t]+(.+)$/m) as parte, i}
        {#if i % 2}<strong>{parte}</strong>
        {:else if parte.trim()}<p class="texto">{parte.trim()}</p>{/if}
      {/each}
    </article>
  {:else}
    <p class="autor">Todavía no hay notas.</p>
  {/each}
</section>

<style>
  h4, p { margin:0; }
  h4 { color:var(--hoy-titulo); font:600 14px var(--sans); letter-spacing:0; }
  article { margin-top:8px; }
  .autor { color:var(--txt2); font-size:14px; }
  time, strong { display:block; }
  strong { margin-top:8px; font-size:14px; }
  .texto { white-space:pre-wrap; overflow-wrap:anywhere; margin-top:4px; }
</style>
