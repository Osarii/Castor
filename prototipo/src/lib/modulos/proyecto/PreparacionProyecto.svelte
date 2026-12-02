<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { preparacionProyecto, type EstadoPreparacion } from '$lib/servicios/preparacion';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';

  // Siempre sobre HEAD: es el commit base que el motor exige al lanzar la misión.
  let { repo }: { repo: string } = $props();
  const enTauri = esEntornoTauri();
  let estado = $state<EstadoPreparacion | null>(null);
  let error = $state('');
  let ocupado = $state(false);
  let revision = 0;

  async function cargar(ruta: string) {
    const actual = ++revision;
    if (!ruta || !enTauri) return;
    try {
      const res = await preparacionProyecto.estado(ruta);
      if (revision === actual) estado = res;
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
      if (aprobar) await preparacionProyecto.aprobar(ruta, visto.commit, visto.hash);
      else await preparacionProyecto.revocar(ruta);
    } catch (e) { error = String(e); }
    await cargar(repo);
    ocupado = false;
  }
</script>

<svelte:window onfocus={() => void cargar(repo)} />

{#if estado?.presente}
  <section class="preparacion" aria-label="Preparación del proyecto">
    <div class="cab"><strong>Preparación del worktree</strong><span class="pil">{estado.aprobado ? 'Aprobada' : 'Sin aprobar'}</span></div>
    <p>Commit base: <code class="mono">{estado.commit}</code></p>
    <p>{estado.aprobado ? 'Hash aprobado' : 'Hash por aprobar'}: <code class="mono">{estado.hash}</code></p>
    <p>Red durante instalación: <strong>{estado.red ? 'Sí' : 'No'}</strong> · Tiempo máximo: {estado.timeout_segundos} s</p>
    {#if estado.red}<p>Con red, los scripts de dependencias pueden leer archivos accesibles al sandbox y enviarlos fuera.</p>{/if}
    {#if estado.preparacion.length}<strong>Preparación</strong>{/if}
    {#each estado.preparacion as comando}<pre class="mono">{comando}</pre>{/each}
    {#if estado.limpieza.length}<strong>Limpieza (sin red)</strong>{/if}
    {#each estado.limpieza as comando}<pre class="mono">{comando}</pre>{/each}
    <div class="acciones">
      {#if estado.aprobado}<button class="b" disabled={ocupado} onclick={() => void cambiar(false)}>Revocar</button>
      {:else}<button class="b primario" disabled={ocupado} onclick={() => void cambiar(true)}>Aprobar</button>{/if}
    </div>
    {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
  </section>
{:else if error}
  <p transition:suave|global role="alert">No se pudo leer la preparación: {error}</p>
{/if}

<style>
  .preparacion{border:1px solid var(--linea);border-radius:8px;padding:12px;display:grid;gap:8px;margin-bottom:16px;color:var(--txt2)}
  .cab,.acciones{display:flex;align-items:center;gap:8px}.cab strong{color:var(--txt)}
  p{margin:0}.preparacion code{overflow-wrap:anywhere}/* bidi-override: los comandos se ven en el mismo orden en que se ejecutan. */
  pre{margin:0;white-space:pre-wrap;overflow-wrap:anywhere;color:var(--txt);user-select:text;direction:ltr;unicode-bidi:bidi-override}
</style>
