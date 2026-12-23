<script lang="ts">
  import type { Component } from 'svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import { aparecer } from '$lib/ui/movimiento';
  import { limpiarErrorBiblioteca } from '$lib/modulos/skills/catalogoServicio';
  import { camposTecnicos, sinDecidir, type Decisiones } from './decisionesModelo';
  import type { FasePrevista } from '$lib/servicios/vistaFases';
  import type { ElementoInstalado, PropuestaInstalacion, ProyectoDestino } from '$lib/modulos/skills/instalacionModelo';
  import type { ElementoReforzado, PropuestaReforzada } from '$lib/modulos/skills/reforzadoModelo';

  let { decisiones = $bindable(), aviso, deshabilitado, fases, proyecto }: {
    decisiones?: Decisiones; aviso: string; deshabilitado: boolean; fases: FasePrevista[]; proyecto: ProyectoDestino;
  } = $props();

  type Skill = Decisiones['skills'][number];
  type Revision = { tipo: 'skills'; skill: Skill; propuesta: PropuestaInstalacion; Dialogo: Component<{
    propuesta: PropuestaInstalacion; alAprobar: (elemento: ElementoInstalado) => void; alCancelar: () => void;
  }> } | { tipo: 'plugins'; skill: Skill; propuesta: PropuestaReforzada; Dialogo: Component<{
    propuesta: PropuestaReforzada; alAprobar: (elemento: ElementoReforzado) => void; alCancelar: () => void;
  }> };
  let revision = $state<Revision>();
  let activacion = $state<{ skill: Skill; elemento: ElementoReforzado; Dialogo: Component<{
    proyecto: ProyectoDestino; elemento: ElementoReforzado; alActivado: (elemento: ElementoReforzado) => void; alCancelar: () => void;
  }> }>();
  let preparando = $state('');
  let errores = $state<Record<string, string>>({});
  let confirmada = $state('');
  let verDecisiones = $state(false);
  let avanzado = $state(false);
  let verBiblioteca = $state(false);
  const campos = Object.entries(camposTecnicos) as [keyof typeof camposTecnicos, string][];

  async function preparar(skill: Skill) {
    errores[skill.id] = '';
    preparando = skill.id;
    try {
      await import('$lib/modulos/skills/biblioteca.css');
      if (skill.tipo === 'skills') {
        const [{ servicioInstalacion }, { default: Dialogo }] = await Promise.all([
          import('$lib/modulos/skills/instalacionServicio'), import('$lib/modulos/skills/ModalAprobacionInstalacion.svelte'),
        ]);
        const propuesta = await servicioInstalacion().prepararInstalacion(proyecto.id, skill.id, { proyectoNombre: proyecto.nombre });
        revision = { tipo: 'skills', skill, propuesta, Dialogo };
      } else {
        const { servicioReforzado } = await import('$lib/modulos/skills/reforzadoServicio');
        if (skill.estado === 'inactiva') {
          const { elemento } = await servicioReforzado().obtenerDetalleReforzado(proyecto.id, skill.id);
          const { default: Dialogo } = await import('$lib/modulos/skills/ModalActivarReforzado.svelte');
          activacion = { skill, elemento, Dialogo };
        } else {
          const { default: Dialogo } = await import('$lib/modulos/skills/ModalAprobacionReforzada.svelte');
          const propuesta = await servicioReforzado().prepararReforzado(proyecto.id, skill.id, { proyectoNombre: proyecto.nombre });
          revision = { tipo: 'plugins', skill, propuesta, Dialogo };
        }
      }
    } catch (e) {
      errores[skill.id] = limpiarErrorBiblioteca(e, 'No se pudo preparar la skill.');
    } finally {
      preparando = '';
    }
  }

  function registrar(skill: Skill, estado: Skill['estado']) {
    skill.estado = estado;
    if (estado === 'instalada') confirmada = skill.id;
    revision = undefined;
    activacion = undefined;
  }
</script>

{#if decisiones}
<SeccionPagina titulo="Decisiones del plan" plegable bind:abierta={verDecisiones}>
  <div class="decisiones">
    <SeccionPagina titulo="Herramientas y pruebas" plegable bind:abierta={avanzado}>
      <fieldset disabled={deshabilitado} aria-label="Herramientas y pruebas">
        <div class="campos">
          {#each campos as [clave, etiqueta] (clave)}
            <label>{etiqueta}
              <input bind:value={decisiones[clave]} maxlength="180" placeholder={sinDecidir} spellcheck={clave !== 'comando_correr' && clave !== 'test_command'} />
            </label>
          {/each}
        </div>
        <label>Por qué se eligieron estas herramientas<input bind:value={decisiones.motivo} maxlength="180" /></label>
      </fieldset>
    </SeccionPagina>
    <fieldset disabled={deshabilitado} aria-label="Otras decisiones">
      {#each decisiones.otras as otra (otra)}
        <div class="otra">
          <label>{otra.tema}<input bind:value={otra.eleccion} maxlength="180" placeholder={sinDecidir} /></label>
          <p class="seleccionable">{otra.motivo}</p>
        </div>
      {/each}
    </fieldset>
    {#if aviso}<p role="status" class="seleccionable">{aviso}</p>{/if}
    <SeccionPagina titulo="Skills y plugins" cuenta={decisiones.skills.length || undefined} plegable bind:abierta={verBiblioteca}>
      <fieldset disabled={deshabilitado} aria-label="Skills y plugins">
        {#each decisiones.skills as skill (skill.id)}
          <div class="skill">
            <label class="elegir"><input type="checkbox" bind:checked={skill.elegida} /><strong>{skill.nombre}</strong></label>
            <p class="seleccionable">{skill.motivo}</p>
            {#if errores[skill.id]}
              <p role="alert" class="seleccionable">Skill «{skill.nombre}»: {errores[skill.id]}</p>
              <BotonPagina tamano="fila" variante="discreto" aria-label={`Cerrar error de ${skill.nombre}`}
                onclick={() => { errores[skill.id] = ''; }}>Cerrar</BotonPagina>
            {/if}
            {#if skill.elegida}
              <div class="uso">
                <label>Usar en
                  <select aria-label={'Fases para ' + skill.nombre} multiple size={Math.min(4, fases.length)}
                    value={skill.fases.length ? skill.fases : fases.map(f => f.id)}
                    onchange={e => {
                      const seleccion = Array.from(e.currentTarget.selectedOptions, o => o.value);
                      if (seleccion.length) skill.fases = seleccion;
                      else for (const opcion of e.currentTarget.options) opcion.selected = !skill.fases.length || skill.fases.includes(opcion.value);
                    }}>
                    {#each fases as fase (fase.id)}<option value={fase.id}>{fase.titulo}</option>{/each}
                  </select>
                </label>
                {#if skill.estado === 'instalada'}
                  <small role="status" use:aparecer={{ vars: { opacidad: 0, y: 3 }, dur: confirmada === skill.id ? .14 : 0 }}>
                    {skill.tipo === 'plugins' ? 'Activo en Claude aislado' : 'Instalada en el proyecto'}
                  </small>
                {:else}
                  <BotonPagina tamano="fila" variante="suave" disabled={!!preparando || !!revision || !!activacion}
                    onclick={() => preparar(skill)}>
                    {preparando === skill.id ? 'Preparando revisión…' : skill.estado === 'inactiva' ? 'Revisar activación' : 'Revisar instalación'}
                  </BotonPagina>
                {/if}
              </div>
            {/if}
          </div>
        {:else}
          <p>Este plan no propone skills de la biblioteca.</p>
        {/each}
      </fieldset>
    </SeccionPagina>
  </div>
</SeccionPagina>
{/if}

{#if revision?.tipo === 'skills'}
  {@const { Dialogo, propuesta, skill } = revision}
  <Dialogo {propuesta} alAprobar={() => registrar(skill, 'instalada')} alCancelar={() => (revision = undefined)} />
{:else if revision?.tipo === 'plugins'}
  {@const { Dialogo, propuesta, skill } = revision}
  <Dialogo {propuesta} alAprobar={() => registrar(skill, 'inactiva')} alCancelar={() => (revision = undefined)} />
{:else if activacion}
  {@const { Dialogo, elemento, skill } = activacion}
  <Dialogo {proyecto} {elemento} alActivado={() => registrar(skill, 'instalada')} alCancelar={() => (activacion = undefined)} />
{/if}

<style>
  .decisiones, fieldset, label, .skill, .otra { display:grid; gap:8px; min-width:0; }
  .decisiones { gap:14px; font-size:14px; }
  p { margin:0; }
  fieldset { margin:0; padding:0; border:0; min-inline-size:0; }
  fieldset:empty { display:none; }
  .campos { display:grid; gap:9px 12px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 190px),1fr)); }
  input:not([type="checkbox"]), select { width:100%; min-width:0; padding:7px 10px; border:0; border-radius:8px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  input:not([type="checkbox"]) { min-height:34px; }
  .skill + .skill { margin-block-start:12px; }
  .elegir, .uso { display:flex; align-items:center; flex-wrap:wrap; gap:6px 10px; }
  .uso label { flex:1 1 12rem; }
  small, p { color:var(--txt2); font-size:13px; overflow-wrap:anywhere; }
  [role="alert"] { color:var(--hoy-rojo-texto); }
</style>
