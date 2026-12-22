<script lang="ts">
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { dependenciasProyecto, type PlanDependencias } from '$lib/servicios/dependencias';

  let { repo, revision = '', alAprobar }: {
    repo: string; revision?: string; alAprobar?: (commit: string) => void;
  } = $props();

  let oferta = $state<PlanDependencias | null>(null);
  let error = $state('');
  let ocupado = $state(false);
  let recarga = $state(0);

  const nombres = $derived([...new Set(oferta?.plan.pasos.map(paso => paso.ecosistema))].join(', '));
  const faltantes = $derived(oferta?.personalizado ? [] : oferta?.plan.faltantes ?? []);

  $effect(() => {
    const ruta = repo;
    void revision;
    void recarga;
    oferta = null;
    if (!ruta) return;
    let vigente = true;
    void dependenciasProyecto.plan(ruta).then(plan => {
      if (vigente) oferta = plan;
    }).catch(e => {
      if (vigente) error = String(e);
    });
    return () => { vigente = false; };
  });

  async function confirmar() {
    if (!oferta || ocupado || faltantes.length) return;
    const ruta = repo;
    ocupado = true;
    error = '';
    try {
      const commit = await dependenciasProyecto.confirmar(ruta, oferta.commit);
      if (repo === ruta) alAprobar?.(commit);
    } catch (e) {
      if (repo === ruta) error = String(e);
    } finally {
      ocupado = false;
      recarga += 1;
    }
  }

  function revisarOtraVez() {
    error = '';
    recarga += 1;
  }
</script>

{#if oferta?.aprobado}
  <p class="nota" role="status">Instalación de dependencias permitida{nombres ? ` (${nombres})` : ''}.</p>
{:else if oferta}
  <details use:plegable>
    <summary>Permitir instalar dependencias{nombres ? ` (${nombres})` : ''}</summary>
    <div class="plan">
      <p>Quimera instalará las dependencias en una copia aislada. {oferta.red ? 'La instalación tendrá acceso a internet.' : 'La instalación se hará sin acceso a internet.'}</p>
      <p>El permiso se guarda para este proyecto. Quimera te pedirá revisar los cambios al plan que puedan ejecutar código.</p>
      {#if oferta.requiere_revision}
        <p class="aviso">La instalación puede ejecutar código del proyecto o de sus dependencias.</p>
      {/if}
      {#if oferta.personalizado}
        <p>Este proyecto ya incluye los comandos en castor.json.</p>
      {:else}
        <p>Quimera guardará castor.json y actualizará .gitignore en un commit local.</p>
      {/if}
      <dl>
        {#each oferta.comandos as comando, indice}
          {@const paso = oferta.personalizado ? undefined : oferta.plan.pasos[indice]}
          <dt>{paso ? `${paso.ecosistema}${paso.carpeta ? ` · ${paso.carpeta}` : ''}` : 'Instalar'}</dt>
          <dd><code class="seleccionable">{comando}</code></dd>
          {#if paso}
            <dt>Pruebas</dt>
            <dd><code class="seleccionable">{paso.pruebas}</code></dd>
          {/if}
        {/each}
        {#each oferta.limpieza as comando}
          <dt>Limpiar</dt><dd><code class="seleccionable">{comando}</code></dd>
        {/each}
        {#if !oferta.personalizado}
          <dt>Ignorar en Git</dt><dd><code class="seleccionable">{oferta.plan.ignorar.join(' ')}</code></dd>
        {/if}
      </dl>
      <BotonPagina variante="suave" tamano="fila" onclick={confirmar} disabled={ocupado || !!faltantes.length}>
        {ocupado ? 'Guardando permiso…' : 'Permitir instalación'}
      </BotonPagina>
    </div>
  </details>
{/if}

{#if faltantes.length || error}
  <div class="mensaje">
    {#each faltantes as texto}<p role="alert">{texto}</p>{/each}
    {#if error}<p role="alert">{error}</p>{/if}
    <BotonPagina variante="suave" tamano="fila" onclick={revisarOtraVez}>Volver a revisar</BotonPagina>
  </div>
{/if}

<style>
  details, .mensaje, .nota { font-size:14px; }
  summary { display:flex; align-items:center; gap:8px; cursor:pointer; width:fit-content; color:var(--hoy-titulo); font:600 15px/1.35 var(--sans); }
  summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .plan { display:grid; justify-items:start; gap:8px; padding-block:10px; min-width:0; }
  .plan p, .nota, .mensaje p { margin:0; color:var(--txt2); line-height:1.45; }
  .plan .aviso, .mensaje p { color:var(--hoy-rojo-texto); }
  dl { margin:0; display:grid; gap:4px; min-width:0; }
  dt { color:var(--txt2); }
  dd { margin:0 0 4px; overflow-wrap:anywhere; }
  code { font:12px/1.45 var(--mono); }
  .mensaje { display:grid; gap:8px; justify-items:start; }
</style>
