<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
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
      <label for="plan-titulo-{plan.solicitud_id}">Plan de {plan.tareas.length} {plan.tareas.length === 1 ? 'fase' : 'fases'}</label>
      <input
        id="plan-titulo-{plan.solicitud_id}"
        type="text"
        bind:value={titulo}
        disabled={enviado || enviando}
        placeholder="Nombre de la tarea"
      />
    </div>
    {#if enviado}
      <span class="insignia-ok" title={objetivoCreadoId ?? undefined}>
        Enviado
      </span>
    {/if}
  </header>

  <div class="aviso-fiber" role="note">
    <p>
      Cada fase se prueba y se revisa. Si una no pasa, Quimera no sigue con la siguiente.
    </p>
  </div>

  <ol class="fases">
    {#each plan.tareas as tarea, idx (tarea.id)}
      {@const promptFase = extraerPrompt(tarea.variantes[0]?.manifiesto)}
      {@const archivosAutorizados = extraerArchivosAutorizados(tarea.variantes[0]?.manifiesto)}
      <li class="fase">
        <div class="fase-top">
          <i aria-hidden="true"></i>
          <strong class="fase-id">{tarea.id}</strong>
          {#if tarea.depende_de.length > 0}
            <span class="dep">Después de {tarea.depende_de.join(', ')}</span>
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
            <span>Puede cambiar</span>
            <ul class="lista-archivos">
              {#each archivosAutorizados as ruta (ruta)}
                <li class="mono">{ruta}</li>
              {/each}
            </ul>
          </div>
        {/if}

        {#if promptFase}
          <p class="prompt-fase">
            <span>Encargo:</span> {promptFase}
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
    <p class="error-plan" role="alert">
      {errorEnvio}
    </p>
  {/if}

  <footer class="plan-pie">
    <span class="nota-politica">
      Modo {plan.politica.modo}, hasta {plan.politica.intentos_totales} intentos
    </span>
    <button
      type="button"
      class="control-vista"
      disabled={enviado || enviando}
      onclick={() => void manejarEnvio()}
    >
      {#if enviando}
        <Icono nombre="girando" clase="gira" />
        Enviando…
      {:else if enviado}
        <Icono nombre="check" />
        Enviado
      {:else}
        Revisar fases
      {/if}
    </button>
  </footer>
</section>

<style>
  .tarjeta-plan { display:flex; flex-direction:column; gap:14px; margin-top:12px; }
  .plan-cab { display:flex; flex-wrap:wrap; align-items:flex-end; justify-content:space-between; gap:10px; }
  .plan-campo-titulo { flex:1; min-width:220px; }
  .plan-campo-titulo label { color:var(--txt2); font-size:14px; }
  .plan-campo-titulo input { display:block; inline-size:100%; margin-inline:-12px; padding:6px 12px; border:0; border-radius:12px; background:none; color:var(--hoy-titulo); font-size:20px; font-weight:650; }
  :is(input, textarea):not(:disabled):is(:hover, :focus) { background:var(--hoy-fila); }
  :is(input, textarea):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .insignia-ok { color:var(--hoy-verde); font-size:14px; font-weight:600; }
  .aviso-fiber p { margin:0; color:var(--txt2); font-size:14px; }
  .fases { display:flex; flex-direction:column; margin:0; padding:0; list-style:none; }
  .fase { position:relative; display:flex; flex-direction:column; gap:4px; padding:0 0 18px 32px; }
  .fase:not(:last-child)::before { content:''; position:absolute; inset:20px auto -4px 5.5px; inline-size:2px; background:var(--figura-pendiente); }
  .fase-top { display:flex; flex-wrap:wrap; align-items:baseline; gap:4px 10px; }
  .fase-top i { position:absolute; inset:5px auto auto 0; inline-size:13px; block-size:13px; border-radius:2.5px; background:var(--figura-pendiente); transform:rotate(45deg); }
  .fase-id { color:var(--hoy-titulo); font-size:15px; font-weight:600; }
  .dep, .prompt-fase, .alcance-fase { color:var(--txt2); font-size:14px; line-height:1.45; }
  .fase textarea { inline-size:calc(100% + 12px); margin-inline:-12px; padding:7px 12px; border:0; border-radius:12px; background:none; color:var(--txt); font:15px/1.45 var(--sans); resize:vertical; field-sizing:content; }
  .prompt-fase { margin:0; }
  .lista-archivos { display:flex; flex-wrap:wrap; gap:2px 14px; margin:2px 0 0; padding:0; list-style:none; }
  .lista-archivos li { color:var(--txt); font-size:13px; }
  .error-plan { margin:0; color:var(--hoy-rojo-texto); font-size:14px; }
  .plan-pie { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:10px; }
  .nota-politica { color:var(--txt2); font-size:14px; }
  .plegable-roles summary { inline-size:fit-content; color:var(--txt2); font-size:14px; font-weight:600; cursor:default; }
  .plegable-roles summary:hover { color:var(--hoy-titulo); }
  .roles-cuerpo { margin-top:10px; }
  .sr-only { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; clip-path:inset(50%); white-space:nowrap; }
</style>
