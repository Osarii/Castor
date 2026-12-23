<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import AvisoCopiaBiblioteca from './AvisoCopiaBiblioteca.svelte';
  import { formatearBytes, nombreTipoSingular } from './catalogoModelo';
  import type { RevisionCopia } from './seguridadBibliotecaModelo';
  import MenuBiblioteca from './MenuBiblioteca.svelte';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { servicioInstalacion } from './instalacionServicio';
  import {
    cambiosActivarTodas,
    filasSkillsLocales,
    type CambioSkillLocal,
    type RespuestaSkillsLocales,
  } from './skillsLocalesModelo';

  let {
    proyectoId,
    repo,
    visible,
    enTauri,
    totalDetectadas = $bindable(),
    revisiones = $bindable([]),
    desinstalando,
    revisionLocales,
    alDesinstalar,
  }: {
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
  let ayudaAbierta = $state(false);
  let problemasAbiertos = $state(false);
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

  const resumenLinea = $derived.by(() => {
    const partes: string[] = [];
    if (totalDetectadas !== undefined) partes.push(`${totalDetectadas} detectadas`);
    if (proyectoId && actual) partes.push(`${actual.activas.length} activas en el proyecto`);
    if (actual?.problemas.length) partes.push(`${actual.problemas.length} problemas de lectura`);
    return partes.join(' · ');
  });
</script>

{#if visible}
  <PaginaQuimera etiqueta="Skills detectadas en este equipo">
    <section class="locales" aria-label="Skills detectadas en este equipo" aria-busy={cargando}>
      <header class="cabecera-seccion">
        <div class="titulo-linea">
          <h1>Skills locales</h1>
          {#if resumenLinea}<p class="resumen-callado">{resumenLinea}</p>{/if}
        </div>
        {#if enTauri}
          <div class="acciones">
            <BotonPagina variante="suave" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Buscando…" onclick={() => cargar(proyectoId, repo)}>
              Volver a buscar
            </BotonPagina>
            <BotonPagina variante="lleno" tamano="fila" disabled={cargando || !proyectoId || !todas.length} onclick={() => { confirmarTodas = true; }}>
              Activar todas
            </BotonPagina>
          </div>
        {/if}
      </header>

      {#if !enTauri}
        <VacioPagina frase="Detección disponible en Quimera de escritorio.">
          {#snippet accion()}<span></span>{/snippet}
        </VacioPagina>
      {:else}
        {#if !proyectoId}
          <p class="nota">Seleccioná un proyecto para activar las skills que querás usar.</p>
        {/if}
        {#if error}<p class="aviso-error" role="alert">{error}</p>{/if}
        {#if cargando}<p class="nota" role="status">Consultando skills locales…</p>{/if}
        {#if confirmarTodas}
          <div class="aviso-confirmar" role="status">
            <p>Se copiarán {todas.length} skills disponibles al proyecto. Sus instrucciones y archivos quedarán al alcance del implementador. Confirmá solo si confiás en su contenido.</p>
            <div class="acciones">
              <BotonPagina variante="discreto" tamano="fila" onclick={() => { confirmarTodas = false; }}>Cancelar</BotonPagina>
              <BotonPagina variante="lleno" tamano="fila" onclick={() => cargar(proyectoId, repo, todas)}>Confirmar activación</BotonPagina>
            </div>
          </div>
        {/if}

        {#if actual && !filas.length}
          <VacioPagina frase="No se encontraron skills locales.">
            {#snippet accion()}<BotonPagina variante="suave" tamano="fila" disabled={cargando} onclick={() => cargar(proyectoId, repo)}>Volver a buscar</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if filas.length}
          <SeccionPagina titulo="Inventario del equipo" cuenta={filas.length}>
            <ul class="lista-plana">
              {#each filas as { name, skill, activa } (name)}
                {@const copias = actual?.seguridad?.revisiones.filter(copia => copia.tipo === 'skills' && copia.nombre.toLowerCase() === name.toLowerCase()) ?? []}
                <li class="fila-envoltorio">
                  <div class="fila-principal">
                    <span class="marca" aria-hidden="true"><Icono nombre="panel" tamano={20} /></span>
                    <div class="datos">
                      <div class="linea-nombre">
                        <strong class="nombre">{name}</strong>
                        <span class="estado-local" class:activa={!!activa} class:conflicto={!!skill?.conflicto}>
                          {activa ? 'Activa' : skill?.conflicto ? 'Versiones en conflicto' : 'Pendiente de activación'}
                        </span>
                      </div>
                      {#if skill?.description}<p class="desc">{skill.description}</p>{/if}
                      <p class="nota">
                        {skill ? skill.origenes.join(' · ') : activa?.origen}
                        {#if skill} · {formatearBytes(skill.bytesTotales)}{/if}
                      </p>
                      {#if skill?.conflicto}<p class="nota aviso">Hay varias versiones con este nombre en las raíces detectadas.</p>{/if}
                      {#if activa && activa.sha256Total !== skill?.sha256Total}
                        <p class="nota aviso">Sigue activa la copia aprobada anteriormente. Apagala para retirarla.</p>
                      {/if}
                    </div>
                    <MenuBiblioteca nombre={name}>
                      <label class="interruptor-local">
                        <input
                          type="checkbox"
                          role="switch"
                          checked={!!activa}
                          aria-label={`Disponible para los agentes de este proyecto: ${name}`}
                          disabled={cargando || !proyectoId || (!activa && (!skill || skill.conflicto || copias.some(copia => copia.bloqueada)))}
                          onchange={(e) => {
                            // El interruptor refleja el estado guardado incluso si falla la operación.
                            e.currentTarget.checked = !!activa;
                            void cargar(proyectoId, repo, [{ name, sha256Total: activa ? null : skill?.sha256Total ?? null }]);
                          }}
                        />
                        <span>Disponible para los agentes de este proyecto</span>
                      </label>
                    </MenuBiblioteca>
                  </div>
                  {#each copias as copia (copia.id)}
                    <div class="fila-extra"><AvisoCopiaBiblioteca {copia} {desinstalando} alDesinstalar={() => alDesinstalar(copia.id)} /></div>
                  {/each}
                </li>
              {/each}
            </ul>
          </SeccionPagina>
        {/if}

        {#if actual?.seguridad?.archivosTexto.length}
          <SeccionPagina titulo="Agentes y comandos del equipo" cuenta={actual.seguridad.archivosTexto.length}>
            <ul class="lista-plana">
              {#each actual.seguridad.archivosTexto as archivo (archivo.id)}
                {@const copia = actual.seguridad.revisiones.find(copia => copia.id === archivo.id)}
                <li class="fila-envoltorio">
                  <div class="fila-principal">
                    <span class="marca" aria-hidden="true"><Icono nombre="codigo" tamano={20} /></span>
                    <div class="datos">
                      <strong class="nombre">{archivo.nombre}</strong>
                      <span class="nota">{nombreTipoSingular(archivo.tipo)} · {archivo.origen}</span>
                    </div>
                  </div>
                  {#if copia}
                    <div class="fila-extra"><AvisoCopiaBiblioteca {copia} {desinstalando} alDesinstalar={() => alDesinstalar(archivo.id)} /></div>
                  {/if}
                </li>
              {/each}
            </ul>
          </SeccionPagina>
        {/if}

        {#if actual?.problemas.length}
          <details use:plegable class="como-funciona" bind:open={problemasAbiertos}>
            <summary>
              <span>Problemas de lectura ({actual.problemas.length})</span>
              <IndicadorDespliegue abierto={problemasAbiertos} />
            </summary>
            <ul class="lista-problemas">
              {#each actual.problemas as problema}<li class="nota">{problema}</li>{/each}
            </ul>
          </details>
        {/if}

        {#if actual}
          <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
            <summary>
              <span>Cómo funciona</span>
              <IndicadorDespliegue abierto={ayudaAbierta} />
            </summary>
            <p class="como-texto">Las skills activadas se entregan solo al implementador de {actual.agentes.join(', ')}. Quimera usa una copia verificada del contenido que activaste.</p>
          </details>
        {/if}
      {/if}
    </section>
  </PaginaQuimera>
{/if}

<style>
  .locales { display: grid; gap: 18px; min-width: 0; color: var(--txt); }
  .cabecera-seccion { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 10px 20px; }
  .titulo-linea { display: grid; gap: 4px; flex: 1 1 20rem; min-width: 0; }
  h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); }
  .resumen-callado, .nota { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; }
  .nota.aviso { color: var(--hoy-rojo-texto); }
  .acciones { display: flex; flex-wrap: wrap; gap: 8px; }
  .aviso-error { margin: 0; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); color: var(--hoy-rojo-texto); font-size: 14px; }
  .aviso-confirmar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; }
  .aviso-confirmar p { margin: 0; flex: 1 1 20rem; color: var(--txt); line-height: 1.45; }
  .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .fila-envoltorio { display: grid; gap: 6px; margin-inline: -12px; padding: 10px 12px; border-radius: 12px; }
  .fila-envoltorio:hover, .fila-envoltorio:focus-within { background: var(--hoy-fila); }
  .fila-principal { display: flex; align-items: flex-start; gap: 14px; min-width: 0; }
  .marca { display: grid; place-items: center; width: 36px; padding-top: 2px; flex: none; color: var(--txt2); }
  .datos { display: grid; gap: 2px; flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .linea-nombre { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; }
  .nombre { font: 600 17px/1.28 var(--sans); color: var(--txt); }
  .estado-local { font-size: 13px; color: var(--txt2); }
  .estado-local.activa { color: var(--hoy-verde); font-weight: 500; }
  .estado-local.conflicto { color: var(--hoy-rojo-texto); font-weight: 500; }
  .desc { margin: 0; font-size: 14px; line-height: 1.4; color: var(--txt2); }
  .interruptor-local { display: flex; align-items: flex-start; gap: 8px; padding: 6px 8px; font-size: 13px; color: var(--txt); line-height: 1.35; }
  .fila-extra { padding-inline-start: 50px; }
  .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); }
  .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; }
  .como-funciona summary::-webkit-details-marker { display: none; }
  .como-texto { margin: 8px 0 0; max-width: 68ch; line-height: 1.5; }
  .lista-problemas { margin: 8px 0 0; padding-inline-start: 18px; display: grid; gap: 4px; }
</style>
