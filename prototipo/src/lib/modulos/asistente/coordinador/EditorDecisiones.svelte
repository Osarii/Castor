<script lang="ts">
  import type { Component } from 'svelte';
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
  const id = $props.id();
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
<section aria-labelledby={id} class="decisiones">
  <h3 {id}>Decisiones</h3>
  <fieldset disabled={deshabilitado} aria-label="Stack y otras decisiones">
    <div class="campos">
      {#each campos as [clave, etiqueta] (clave)}
        <label>{etiqueta}
          <input bind:value={decisiones[clave]} maxlength="180" placeholder={sinDecidir} spellcheck={clave !== 'comando_correr' && clave !== 'test_command'} />
        </label>
      {/each}
    </div>
    <label>Motivo del stack<input bind:value={decisiones.motivo} maxlength="180" /></label>
    {#each decisiones.otras as otra (otra)}
      <div class="otra">
        <label>{otra.tema}<input bind:value={otra.eleccion} maxlength="180" placeholder={sinDecidir} /></label>
        <p class="seleccionable">{otra.motivo}</p>
      </div>
    {/each}
  </fieldset>
  <fieldset disabled={deshabilitado} aria-label="Skills y plugins">
    <legend>Skills y plugins</legend>
    {#if aviso}<p role="status" class="seleccionable">{aviso}</p>{/if}
    {#each decisiones.skills as skill (skill.id)}
      <div class="skill">
        <label class="elegir"><input type="checkbox" bind:checked={skill.elegida} /><strong>{skill.nombre}</strong></label>
        <p class="seleccionable">{skill.motivo}</p>
        {#if errores[skill.id]}
          <p role="alert" class="seleccionable">Skill «{skill.nombre}»: {errores[skill.id]}</p>
          <button type="button" class="control-vista" aria-label={`Cerrar error de ${skill.nombre}`}
            onclick={() => { errores[skill.id] = ''; }}>Cerrar</button>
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
              <button class="control-vista" type="button" disabled={!!preparando || !!revision || !!activacion}
                onclick={() => preparar(skill)}>
                {preparando === skill.id ? 'Preparando revisión…' : skill.estado === 'inactiva' ? 'Revisar activación' : 'Revisar instalación'}
              </button>
            {/if}
          </div>
        {/if}
      </div>
    {:else}
      <p>El coordinador no propuso skills de la biblioteca para este plan.</p>
    {/each}
  </fieldset>
</section>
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
  .decisiones, fieldset, label, .skill, .otra { display:grid; gap:6px; min-width:0; }
  .decisiones { border-block:1px solid var(--linea); padding-block:10px; gap:10px; font-size:var(--f-base); }
  h3, p { margin:0; }
  h3, legend { font-size:var(--f-base); font-weight:600; }
  legend { padding:0; margin-block-end:4px; }
  fieldset { margin:0; padding:0; border:0; min-inline-size:0; }
  .campos { display:grid; gap:6px 10px; grid-template-columns:repeat(auto-fit,minmax(min(100%, 190px),1fr)); }
  input:not([type="checkbox"]), select { width:100%; min-width:0; padding:4px 7px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; }
  input:not([type="checkbox"]) { min-height:28px; }
  .skill, .otra { border-top:1px solid var(--linea); padding-block:6px; }
  .elegir, .uso { display:flex; align-items:center; flex-wrap:wrap; gap:6px 10px; }
  .uso label { flex:1 1 12rem; }
  small, p { color:var(--txt2); font-size:var(--f-etiqueta); overflow-wrap:anywhere; }
  [role="alert"] { color:var(--rojo); }
</style>
