<script lang="ts">
  import { alternarMovimiento, apertura } from '$lib/ui/movimiento';
  import { partesConRutas, recortarComandos, type SeccionInforme } from './importacionModelo';
  import ValorCopiableInforme from './ValorCopiableInforme.svelte';

  let { secciones, vacio }: { secciones: SeccionInforme[]; vacio: string } = $props();
  let expandido = $state(false);
  const recorte = $derived(recortarComandos(secciones, expandido));
  const lista = $props.id();
  const ultima = $derived(recorte.visibles.map(s => s.comandos.length > 0).lastIndexOf(true));
</script>

<div id={lista}>
  {#each recorte.visibles as seccion, indice}
    {#if seccion.puntos.length || seccion.comandos.length}
      <div class="seccion">
        {#if seccion.titulo}<h4>{seccion.titulo}</h4>{/if}
        {#each seccion.puntos as punto}
          <p class="seleccionable">{#each partesConRutas(punto) as parte}{#if parte.ruta}<ValorCopiableInforme valor={parte.texto} tipo="ruta" />{:else}{parte.texto}{/if}{/each}</p>
        {/each}
        {#if seccion.comandos.length}
          <ul class="comandos" aria-label={seccion.titulo ? `Comandos de ${seccion.titulo}` : 'Comandos'}>
            {#each seccion.comandos as comando}
              <li in:alternarMovimiento={{ ...apertura, dur: .12, durReducida: 0 }}><ValorCopiableInforme valor={comando} tipo="comando" /></li>
            {/each}
          </ul>
          {#if recorte.adicionales && indice === ultima}{@render alternar()}{/if}
        {/if}
      </div>
    {/if}
  {:else}
    <p>{vacio}</p>
  {/each}
</div>
{#snippet alternar()}
  <button class="control-vista" aria-expanded={expandido} aria-controls={lista}
    onclick={() => expandido = !expandido}>
    {expandido ? 'Mostrar menos' : `Mostrar ${recorte.adicionales} más`}
  </button>
{/snippet}

<style>
  .seccion + .seccion { margin-top:8px; padding-top:8px; border-top:1px solid var(--linea); }
  h4 { margin:0 0 4px; font-size:12px; }
  p { margin:0; white-space:pre-wrap; overflow-wrap:anywhere; }
  p + p { margin-top:3px; }
  .comandos { list-style:none; margin:3px 0 0; padding:3px 7px; background:var(--panel); border-inline-start:1px solid var(--linea2); }
  li { padding:2px 0; }
  button { margin-top:6px; }
</style>
