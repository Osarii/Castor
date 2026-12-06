<script lang="ts">
  import Confirmacion from '$lib/ui/Confirmacion.svelte';
  import { plegable } from '$lib/ui/transicion';
  import type { HerramientaTarea } from '../proyecto/tareaInterior';
  import type { Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PermisosTarea from '$lib/modulos/permisos/PermisosTarea.svelte';
  import FasesPrevistas from './FasesPrevistas.svelte';
  import TarjetaSecretos from './TarjetaSecretos.svelte';
  import { reservaContinuarFase, type ResultadoAccion } from './accionesFaseModelo';
  import { presentarVentanas, presentarVencimiento } from './horarioPresentacion';
  import {
    etiquetaEstadoObjetivo,
    etiquetaModo,
    requiereAtencionOperador,
    type ObjetivoPersistente,
  } from '$lib/servicios/objetivos';

  let {
    objetivo,
    repo = '',
    ocupado,
    ejecutarAccion,
    alContinuar,
    alPausar,
    alCancelar,
    alVerEventos,
    alReordenarPlan,
    alGuardarPlantilla,
    resultado,
    alCrearObjetivoPorFases,
    fases,
    mostrarTitulo = true,
    herramientasEnMenu = false,
    herramienta,
  }: {
    objetivo: ObjetivoPersistente;
    repo?: string;
    ocupado: boolean;
    ejecutarAccion: (fn: () => Promise<unknown>, mensaje?: string) => void;
    alContinuar: (obj: ObjetivoPersistente) => void;
    alPausar: (obj: ObjetivoPersistente) => void;
    alCancelar: (obj: ObjetivoPersistente) => void;
    alVerEventos: (id: string) => void;
    alReordenarPlan: (obj: ObjetivoPersistente, orden: string[]) => void;
    alGuardarPlantilla: (obj: ObjetivoPersistente, nombre: string) => void;
    resultado?: ResultadoAccion;
    fases: Snippet;
    mostrarTitulo?: boolean;
    herramientasEnMenu?: boolean;
    herramienta?: HerramientaTarea;
    alCrearObjetivoPorFases: (plantilla: Record<string, unknown>, opciones: { concurrenciaMaximaFases: number; repartirCuentas: boolean; cuentasFases: Record<string, string>; cuentasReparto?: Record<string, string[]> }) => Promise<void>;
  } = $props();

  let ordenPlanInput = $state('');
  let nombrePlantillaInput = $state('');

  const urgente = $derived(requiereAtencionOperador(objetivo));
  const ventanas = $derived(presentarVentanas(objetivo.politica.ventanas_utc));
  const vencimiento = $derived(presentarVencimiento(objetivo.politica.vence_en));
  // Si una tarea ya muestra su propio «Continuar fase», el botón general sobra.
  const hayAprobacionEnTarjeta = $derived(objetivo.tareas.some(reservaContinuarFase));
  const promptFaseUnica = $derived(
    objetivo.tareas.length === 1
      ? (objetivo.tareas[0]?.objetivo_agente || objetivo.tareas[0]?.criterio || objetivo.titulo || '').trim()
      : '',
  );

  function manejarReordenar(e: SubmitEvent) {
    e.preventDefault();
    const orden = ordenPlanInput
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    alReordenarPlan(objetivo, orden);
  }

  function manejarGuardarPlantilla(e: SubmitEvent) {
    e.preventDefault();
    alGuardarPlantilla(objetivo, nombrePlantillaInput.trim());
  }
</script>

<article class="col-detalle">
  {#if mostrarTitulo}
  <div class="blq-cab">
    <div>
      <h2 class="detalle-h2" title={`Id interno: ${objetivo.id}`}>{objetivo.titulo}</h2>
    </div>
    <span
      class="badge-est"
      class:curso={objetivo.estado === 'en_curso'}
      class:espera={urgente || objetivo.estado === 'esperando_operador' || objetivo.estado === 'bloqueado'}
      class:verif={objetivo.estado === 'verificado'}
    >
      {etiquetaEstadoObjetivo(objetivo.estado)}
    </span>
  </div>

  {/if}
  <!-- Avisos del objetivo -->
  {#if !herramienta && objetivo.avisos?.length > 0}
    <div class="avisos-caja">
      <strong>Avisos del motor</strong>
      <ul>
        {#each objetivo.avisos as av, i (i)}
          <li>{av}</li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if !herramienta}{@render fases()}{/if}
  {#if !herramientasEnMenu || herramienta}
  <div class="herramientas-tarea">
  {#if !herramienta || herramienta === 'claves'}
    {#key objetivo.id}<TarjetaSecretos objetivo={objetivo.id} tareas={objetivo.tareas} enDialogo={herramienta === 'claves'} />{/key}
  {/if}

  {#snippet permisos()}
    <div class="contenido-permisos">
      <PermisosTarea {objetivo} {ocupado} {ejecutarAccion} />
      <div class="politica-resumen">
        <div class="dato-pol">
          <span class="mono">Modo de autonomía</span>
          <strong>{etiquetaModo(objetivo.politica.modo)}</strong>
        </div>
        <div class="dato-pol">
          <span class="mono">Intentos por agente / Totales</span>
          <strong>{objetivo.politica.intentos_por_agente} / {objetivo.politica.intentos_totales}</strong>
        </div>
        <div class="dato-pol">
          <span class="mono">Pausa por estancamiento</span>
          <strong>{objetivo.politica.estancamiento} errores idénticos</strong>
        </div>
        {#if objetivo.politica.max_invocaciones}
          <div class="dato-pol">
            <span class="mono">Invocaciones reservadas</span>
            <strong>{objetivo.invocaciones_reservadas} / {objetivo.politica.max_invocaciones}</strong>
          </div>
        {/if}
        {#if objetivo.politica.vence_en !== undefined}
          <div class="dato-pol">
            <span class="mono">Vencimiento</span>
            {#if vencimiento}
              <strong>Hora local del equipo: {vencimiento.local}</strong>
              <strong>Instante UTC: {vencimiento.utc}</strong>
            {:else}
              <strong>Vencimiento guardado inválido; no se puede interpretar como una fecha válida.</strong>
            {/if}
          </div>
        {/if}
      </div>

      <section class="horario-resumen" aria-label="Restricciones horarias">
        <strong>Ventanas de nuevos intentos</strong>
        <ul>{#each ventanas as ventana}<li>{ventana}</li>{/each}</ul>
        <p>Las ventanas limitan nuevos intentos de trabajo pendiente. No detienen una misión activa al llegar
          la hora final ni programan repeticiones. Las automatizaciones recurrentes siguen pendientes.</p>
        <p>Quimera y el equipo deben estar funcionando; el equipo dormido no ejecuta trabajo y no se recuperan
          automáticamente ejecuciones perdidas.</p>
        <p>Con o sin ventana, siguen vigentes la pausa, las dependencias, el vencimiento y los límites del motor.
          Una ventana abierta no garantiza un inicio inmediato.</p>
      </section>
    </div>
  {/snippet}

  {#snippet administrar()}
    <div class="contenido-permisos administrar">
      <p class="alcance">Esto afecta a toda la tarea.</p>
      <!-- Botones de Acción sobre el Objetivo -->
      <div class="acciones-objetivo">
        {#if objetivo.pausado && !objetivo.cancelado && !objetivo.vencido && !hayAprobacionEnTarjeta}
          <button
            type="button"
            class="b primario"
            disabled={ocupado}
            onclick={() => alContinuar(objetivo)}
          >
            <Icono nombre="play" />
            <span>Continuar tarea</span>
          </button>
        {:else if !objetivo.pausado && !objetivo.cancelado}
          <button
            type="button"
            class="b"
            disabled={ocupado}
            onclick={() => alPausar(objetivo)}
          >
            <span>Pausar nuevos intentos</span>
          </button>
        {/if}

        {#if !objetivo.cancelado}
          <button
            type="button"
            class="b peligro"
            disabled={ocupado}
            onclick={() => alCancelar(objetivo)}
          >
            <span>Cancelar objetivo</span>
          </button>
        {/if}

        <button
          type="button"
          class="b"
          disabled={ocupado}
          onclick={() => alVerEventos(objetivo.id)}
        >
          <Icono nombre="reloj" />
          <span>Ver eventos e historial</span>
        </button>
      </div>

      <!-- Reordenación del Plan (cuando esté en pausa) -->
      {#if objetivo.pausado && !objetivo.cancelado && objetivo.tareas.length > 1}
        <details use:plegable class="plegable-plan">
          <summary>Reordenar plan de tareas (Revisión {objetivo.revision_plan})</summary>
          <form class="form-reordenar" onsubmit={manejarReordenar}>
            <label class="campo-reordenar">
              <span class="etiqueta">Nuevo orden de IDs de tareas (separados por coma):</span>
              <input
                type="text"
                placeholder={objetivo.tareas.map((t) => t.id).join(', ')}
                bind:value={ordenPlanInput}
                disabled={ocupado}
                required
              />
            </label>
            <button type="submit" class="b" disabled={ocupado}>
              <Icono nombre="ordenar" />
              <span>Guardar nuevo orden</span>
            </button>
          </form>
        </details>
      {/if}

      <!-- Guardar como plantilla -->
      <details use:plegable class="plegable-plantilla">
        <summary>Guardar configuración como plantilla</summary>
        <form class="form-reordenar" onsubmit={manejarGuardarPlantilla}>
          <label class="campo-reordenar">
            <span class="etiqueta">Nombre de la plantilla:</span>
            <input
              type="text"
              placeholder="ej: plantilla-crm-pers"
              maxlength="100"
              bind:value={nombrePlantillaInput}
              disabled={ocupado}
              required
            />
          </label>
          <button type="submit" class="b" disabled={ocupado}>
            Guardar plantilla
          </button>
        </form>
      </details>

      {#if objetivo.tareas.length === 1 && promptFaseUnica}
        <FasesPrevistas
          prompt={promptFaseUnica}
          {repo}
          agente={objetivo.tareas[0]?.agentes[0] ?? 'codex'}
          onCrear={(opciones) => alCrearObjetivoPorFases({
            solicitud_id: crypto.randomUUID(), titulo: objetivo.titulo, politica: {
              ...objetivo.politica,
              concurrencia_maxima_fases: opciones.concurrenciaMaximaFases,
              repartir_cuentas: opciones.repartirCuentas,
            },
            tareas: [{ id: 'plantilla', criterio: objetivo.tareas[0].criterio, depende_de: [], revision_manual: true,
              cuenta: objetivo.tareas[0].cuenta ?? undefined, variantes: objetivo.tareas[0].variantes ?? [] }],
          }, opciones)}
          concurrenciaMaximaFases={objetivo.politica.concurrencia_maxima_fases ?? 1}
          repartirCuentas={objetivo.politica.repartir_cuentas ?? false}
        />
      {/if}
      {#if resultado}
        <p class="resultado" class:error={resultado.error} role={resultado.error ? 'alert' : 'status'}>
          {#if resultado.confirmacion}{#key resultado.confirmacion}<Confirmacion marca={resultado.confirmacion} />{/key}{/if}
          {resultado.texto}
        </p>
      {/if}
    </div>
  {/snippet}

  {#if herramienta === 'permisos'}
    {@render permisos()}
  {:else if herramienta === 'administrar'}
    {@render administrar()}
  {:else if !herramienta}
    <details use:plegable class="permisos-autonomia"><summary>Permisos y autonomía</summary>{@render permisos()}</details>
    <details use:plegable class="permisos-autonomia"><summary>Administrar tarea</summary>{@render administrar()}</details>
  {/if}
  </div>
  {/if}
</article>

<style>
  .col-detalle {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .blq-cab { display:flex; flex-wrap:wrap; justify-content:space-between; align-items:center; gap:var(--s2); }
  .herramientas-tarea { display:grid; min-width:0; }
  .detalle-h2 {
    overflow-wrap:anywhere;
    font-size: var(--f-base);
    margin: 4px 0 0;
    color: var(--txt);
  }
  .badge-est {
    padding: 3px 8px;
    border-radius: 99px;
    font: 600 0.6875rem var(--mono);
    background: var(--panel);
    color: var(--txt2);
  }
  .badge-est.curso {
    background: var(--sel);
    color: var(--pri-t);
  }
  .badge-est.espera {
    background: var(--atnf);
    color: var(--atn);
  }
  .badge-est.verif {
    background: color-mix(in srgb, var(--ok) 20%, transparent);
    color: var(--ok);
  }

  .permisos-autonomia {
    padding: 0 6px;
    border-top:1px solid var(--linea);
    overflow-wrap: anywhere;
  }
  .permisos-autonomia > summary {
    cursor: pointer;
    font-weight: 600;
    min-height: 36px;
    align-content: center;
  }
  .contenido-permisos {
    display: grid;
    gap: 8px;
    margin-block: 6px 10px;
  }
  .politica-resumen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(180px, 100%), 1fr));
    gap: 10px;
  }
  .dato-pol {
    border-bottom: 1px solid var(--linea);
    padding: 4px;
    display: grid;
    gap: 2px;
  }
  .dato-pol strong {
    font-size: 0.84375rem;
    color: var(--txt);
    overflow-wrap: anywhere;
  }
  .horario-resumen {
    font-size: 0.84375rem;
    line-height: 1.5;
    color: var(--txt2);
  }
  .horario-resumen strong { color: var(--txt); }
  .horario-resumen p, .horario-resumen ul { margin: 6px 0; }

  .avisos-caja {
    background: var(--atnf);
    border: 1px solid color-mix(in srgb, var(--atn) 25%, transparent);
    border-radius: var(--r-sm);
    padding: 10px 14px;
    font-size: 0.78125rem;
  }
  .avisos-caja ul {
    margin: 4px 0 0;
    padding-left: 18px;
  }

  .acciones-objetivo {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    border-bottom: 1px solid var(--linea);
    padding-bottom: 14px;
  }
  .plegable-plan, .plegable-plantilla {
    border-bottom: 1px solid var(--linea);
    padding: 6px 2px;
  }
  .plegable-plan summary, .plegable-plantilla summary {
    font-size: 0.8125rem;
    font-weight: 600;
    cursor: pointer;
  }
  .form-reordenar {
    margin-top: 10px;
    display: flex;
    gap: 8px;
    align-items: flex-end;
  }
  .campo-reordenar {
    flex: 1;
    display: grid;
    gap: 4px;
  }
  .campo-reordenar input {
    height: 36px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--linea2);
    background: var(--bg);
    color: var(--txt);
    font: 0.8125rem var(--mono);
  }

  .administrar { min-width:0; }
  .administrar .b { white-space:normal; max-width:100%; }
  .alcance, .resultado { margin:0; }
  .alcance { color:var(--txt2); }
  .resultado { color:var(--ok); }
  .resultado.error { color:var(--rojo); }
  .campo-reordenar, .campo-reordenar input { min-width:0; }
  @media (any-pointer:coarse) { .permisos-autonomia > summary { min-height:44px; } }
  @container ventana (max-width:520px) {
    .form-reordenar { display:grid; align-items:stretch; }
    .form-reordenar .b { justify-self:start; }
  }
</style>
