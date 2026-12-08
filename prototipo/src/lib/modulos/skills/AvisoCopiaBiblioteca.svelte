<script lang="ts">
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { nombreTipoSingular } from './catalogoModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import { AVISO_COPIA_DISTINTA, hallazgosDe, type RevisionCopia } from './seguridadBibliotecaModelo';

  let { copia, desinstalando, alDesinstalar, enPortada = false }: {
    copia: RevisionCopia;
    desinstalando: boolean;
    alDesinstalar: () => void;
    enPortada?: boolean;
  } = $props();

  let comparacion = $state<boolean | null>(null);
  let sinHuella = $state(false);
  const distinta = $derived(copia.distinta ?? comparacion);
  const hallazgos = $derived(hallazgosDe(copia.revision, 3));

  $effect(() => {
    const actual = copia;
    comparacion = null;
    sinHuella = false;
    if (actual.distinta !== null) return;
    if (!Object.keys(actual.hashes).length) {
      sinHuella = true;
      return;
    }
    let activa = true;
    void servicioInstalacion().compararCopia(actual).then(
      valor => { if (activa) comparacion = valor; },
      () => { if (activa) sinHuella = true; },
    );
    return () => { activa = false; };
  });
</script>

{#if copia.bloqueada || distinta}
  <div class="aviso-copia">
    <Tarjeta titulo={enPortada ? copia.nombre : undefined}>
      {#if copia.bloqueada}
        <strong>Coincide con un elemento bloqueado del catálogo</strong>
        <p class="nota">
          {#if copia.revision?.score != null}Puntuación {copia.revision.score}/100 · {/if}
          {#if copia.revision?.severity}Severidad {copia.revision.severity} · {/if}
          {copia.revision?.issueCount ?? 0} hallazgos · {nombreTipoSingular(copia.tipo)}
          {#if copia.origen} · {copia.origen}{/if}
        </p>
        {#if hallazgos.length}
          <ul>{#each hallazgos as hallazgo}<li>{hallazgo.titulo}</li>{/each}</ul>
        {:else if copia.revision?.issueCount}
          <p class="nota">El catálogo no incluye el detalle de los hallazgos.</p>
        {/if}
      {/if}
      {#if distinta}<p class="nota">{AVISO_COPIA_DISTINTA}</p>
      {:else if sinHuella}<p class="nota">No se pudo comparar la huella de esta copia.</p>{/if}
      {#if copia.bloqueada}
        <button type="button" class="b chico peligro" disabled={desinstalando}
          aria-label={`Desinstalar ${copia.nombre}`} onclick={alDesinstalar}>
          {desinstalando ? 'Moviendo a la Papelera…' : 'Desinstalar'}
        </button>
      {/if}
    </Tarjeta>
  </div>
{/if}

<style>
  .aviso-copia { min-width: 0; width: 100%; overflow-wrap: anywhere; }
  p, ul { margin: 4px 0; }
  ul { padding-inline-start: 18px; font-size: var(--f-sec); }
</style>
