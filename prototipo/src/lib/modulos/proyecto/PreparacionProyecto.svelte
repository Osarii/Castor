<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { preparacionProyecto, type EstadoPreparacion } from '$lib/servicios/preparacion';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';

  // Siempre sobre HEAD: es el commit base que el motor exige al lanzar la misión.
  let { repo, dependenciasLegadas = true }: { repo: string; dependenciasLegadas?: boolean } = $props();
  const enTauri = esEntornoTauri();
  let estado = $state<EstadoPreparacion | null>(null);
  let dependencias = $state(false);
  let error = $state('');
  let ocupado = $state(false);
  let revision = 0;

  async function cargar(ruta: string) {
    const actual = ++revision;
    if (!ruta || !enTauri) return;
    try {
      const res = await preparacionProyecto.estado(ruta);
      const sugerencia = res.presente || !dependenciasLegadas ? null : await preparacionProyecto.dependencias(ruta);
      if (revision === actual) {
        estado = sugerencia ?? res;
        dependencias = !!sugerencia;
      }
    } catch (e) {
      if (revision === actual) { estado = null; error = String(e); }
    }
  }

  $effect(() => {
    estado = null;
    error = '';
    void cargar(repo);
  });

  async function cambiar(aprobar: boolean) {
    const visto = estado;
    const ruta = repo;
    if (!visto?.hash) return;
    ocupado = true;
    error = '';
    try {
      // Se aprueban el commit y el hash que están en pantalla; si ya no coinciden, el backend lo rechaza.
      if (aprobar && dependencias) await preparacionProyecto.aprobarDependencias(ruta, visto.commit);
      else if (aprobar) await preparacionProyecto.aprobar(ruta, visto.commit, visto.hash);
      else await preparacionProyecto.revocar(ruta);
    } catch (e) { error = String(e); }
    await cargar(repo);
    ocupado = false;
  }
</script>

<svelte:window onfocus={() => void cargar(repo)} />

{#if estado?.presente && dependencias}
  <section class="preparacion" aria-label="Dependencias para la vista previa">
    <p>{estado.aprobado
      ? 'La instalación está aprobada para esta versión. Quimera descargará las dependencias en las copias aisladas cuando ejecutes la fase.'
      : 'Las copias de la fase empiezan sin las dependencias del proyecto. Aprueba su instalación para preparar la vista previa, o continúa sin esa captura.'}</p>
    {#each estado.preparacion as comando}<pre class="mono">{comando}</pre>{/each}
    <div>
      {#if estado.aprobado}<button type="button" class="control-vista" disabled={ocupado} onclick={() => void cambiar(false)}>Revocar aprobación</button>
      {:else}<button type="button" class="control-vista" disabled={ocupado} onclick={() => void cambiar(true)}>Aprobar instalación</button>{/if}
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
  </section>
{:else if estado?.presente}
  {#snippet detalle(preparacion: EstadoPreparacion)}
    <div class="detalle">
      <p>Commit base: <code class="mono">{preparacion.commit}</code></p>
      <p>{preparacion.aprobado ? 'Hash aprobado' : 'Hash por aprobar'}: <code class="mono">{preparacion.hash}</code></p>
      <p>Red durante instalación: <strong>{preparacion.red ? 'Sí' : 'No'}</strong> · Tiempo máximo: {preparacion.timeout_segundos} s</p>
      {#if preparacion.red}<p>Con red, los scripts de dependencias pueden leer archivos accesibles al sandbox y enviarlos fuera.</p>{/if}
      {#if preparacion.preparacion.length}<strong>Preparación</strong>{/if}
      {#each preparacion.preparacion as comando}<pre class="mono">{comando}</pre>{/each}
      {#if preparacion.limpieza.length}<strong>Limpieza (sin red)</strong>{/if}
      {#each preparacion.limpieza as comando}<pre class="mono">{comando}</pre>{/each}
      <div>
        {#if preparacion.aprobado}<button class="b" disabled={ocupado} onclick={() => void cambiar(false)}>Revocar</button>
        {:else}<button class="b primario" disabled={ocupado} onclick={() => void cambiar(true)}>Aprobar preparación</button>{/if}
      </div>
    </div>
  {/snippet}
  <section class="preparacion" aria-label="Preparación del entorno">
    <details use:plegable>
      <summary>
        <strong>Preparación del entorno</strong>
        <span class="pil" class:hecha={estado.aprobado} class:necesita={!estado.aprobado}>{estado.aprobado ? 'Aprobada' : 'Requiere aprobación'}</span>
        <span>{estado.red ? 'Con red' : 'Sin red'} · Ver comandos y hashes</span>
      </summary>
      {@render detalle(estado)}
    </details>
    {#if error}<p role="alert">{error}</p>{/if}
  </section>
{:else if error}
  <p role="alert">No se pudo leer la preparación: {error}</p>
{/if}

<style>
  .preparacion{border-bottom:1px solid var(--linea);padding:3px 4px;display:grid;gap:8px;color:var(--txt2)}
  summary{cursor:default;min-height:32px;align-content:center}
  summary strong{color:var(--txt)}
  .detalle{display:grid;gap:8px;min-width:0}
  details[open] .detalle{margin-top:8px}
  p{margin:0}.preparacion code{overflow-wrap:anywhere}/* bidi-override: los comandos se ven en el mismo orden en que se ejecutan. */
  pre{margin:0;white-space:pre-wrap;overflow-wrap:anywhere;color:var(--txt);user-select:text;direction:ltr;unicode-bidi:bidi-override}
  @media (any-pointer:coarse) { summary { min-height:44px; } }
</style>
