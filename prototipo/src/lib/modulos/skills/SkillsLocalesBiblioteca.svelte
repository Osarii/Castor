<script lang="ts">
  import { untrack } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { formatearBytes } from './catalogoModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import {
    cambiosActivarTodas, filasSkillsLocales, type CambioSkillLocal, type RespuestaSkillsLocales,
  } from './skillsLocalesModelo';

  let { proyectoId, repo, visible, enTauri }: {
    proyectoId: string | null;
    repo: string | null;
    visible: boolean;
    enTauri: boolean;
  } = $props();

  let respuesta = $state<RespuestaSkillsLocales | null>(null);
  let cargando = $state(false);
  let error = $state('');
  let confirmarTodas = $state(false);
  let turno = 0;
  const actual = $derived(respuesta?.proyectoId === proyectoId ? respuesta : null);
  const filas = $derived(actual ? filasSkillsLocales(actual) : []);
  const todas = $derived(actual ? cambiosActivarTodas(actual) : []);

  async function cargar(id: string | null, ruta: string | null, cambios?: CambioSkillLocal[]) {
    const solicitud = ++turno;
    cargando = true;
    error = '';
    confirmarTodas = false;
    try {
      const datos = await servicioInstalacion().consultarSkillsLocales(id, ruta, cambios);
      if (turno === solicitud && proyectoId === id && repo === ruta) respuesta = datos;
    } catch (e) {
      if (turno === solicitud && proyectoId === id && repo === ruta) {
        error = limpiarErrorBiblioteca(e, 'No se pudo consultar la selección de skills locales.');
      }
    } finally {
      if (turno === solicitud) cargando = false;
    }
  }

  $effect(() => {
    const id = proyectoId;
    const ruta = repo;
    if (enTauri) untrack(() => {
      respuesta = null;
      void cargar(id, ruta);
    });
  });
</script>

{#if visible}
  <section class="locales" aria-labelledby="titulo-skills-locales" aria-busy={cargando}>
    <header class="encabezado">
      <div>
        <h3 id="titulo-skills-locales">Skills detectadas en este equipo</h3>
        {#if actual}
          <p class="nota" role="status">{actual.skills.length} detectadas · {actual.activas.length} activas en este proyecto</p>
        {/if}
      </div>
      {#if enTauri}
        <div class="acciones">
          <button class="b chico" type="button" disabled={cargando} onclick={() => cargar(proyectoId, repo)}>Volver a buscar</button>
          <button class="b chico" type="button" disabled={cargando || !proyectoId || !todas.length}
            onclick={() => { confirmarTodas = true; }}>Activar todas</button>
        </div>
      {/if}
    </header>
    {#if !enTauri}
      <p class="nota">La detección está disponible en la aplicación de escritorio.</p>
    {:else}
      {#if actual}
        <p class="nota">Las skills activadas se entregan solo al implementador de {actual.agentes.join(', ')}. Quimera usa una copia verificada del contenido que activaste.</p>
      {/if}
      {#if !proyectoId}
        <p class="nota">Selecciona un proyecto para activar las skills que quieras usar.</p>
      {/if}
      {#if error}<p class="banda" role="alert">{error}</p>{/if}
      {#if cargando}<p class="nota" role="status">Consultando skills locales…</p>{/if}
      {#if confirmarTodas}
        <div class="banda aviso">
          <p>Se copiarán {todas.length} skills disponibles al proyecto. Sus instrucciones y archivos quedarán al alcance del implementador. Confirma solo si confías en su contenido.</p>
          <div class="acciones">
            <button class="b chico fantasma" type="button" onclick={() => { confirmarTodas = false; }}>Cancelar</button>
            <button class="b chico primario" type="button" onclick={() => cargar(proyectoId, repo, todas)}>Confirmar activación</button>
          </div>
        </div>
      {/if}
      {#if actual && !filas.length}
        <p class="nota">No se encontraron skills disponibles.</p>
      {:else if filas.length}
        <ul class="lista">
          {#each filas as { name, skill, activa } (name)}
            <li>
              <div class="datos">
                <strong>{name}</strong>
                {#if skill?.description}<p>{skill.description}</p>{/if}
                <p class="nota">{skill ? skill.origenes.join(' · ') : activa?.origen}
                  {#if skill} · {formatearBytes(skill.bytesTotales)}{/if}
                </p>
                {#if skill?.conflicto}<p class="nota aviso-texto">Hay varias versiones con este nombre en las raíces detectadas.</p>{/if}
                {#if activa && activa.sha256Total !== skill?.sha256Total}
                  <p class="nota aviso-texto">Sigue activa la copia aprobada anteriormente. Apágala para retirarla.</p>
                {/if}
              </div>
              <label>
                <input type="checkbox" role="switch" checked={!!activa}
                  aria-label={`Disponible para los agentes de este proyecto: ${name}`}
                  disabled={cargando || !proyectoId || (!activa && (!skill || skill.conflicto))}
                  onchange={(e) => {
                    // El interruptor refleja el estado guardado incluso si falla la operación.
                    e.currentTarget.checked = !!activa;
                    void cargar(proyectoId, repo, [{ name, sha256Total: activa ? null : skill?.sha256Total ?? null }]);
                  }} />
                Disponible para los agentes de este proyecto
              </label>
            </li>
          {/each}
        </ul>
      {/if}
      {#if actual?.problemas.length}
        <details use:plegable>
          <summary>Problemas de lectura ({actual.problemas.length})</summary>
          <ul>{#each actual.problemas as problema}<li class="nota">{problema}</li>{/each}</ul>
        </details>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .locales { display: grid; gap: 0.75rem; min-width: 0; }
  .encabezado, .acciones, .lista > li {
    display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 0.5rem 1rem;
  }
  h3, p { margin: 0; overflow-wrap: anywhere; }
  .lista { list-style: none; padding: 0; margin: 0; border: 1px solid var(--linea); border-radius: var(--r-md); }
  .lista > li { padding: 0.75rem; }
  .lista > li + li { border-top: 1px solid var(--linea); }
  .datos { display: grid; gap: 0.2rem; flex: 1 1 20rem; min-width: 0; overflow-wrap: anywhere; }
  label { display: flex; align-items: center; gap: 0.45rem; font-size: var(--f-sec); color: var(--txt2); }
  summary { cursor: pointer; }
</style>
