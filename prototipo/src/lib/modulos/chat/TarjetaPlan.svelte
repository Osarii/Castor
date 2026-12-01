<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  // Tarjeta de plan por fases editable. Solo envía al orquestador con confirmación explícita.
  import Icono from '$lib/ui/Icono.svelte';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import {
    aplicarRolesAManifiesto,
    crearConfigRolesPorDefecto,
    validarConfigRolesMision,
    type ConfigRolesMision,
  } from '$lib/util/rolesAgentes';

  let {
    plan,
    enviado = false,
    objetivoCreadoId = null,
    onEnviar,
  }: {
    plan: NuevoObjetivoInput;
    enviado?: boolean;
    objetivoCreadoId?: string | null;
    onEnviar: (planEditado: NuevoObjetivoInput) => Promise<void>;
  } = $props();

  let titulo = $state('');
  let criterios = $state<string[]>([]);
  let roles = $state<ConfigRolesMision>(crearConfigRolesPorDefecto());
  let enviando = $state(false);
  let errorEnvio = $state<string | null>(null);

  $effect(() => {
    titulo = plan.titulo;
    criterios = plan.tareas.map((t) => t.criterio);
  });

  function extraerPrompt(manifiesto: Record<string, unknown> | undefined): string | null {
    if (!manifiesto) return null;
    const obj = manifiesto.objective;
    return typeof obj === 'string' && obj.trim() ? obj.trim() : null;
  }

  function extraerArchivosAutorizados(manifiesto: Record<string, unknown> | undefined): string[] {
    if (!manifiesto) return [];
    const lista = manifiesto.authorized_files;
    if (!Array.isArray(lista)) return [];
    return lista.filter((item): item is string => typeof item === 'string' && item.trim().length > 0);
  }

  async function manejarEnvio() {
    if (enviando || enviado) return;
    enviando = true;
    errorEnvio = null;
    try {
      const valRoles = validarConfigRolesMision(roles);
      if (!valRoles.ok) throw new Error(valRoles.error);
      const planEditado: NuevoObjetivoInput = {
        ...plan,
        titulo: titulo.trim(),
        tareas: plan.tareas.map((t, idx) => ({
          ...t,
          criterio: (criterios[idx] ?? t.criterio).trim(),
          variantes: t.variantes.map((v, vIdx) =>
            vIdx === 0
              ? {
                  ...v,
                  agente: roles.implementador.agente,
                  manifiesto: aplicarRolesAManifiesto(v.manifiesto, roles),
                }
              : v,
          ),
        })),
      };
      await onEnviar(planEditado);
    } catch (err) {
      errorEnvio = err instanceof Error ? err.message : String(err);
    } finally {
      enviando = false;
    }
  }
</script>

<section class="tarjeta-plan" aria-label="Plan por fases propuesto">
  <header class="plan-cab">
    <div class="plan-campo-titulo">
      <label class="mono" for="plan-titulo-{plan.solicitud_id}">TÍTULO DEL OBJETIVO ({plan.tareas.length} FASES)</label>
      <input
        id="plan-titulo-{plan.solicitud_id}"
        type="text"
        bind:value={titulo}
        disabled={enviado || enviando}
        placeholder="Título del objetivo"
      />
    </div>
    {#if enviado}
      <span class="insignia-ok mono">
        <Icono nombre="hecho" />
        Enviado{objetivoCreadoId ? ` · ${objetivoCreadoId.slice(0, 8)}` : ''}
      </span>
    {/if}
  </header>

  <div class="aviso-fiber" role="note">
    <Icono nombre="escudo" />
    <p>
      Cada fase se verifica con el motor Fiber (pruebas + auditoría). Si una fase no pasa, no se continúa con la siguiente.
    </p>
  </div>

  <ol class="fases">
    {#each plan.tareas as tarea, idx (tarea.id)}
      {@const promptFase = extraerPrompt(tarea.variantes[0]?.manifiesto)}
      {@const archivosAutorizados = extraerArchivosAutorizados(tarea.variantes[0]?.manifiesto)}
      <li class="fase">
        <div class="fase-top">
          <span class="num mono">{idx + 1}</span>
          <strong class="fase-id mono">{tarea.id}</strong>
          {#if tarea.depende_de.length > 0}
            <span class="dep mono">depende de: {tarea.depende_de.join(', ')}</span>
          {/if}
        </div>

        <label class="sr-only" for="criterio-{plan.solicitud_id}-{idx}">Criterio de fase {idx + 1}</label>
        <textarea
          id="criterio-{plan.solicitud_id}-{idx}"
          rows="2"
          bind:value={criterios[idx]}
          disabled={enviado || enviando}
          placeholder="Criterio de verificación de la fase"
        ></textarea>

        {#if archivosAutorizados.length > 0}
          <div class="alcance-fase">
            <span class="mono">Archivos autorizados:</span>
            <ul class="lista-archivos">
              {#each archivosAutorizados as ruta (ruta)}
                <li class="mono">{ruta}</li>
              {/each}
            </ul>
          </div>
        {/if}

        {#if promptFase}
          <p class="prompt-fase">
            <span class="mono">Prompt:</span> {promptFase}
          </p>
        {/if}
      </li>
    {/each}
  </ol>

  <details use:plegable class="plegable-roles">
    <summary>Agentes, modelos y esfuerzo por rol</summary>
    <div class="roles-cuerpo">
      <SelectorRoles bind:roles deshabilitado={enviado || enviando} compacto />
    </div>
  </details>

  {#if errorEnvio}
    <p transition:suave|global class="error-plan" role="alert">
      <Icono nombre="alerta" />
      {errorEnvio}
    </p>
  {/if}

  <footer class="plan-pie">
    <span class="nota-politica mono">
      Modo: {plan.politica.modo} · intentos máx.: {plan.politica.intentos_totales}
    </span>
    <button
      type="button"
      class="btn btn-pri"
      disabled={enviado || enviando}
      onclick={() => void manejarEnvio()}
    >
      {#if enviando}
        <Icono nombre="girando" clase="gira" />
        Enviando al orquestador…
      {:else if enviado}
        <Icono nombre="check" />
        Enviado al orquestador
      {:else}
        <Icono nombre="play" />
        Enviar al orquestador
      {/if}
    </button>
  </footer>
</section>

<style>
  .tarjeta-plan {
    margin-top: 10px;
    padding: 14px;
    border-radius: var(--r-md);
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea2);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .plan-cab {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .plan-campo-titulo {
    flex: 1;
    min-width: 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .plan-campo-titulo label {
    color: var(--txt3);
  }
  .plan-campo-titulo input {
    width: 100%;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    font-weight: 600;
  }
  .insignia-ok {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 9px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    color: var(--pri-t);
  }
  .insignia-ok :global(.ic) {
    width: 14px;
    height: 14px;
  }
  .aviso-fiber {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 9px 11px;
    border-radius: 10px;
    background: var(--atnf);
    color: var(--txt);
    font-size: 0.78125rem;
    line-height: 1.4;
  }
  .aviso-fiber :global(.ic) {
    width: 16px;
    height: 16px;
    color: var(--atn);
    margin-top: 1px;
  }
  .aviso-fiber p {
    margin: 0;
  }
  .fases {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .fase {
    padding: 10px;
    border-radius: 10px;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .fase-top {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .num {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    background: var(--panel);
    display: grid;
    place-items: center;
    color: var(--txt2);
  }
  .fase-id {
    color: var(--txt);
  }
  .dep {
    margin-left: auto;
    color: var(--txt3);
  }
  .fase textarea {
    width: 100%;
    resize: vertical;
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
    font: inherit;
    font-size: 0.78125rem;
    line-height: 1.4;
  }
  .prompt-fase {
    margin: 0;
    font-size: 0.75rem;
    color: var(--txt2);
    line-height: 1.4;
  }
  .prompt-fase .mono {
    color: var(--txt3);
  }
  .alcance-fase {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.71875rem;
    color: var(--txt3);
  }
  .lista-archivos {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .lista-archivos li {
    padding: 2px 7px;
    border-radius: 6px;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--linea);
    color: var(--txt2);
  }
  .error-plan {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 10px;
    border-radius: 9px;
    background: color-mix(in srgb, var(--rojo) 14.000000000000002%, transparent);
    color: var(--rojo);
    font-size: 0.78125rem;
  }
  .plan-pie {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .nota-politica {
    color: var(--txt3);
  }
  .plegable-roles {
    border: 1px solid var(--linea);
    border-radius: 8px;
    padding: 8px 10px;
    background: var(--campo);
  }
  .plegable-roles summary {
    cursor: pointer;
    font-size: 0.78125rem;
    font-weight: 600;
    color: var(--txt2);
  }
  .roles-cuerpo {
    margin-top: 8px;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
  }
</style>
