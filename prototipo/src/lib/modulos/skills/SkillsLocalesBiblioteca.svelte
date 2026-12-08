<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import AvisoCopiaBiblioteca from './AvisoCopiaBiblioteca.svelte';
  import { nombreTipoSingular } from './catalogoModelo';
  import type { RevisionCopia } from './seguridadBibliotecaModelo';
  import MenuBiblioteca from './MenuBiblioteca.svelte';
  import { untrack } from 'svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { formatearBytes } from './catalogoModelo';
  import { servicioInstalacion } from './instalacionServicio';
  import {
    cambiosActivarTodas, filasSkillsLocales, type CambioSkillLocal, type RespuestaSkillsLocales,
  } from './skillsLocalesModelo';

  let { proyectoId, repo, visible, enTauri, totalDetectadas = $bindable(), revisiones = $bindable([]), desinstalando, revisionLocales, alDesinstalar }: {
    proyectoId: string | null;
    repo: string | null;
    visible: boolean;
    enTauri: boolean;
    totalDetectadas?: number;
    revisiones?: RevisionCopia[];
    desinstalando: boolean;
    revisionLocales: number;
    alDesinstalar: (id: string) => void;
  } = $props();

  let respuesta = $state<RespuestaSkillsLocales | null>(null);
  let cargando = $state(false);
  let error = $state('');
  let confirmarTodas = $state(false);
  let turno = 0;
  const actual = $derived(respuesta?.proyectoId === proyectoId ? respuesta : null);
  const filas = $derived(actual ? filasSkillsLocales(actual) : []);
  const todas = $derived(actual ? cambiosActivarTodas(actual) : []);

  $effect(() => {
    totalDetectadas = actual ? actual.skills.length + (actual.seguridad?.archivosTexto.length ?? 0) : undefined;
    revisiones = actual?.seguridad?.revisiones ?? [];
  });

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
    revisionLocales;
    if (enTauri) untrack(() => {
      if (respuesta?.proyectoId !== id) respuesta = null;
      void cargar(id, ruta);
    });
  });
</script>

{#if visible}
  <PaginaHerramienta cabeceraLocal titulo="Skills locales" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Detectadas" valor={totalDetectadas} />
      <TarjetaMetrica etiqueta="Activas en el proyecto" valor={proyectoId ? actual?.activas.length : null} />
      <TarjetaMetrica etiqueta="Problemas de lectura" valor={actual?.problemas.length} />
    {/snippet}
  <section class="locales" aria-label="Skills detectadas en este equipo" aria-busy={cargando}>
      {#if enTauri}
        <div class="acciones">
          <button class="b chico" type="button" disabled={cargando} onclick={() => cargar(proyectoId, repo)}>Volver a buscar</button>
          <button class="b chico" type="button" disabled={cargando || !proyectoId || !todas.length}
            onclick={() => { confirmarTodas = true; }}>Activar todas</button>
        </div>
      {/if}
    {#if !enTauri}
      <Tarjeta><EstadoVacio icono="panel" titulo="Detección disponible en Quimera de escritorio" /></Tarjeta>
    {:else}
      {#if actual}
        <ComoFunciona><p>Las skills activadas se entregan solo al implementador de {actual.agentes.join(', ')}. Quimera usa una copia verificada del contenido que activaste.</p></ComoFunciona>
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
        <Tarjeta><EstadoVacio icono="buscar" titulo="No se encontraron skills locales">
          <button class="control-vista" disabled={cargando} onclick={() => cargar(proyectoId, repo)}>Volver a buscar</button>
        </EstadoVacio></Tarjeta>
      {:else if filas.length}
        <Tarjeta titulo="Inventario del equipo">
        <ul class="lista-inventario">
          {#each filas as { name, skill, activa } (name)}
            {@const copias = actual?.seguridad?.revisiones.filter(copia => copia.tipo === 'skills' && copia.nombre.toLowerCase() === name.toLowerCase()) ?? []}
            <li>
              <div class="datos">
                <div class="titulo-local"><strong>{name}</strong>
                  <span class={`pil ${activa ? 'trabajando' : skill?.conflicto ? 'error' : 'necesita'}`}>
                    {activa ? 'Activa' : skill?.conflicto ? 'Versiones en conflicto' : 'Pendiente de activación'}
                  </span>
                </div>
                {#if skill?.description}<p>{skill.description}</p>{/if}
                <p class="nota">{skill ? skill.origenes.join(' · ') : activa?.origen}
                  {#if skill} · {formatearBytes(skill.bytesTotales)}{/if}
                </p>
                {#if skill?.conflicto}<p class="nota aviso-texto">Hay varias versiones con este nombre en las raíces detectadas.</p>{/if}
                {#if activa && activa.sha256Total !== skill?.sha256Total}
                  <p class="nota aviso-texto">Sigue activa la copia aprobada anteriormente. Apágala para retirarla.</p>
                {/if}
              </div>
              <MenuBiblioteca nombre={name}>
              <label>
                <input type="checkbox" role="switch" checked={!!activa}
                  aria-label={`Disponible para los agentes de este proyecto: ${name}`}
                  disabled={cargando || !proyectoId || (!activa && (!skill || skill.conflicto || copias.some(copia => copia.bloqueada)))}
                  onchange={(e) => {
                    // El interruptor refleja el estado guardado incluso si falla la operación.
                    e.currentTarget.checked = !!activa;
                    void cargar(proyectoId, repo, [{ name, sha256Total: activa ? null : skill?.sha256Total ?? null }]);
                  }} />
                Disponible para los agentes de este proyecto
              </label>
              </MenuBiblioteca>
              {#each copias as copia (copia.id)}
                <AvisoCopiaBiblioteca {copia} {desinstalando} alDesinstalar={() => alDesinstalar(copia.id)} />
              {/each}
            </li>
          {/each}
        </ul>
        </Tarjeta>
      {/if}
      {#if actual?.seguridad?.archivosTexto.length}
        <Tarjeta titulo="Agentes y comandos del equipo">
          <ul class="lista-inventario">
            {#each actual.seguridad.archivosTexto as archivo (archivo.id)}
              {@const copia = actual.seguridad.revisiones.find(copia => copia.id === archivo.id)}
              <li>
                <strong>{archivo.nombre}</strong>
                <span class="nota">{nombreTipoSingular(archivo.tipo)} · {archivo.origen}</span>
                {#if copia}
                  <AvisoCopiaBiblioteca {copia} {desinstalando} alDesinstalar={() => alDesinstalar(archivo.id)} />
                {/if}
              </li>
            {/each}
          </ul>
        </Tarjeta>
      {/if}
      {#if actual?.problemas.length}
        <ComoFunciona>
          <strong>Problemas de lectura ({actual.problemas.length})</strong>
          <ul>{#each actual.problemas as problema}<li class="nota">{problema}</li>{/each}</ul>
        </ComoFunciona>
      {/if}
    {/if}
  </section>
  </PaginaHerramienta>
{/if}

<style>
  .locales { display: grid; gap: 0.75rem; min-width: 0; }
  .acciones, .lista-inventario > li {
    display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 0.5rem 1rem;
  }
  .titulo-local { display:flex; flex-wrap:wrap; align-items:center; gap:7px; }
  .datos { display: grid; gap: 0.2rem; flex: 1 1 12rem; min-width: 0; overflow-wrap: anywhere; }
  label { display: flex; align-items: center; gap: 0.45rem; font-size: var(--f-sec); color: var(--txt2); }
</style>
