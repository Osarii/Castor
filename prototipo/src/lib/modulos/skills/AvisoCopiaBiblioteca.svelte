<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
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
  <div class="aviso-copia" class:bloqueada={copia.bloqueada}>
    <div class="texto">
      {#if enPortada}<strong class="nombre">{copia.nombre}</strong>{/if}
      {#if copia.bloqueada}
        <strong class="alerta"><Icono nombre="candado" tamano={15} /> Coincide con un elemento bloqueado del catálogo</strong>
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
    </div>
    {#if copia.bloqueada}
      <div class="accion">
        <BotonPagina variante="suave" tamano="fila" disabled={desinstalando}
          aria-label={`Desinstalar ${copia.nombre}`} onclick={alDesinstalar}>
          {desinstalando ? 'Moviendo a la Papelera…' : 'Desinstalar'}
        </BotonPagina>
      </div>
    {/if}
  </div>
{/if}

<style>
  .aviso-copia { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; min-width: 0; width: 100%; padding: 10px 14px; border-radius: 12px; background: var(--hoy-fila); overflow-wrap: anywhere; font-size: 13px; }
  .texto { display: grid; gap: 4px; flex: 1 1 16rem; min-width: 0; }
  .nombre { font-size: 15px; font-weight: 600; color: var(--txt); }
  .alerta { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); font-weight: 600; font-size: 14px; }
  .nota { margin: 0; color: var(--txt2); font-size: 13px; line-height: 1.45; }
  ul { margin: 2px 0 0; padding-inline-start: 18px; font-size: 13px; color: var(--txt2); }
  .accion { flex: none; }
</style>
