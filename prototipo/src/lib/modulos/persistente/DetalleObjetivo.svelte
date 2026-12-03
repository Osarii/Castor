<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import PermisosTarea from '$lib/modulos/permisos/PermisosTarea.svelte';
  import FasesPrevistas from './FasesPrevistas.svelte';
  import ActividadEnVivo from './ActividadEnVivo.svelte';
  import TarjetaSecretos from './TarjetaSecretos.svelte';
  import { presentarVentanas, presentarVencimiento } from './horarioPresentacion';
  import {
    etiquetaEstadoObjetivo,
    etiquetaEstadoTarea,
    etiquetaModo,
    requiereAtencionOperador,
    siguientePasoTarea,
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
    alAprobarTarea,
    alDescartarTarea,
    alRevisarRecuperacion,
    alConfirmarBase,
    alAbrirDivision,
    alPrepararReversion,
    alRecuperarUltima,
    alCrearObjetivoPorFases,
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
    alAprobarTarea: (objId: string, tareaId: string, origen: string) => void;
    alDescartarTarea: (objId: string, tareaId: string) => void;
    alRevisarRecuperacion: (objId: string, tareaId: string) => void;
    alConfirmarBase: (objId: string, tareaId: string, base: string) => void;
    alAbrirDivision: (objId: string, tareaId: string, revision: number) => void;
    alPrepararReversion: (objId: string, tareaId: string, candidato: string) => void;
    alRecuperarUltima: (objId: string, tareaId: string) => void;
    alCrearObjetivoPorFases: (plantilla: Record<string, unknown>, opciones: { concurrenciaMaximaFases: number; repartirCuentas: boolean; cuentasFases: Record<string, string>; cuentasReparto?: Record<string, string[]> }) => Promise<void>;
  } = $props();

  let baseCommitInputs = $state<Record<string, string>>({});
  let candidatoReversionInputs = $state<Record<string, string>>({});
  let ordenPlanInput = $state('');
  let nombrePlantillaInput = $state('');

  const urgente = $derived(requiereAtencionOperador(objetivo));
  const ventanas = $derived(presentarVentanas(objetivo.politica.ventanas_utc));
  const vencimiento = $derived(presentarVencimiento(objetivo.politica.vence_en));
  // Si una tarea ya muestra su propio «Continuar fase», el botón general sobra.
  const hayAprobacionEnTarjeta = $derived(
    objetivo.tareas.some(
      (t) =>
        t.estado === 'esperando_aprobacion' ||
        (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0)
    )
  );
  const verificadas = $derived(objetivo.tareas.filter((t) => t.estado === 'verificada').length);
  const promptFaseUnica = $derived(
    objetivo.tareas.length === 1
      ? (objetivo.tareas[0]?.criterio || objetivo.titulo || '').trim()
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

<main class="col-detalle blq">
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

  <details use:plegable class="tarjeta permisos-autonomia">
    <summary>Permisos y autonomía</summary>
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
  </details>

  {#key objetivo.id}<TarjetaSecretos objetivo={objetivo.id} tareas={objetivo.tareas} />{/key}

  <!-- Avisos del objetivo -->
  {#if objetivo.avisos?.length > 0}
    <div class="avisos-caja">
      <span class="mono">AVISOS DEL MOTOR</span>
      <ul>
        {#each objetivo.avisos as av, i (i)}
          <li>{av}</li>
        {/each}
      </ul>
    </div>
  {/if}

  <!-- Botones de Acción sobre el Objetivo -->
  <div class="acciones-objetivo">
    {#if objetivo.pausado && !objetivo.cancelado && !objetivo.vencido && !hayAprobacionEnTarjeta}
      <button
        type="button"
        class="btn-pri"
        disabled={ocupado}
        onclick={() => alContinuar(objetivo)}
      >
        <Icono nombre="play" />
        <span>Continuar fase · gastará cuota del agente</span>
      </button>
    {:else if !objetivo.pausado && !objetivo.cancelado}
      <button
        type="button"
        class="btn-sec"
        disabled={ocupado}
        onclick={() => alPausar(objetivo)}
      >
        <span>Pausar nuevos intentos</span>
      </button>
    {/if}

    {#if !objetivo.cancelado}
      <button
        type="button"
        class="btn-sec btn-peligro"
        disabled={ocupado}
        onclick={() => alCancelar(objetivo)}
      >
        <span>Cancelar objetivo</span>
      </button>
    {/if}

    <button
      type="button"
      class="btn-sec"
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
        <button type="submit" class="btn-sec" disabled={ocupado}>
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
      <button type="submit" class="btn-sec" disabled={ocupado}>
        Guardar plantilla
      </button>
    </form>
  </details>

  <!-- Lista de Tareas del Objetivo -->
  <section class="seccion-tareas" aria-label="Tareas del objetivo">
    <div class="sec-cab">
      <h3>Plan de tareas ({objetivo.tareas.length})</h3>
      <span class="mono">{verificadas}/{objetivo.tareas.length} completadas</span>
    </div>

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

    <ol class="lista-tareas">
      {#each objetivo.tareas as t, i (t.id)}
        {@const guiaSiguiente = siguientePasoTarea(t, objetivo.politica.intentos_totales)}
        {@const claveCommit = `${objetivo.id}:${t.id}`}
        <li class="item-tarea" class:tarea-urgente={t.estado === 'esperando_aprobacion' || t.estado === 'bloqueada'}>
          <div class="tarea-cab">
            <div class="tarea-tit">
              <strong class="tarea-nombre" title={`Id interno: ${t.id}`}>Fase {i + 1}</strong>
              <span
                class="badge-est"
                class:curso={t.estado === 'en_curso'}
                class:espera={t.estado === 'esperando_aprobacion' || t.estado === 'bloqueada'}
                class:verif={t.estado === 'verificada'}
              >
                {etiquetaEstadoTarea(t.estado)}
              </span>
            </div>

            <!-- Intentos -->
            <div class="tarea-intentos mono">
              <span>Agente: {t.intentos_agente}/{objetivo.politica.intentos_por_agente}</span>
              <span>·</span>
              <span>Total: {t.intentos}/{objetivo.politica.intentos_totales}</span>
            </div>
          </div>

          <p class="tarea-criterio">{t.criterio}</p>

          <div class="tarea-metas">
            {#if t.depende_de?.length}
              <span class="meta-tag mono">Depende de: {t.depende_de.join(', ')}</span>
            {/if}
            {#if t.agentes?.length}
              <span class="meta-tag mono">Implementadores: {t.agentes.join(' → ')}</span>
            {/if}
            {#if t.revision_manual}
              <span class="meta-tag mono">Revisión manual activa</span>
            {/if}
            {#if t.archivos_aceptacion?.length}
              <span class="meta-tag mono">Aceptación: {t.archivos_aceptacion.join(', ')}</span>
            {/if}
          </div>

          {#if t.motivo}
            <div class="tarea-motivo">
              <span class="mono">Último informe:</span>
              <p>{t.motivo}</p>
            </div>
          {/if}

          {#if t.candidato_reversion}
            <div class="tarea-motivo">
              <span class="mono">Reversión preparada:</span>
              <p><code>{t.candidato_reversion.commit}</code> <span class="mono">(ref: <code>{t.candidato_reversion.referencia}</code>)</span></p>
            </div>
          {/if}

          {#if t.estado === 'en_curso'}
            <ActividadEnVivo
              mision={t.mision ?? ''}
              activa={t.estado === 'en_curso'}
              criterio={t.criterio}
              promptBase={objetivo.titulo}
            />
          {/if}

          {#if guiaSiguiente}
            <div class="tarea-guia">
              <Icono nombre="alerta" />
              <span>{guiaSiguiente}</span>
            </div>
          {/if}

          <!-- Desglose de uso -->
          {#if t.uso_intentos && t.uso_intentos.length > 0}
            <details use:plegable class="plegable-uso">
              <summary>Desglose de uso por intento ({t.uso_intentos.length})</summary>
              <ul class="lista-uso">
                {#each t.uso_intentos as u (u.mision)}
                  <li>
                    <span class="mono">{u.agente}</span> ·
                    <span>{u.reservadas} invocaciones reservadas</span>
                    {#if u.uso_observado}
                      · <span>Duración: {((u.uso_observado.duracion_ms ?? 0) / 1000).toFixed(1)} s</span>
                    {/if}
                  </li>
                {/each}
              </ul>
            </details>
          {/if}

          <!-- Acciones específicas de la tarea -->
          <div class="tarea-acciones">
            {#if (t.estado === 'parcial' || t.estado === 'fallida') && t.checkpoint}
              <button type="button" class="btn-sec" aria-label={`${t.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'} ${t.criterio || t.id}`} disabled={ocupado} onclick={() => alRecuperarUltima(objetivo.id, t.id)}>
                <Icono nombre="play" />
                <span>{t.estado === 'fallida' ? 'Reanudar fase' : 'Recuperar última entrega'}</span>
              </button>
            {/if}
            {#if t.estado === 'bloqueada' || (t.estado === 'esperando_aprobacion' && t.motivo?.startsWith('BLOQUEO:'))}
              <button
                type="button"
                class="btn-pri"
                disabled={ocupado}
                onclick={() => alRevisarRecuperacion(objetivo.id, t.id)}
              >
                <Icono nombre="escudo" />
                <span>Desbloquear tras revisión de recuperación</span>
              </button>
            {/if}

            {#if (t.estado === 'esperando_aprobacion' && !t.motivo?.startsWith('BLOQUEO:')) || (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0)}
              <button
                type="button"
                class="btn-pri"
                disabled={ocupado || objetivo.cancelado || objetivo.vencido}
                onclick={() => alAprobarTarea(objetivo.id, t.id, 'boton:DetalleObjetivo')}
              >
                <Icono nombre="check" />
                <span>Continuar fase · gastará cuota del agente</span>
              </button>
            {/if}

            {#if t.depende_de?.length > 0 && t.intentos === 0 && !t.base_integrada && !objetivo.cancelado}
              <div class="confirmar-base-bloque">
                <input
                  type="text"
                  placeholder="SHA-1 de base integrada (40 hex)"
                  pattern="[0-9a-fA-F]{40}"
                  bind:value={baseCommitInputs[claveCommit]}
                  disabled={ocupado}
                />
                <button
                  type="button"
                  class="btn-sec"
                  disabled={ocupado || !baseCommitInputs[claveCommit]}
                  onclick={() => alConfirmarBase(objetivo.id, t.id, baseCommitInputs[claveCommit] || '')}
                >
                  Confirmar base commit integrada
                </button>
              </div>
            {/if}

            {#if objetivo.pausado && !objetivo.cancelado && t.estado === 'pendiente' && t.intentos === 0 && !t.division_aplicada}
              <button
                type="button"
                class="btn-sec"
                disabled={ocupado}
                onclick={() => alAbrirDivision(objetivo.id, t.id, objetivo.revision_plan)}
              >
                <Icono nombre="nodo" />
                <span>Dividir por archivos</span>
              </button>
            {/if}

            {#if objetivo.pausado && !objetivo.cancelado && t.estado === 'verificada'}
              <div class="confirmar-base-bloque">
                <input
                  type="text"
                  placeholder="SHA-1 candidato verificado (40 hex)"
                  pattern="[0-9a-fA-F]{40}"
                  bind:value={candidatoReversionInputs[claveCommit]}
                  disabled={ocupado}
                />
                <button
                  type="button"
                  class="btn-sec"
                  disabled={ocupado || !candidatoReversionInputs[claveCommit]}
                  onclick={() => alPrepararReversion(objetivo.id, t.id, candidatoReversionInputs[claveCommit] || '')}
                >
                  Preparar reversión
                </button>
              </div>
            {/if}

            {#if ['pendiente', 'esperando_aprobacion', 'fallida'].includes(t.estado)}
              <button
                type="button"
                class="btn-sec btn-peligro-sm"
                disabled={ocupado || objetivo.cancelado}
                onclick={() => alDescartarTarea(objetivo.id, t.id)}
              >
                <span>Descartar tarea</span>
              </button>
            {/if}
          </div>
        </li>
      {/each}
    </ol>
  </section>
</main>

<style>
  .col-detalle {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .detalle-h2 {
    font-size: 1.25rem;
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
    padding: 12px 16px;
    overflow-wrap: anywhere;
  }
  .permisos-autonomia > summary {
    cursor: pointer;
    font-weight: 600;
  }
  .contenido-permisos {
    display: grid;
    gap: 16px;
    margin-top: 12px;
  }
  .politica-resumen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(180px, 100%), 1fr));
    gap: 10px;
  }
  .dato-pol {
    background: var(--panel);
    border-radius: var(--r-sm);
    padding: 10px 12px;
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
  .btn-peligro {
    color: var(--rojo);
    border-color: var(--rojo);
  }
  .btn-peligro-sm {
    min-height: 36px;
    height: auto;
    padding: 0 10px;
    font-size: 0.71875rem;
    color: var(--rojo);
  }

  .plegable-plan, .plegable-plantilla {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    padding: 10px 12px;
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

  .seccion-tareas {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .sec-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .sec-cab h3 {
    margin: 0;
    font-size: 1rem;
  }
  .lista-tareas {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 12px;
  }
  .item-tarea {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .item-tarea.tarea-urgente {
    border-color: var(--atn);
  }
  .tarea-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tarea-tit {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tarea-nombre {
    font-size: 0.875rem;
  }
  .tarea-intentos {
    font-size: 0.71875rem;
    color: var(--txt3);
    display: flex;
    gap: 4px;
  }
  .tarea-criterio {
    margin: 0;
    font-size: 0.8125rem;
    color: var(--txt);
    line-height: 1.4;
  }
  .tarea-metas {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .meta-tag {
    background: var(--bg);
    border-radius: 6px;
    padding: 2px 6px;
    font-size: 0.6875rem;
    color: var(--txt2);
  }
  .tarea-motivo {
    background: var(--bg);
    border-radius: 6px;
    padding: 8px 10px;
    font-size: 0.75rem;
  }
  .tarea-motivo p {
    margin: 2px 0 0;
    color: var(--txt2);
  }
  .tarea-guia {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--atn);
    font-size: 0.78125rem;
    font-weight: 500;
  }
  .plegable-uso summary {
    font-size: 0.75rem;
    color: var(--txt2);
    cursor: pointer;
  }
  .lista-uso {
    margin: 6px 0 0;
    padding-left: 18px;
    font-size: 0.71875rem;
    color: var(--txt2);
  }
  .tarea-acciones {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
    margin-top: 4px;
    padding-top: 8px;
    border-top: 1px dashed var(--linea);
  }
  .confirmar-base-bloque {
    display: flex;
    gap: 6px;
    flex: 1;
  }
  .confirmar-base-bloque input {
    min-width: 0;
    height: 32px;
    padding: 0 8px;
    border-radius: 7px;
    border: 1px solid var(--linea2);
    background: var(--bg);
    color: var(--txt);
    font: 0.71875rem var(--mono);
    flex: 1;
  }
  @container ventana (max-width: 520px) {
    .confirmar-base-bloque { flex-wrap: wrap; flex-basis: 100%; }
    .confirmar-base-bloque input { flex-basis: 100%; }
  }
</style>

