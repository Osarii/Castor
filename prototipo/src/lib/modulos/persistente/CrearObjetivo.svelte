<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import SelectorPermisos from '$lib/modulos/permisos/SelectorPermisos.svelte';
  import { leerModoPredeterminado } from '$lib/modulos/permisos/servicio';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import Icono from '$lib/ui/Icono.svelte';
  import SelectorRoles from './SelectorRoles.svelte';
  import SelectorCuentaCodex from './SelectorCuentaCodex.svelte';
  import SelectorCuentaAgente from './SelectorCuentaAgente.svelte';
  import { DIAS_ISO, validarHorarioFormulario } from './horarioPresentacion';
  import {
    servicioObjetivos,
    type ModoObjetivo,
    type NuevoObjetivoInput,
    type VistaPreviaObjetivo,
  } from '$lib/servicios/objetivos';
  import {
    AGENTES,
    NOMBRE_AGENTE,
    aplicarRolesAManifiesto,
    auditorIndependiente,
    crearConfigRolesPorDefecto,
    validarConfigRolesMision,
    type Agente,
    type ConfigRolesMision,
  } from '$lib/util/rolesAgentes';

  let {
    proyectoId = '',
    repoPath = '',
    baseCommit = '',
    archivos = [],
    pruebas = [],
    comandoPruebas = '',
    alCerrar,
    alCrear,
  }: {
    proyectoId?: string;
    repoPath?: string;
    baseCommit?: string;
    archivos?: string[];
    pruebas?: string[];
    comandoPruebas?: string;
    alCerrar: () => void;
    alCrear: () => void;
  } = $props();

  let solicitudId = $state(crypto.randomUUID());
  let titulo = $state('');
  let permisos = $state(leerModoPredeterminado());
  const modo = $derived<ModoObjetivo>(permisos === 'estricto' ? 'supervisado' : 'autonomo_controlado');
  let intentosAgente = $state(3);
  let intentosTotales = $state(6);
  let estancamiento = $state(2);
  let maxInvocaciones = $state<number | undefined>(undefined);
  let maxFasesPorCorrida = $state<number | undefined>(undefined);
  let concurrenciaFases = $state(1);
  let repartirCuentas = $state(false);
  let venceEn = $state('');

  // Ventana UTC
  let habilitarVentana = $state(false);
  let horaInicio = $state('08:00');
  let horaFin = $state('18:00');
  let diasVentana = $state<number[]>([1, 2, 3, 4, 5]);

  // Modo de tareas
  let modoAvanzadoJson = $state(false);
  let planJson = $state('');

  // Tarea asistida
  let tareaId = $state('principal');
  let criterio = $state('');
  const revisionManual = $derived(permisos === 'estricto');
  let archivosAceptacionTexto = $state('');
  let dependenciasTexto = $state('');
  let roles = $state<ConfigRolesMision>(crearConfigRolesPorDefecto());
  let cuentaCodex = $state('');
  let cuentaClaude = $state('');
  let cuentaAgy = $state('');
  let cuentaFase = $state('');
  let cuentasFases = $state<Record<string, string>>({});
  const agentePrimario = $derived<Agente>(roles.implementador.agente);
  const agenteReemplazo = $derived<Agente>(
    AGENTES.find((a) => a !== roles.implementador.agente) ?? 'antigravity',
  );

  // Manifiestos S0 por defecto
  function generarManifiestoPorDefecto(agente: Agente, cfgRoles?: ConfigRolesMision) {
    const base: Record<string, unknown> = {
      schema: 'orchestor.mission/v1',
      name: 'Misión persistente Quimera',
      project: {
        id: proyectoId,
        repo: repoPath,
        base_commit: baseCommit,
        test_command: comandoPruebas,
      },
      objective: 'Implementar funcionalidad persistente verificable',
      plantilla: null,
      authorized_files: ['**'],
      assignments: [
        {
          id: 'principal',
          agent: agente,
          write_scope: ['**'],
        },
      ],
      budget: {
        max_provider_invocations: 12,
        max_repairs: 0,
      },
    };
    const finalObj = cfgRoles
      ? aplicarRolesAManifiesto(base, {
          ...cfgRoles,
          implementador: { ...cfgRoles.implementador, agente },
          auditor: { ...cfgRoles.auditor, agente: auditorIndependiente(agente, cfgRoles.auditor.agente) },
        })
      : base;
    return JSON.stringify(finalObj, null, 2);
  }

  let manifiestoJson = $state(generarManifiestoPorDefecto(ROLES_INICIALES().implementador.agente, ROLES_INICIALES()));
  let incluirReemplazo = $state(false);
  let manifiestoReemplazoJson = $state(generarManifiestoPorDefecto('antigravity', ROLES_INICIALES()));

  function ROLES_INICIALES(): ConfigRolesMision {
    return crearConfigRolesPorDefecto();
  }

  // Estados de carga y validación
  const EJEMPLO_PLAN_JSON = '[{ "id": "t1", "criterio": "...", "variantes": [...] }]';
  let validando = $state(false);
  let guardando = $state(false);
  let error = $state<string | null>(null);
  let vistaPrevia = $state<VistaPreviaObjetivo | null>(null);

  function construirSolicitud(): NuevoObjetivoInput {
    const { ventanas_utc, vence_en } = validarHorarioFormulario(habilitarVentana, horaInicio, horaFin, diasVentana, venceEn);
    let tareas = [];

    if (modoAvanzadoJson && planJson.trim()) {
      try {
        tareas = JSON.parse(planJson);
      } catch {
        throw new Error('El JSON del plan de tareas contiene errores de sintaxis');
      }
    } else {
      const valRoles = validarConfigRolesMision(roles);
      if (!valRoles.ok) throw new Error(valRoles.error);

      let manObj;
      try {
        manObj = JSON.parse(manifiestoJson);
      } catch {
        throw new Error('El manifiesto del agente primario no es un JSON válido');
      }

      const p = manObj?.project ?? {};
      if (!p.id || !p.repo || !p.base_commit) throw new Error('Falta el proyecto, el repositorio o el commit base en el manifiesto. Complétalos en la configuración del proyecto.');
      if (!manObj?.authorized_files?.length) throw new Error('Indica en el manifiesto qué archivos puede modificar el agente.');
      const manPrimario = aplicarRolesAManifiesto(manObj, roles);
      const variantes = [{ agente: agentePrimario, manifiesto: manPrimario }];

      if (incluirReemplazo) {
        let manReemplazo;
        try {
          manReemplazo = JSON.parse(manifiestoReemplazoJson);
        } catch {
          throw new Error('El manifiesto del implementador de reemplazo no es un JSON válido');
        }
        const rolesReemplazo: ConfigRolesMision = {
          supervisor: roles.supervisor,
          implementador: { ...roles.implementador, agente: agenteReemplazo, modelo: '' },
          auditor: { ...roles.auditor, agente: auditorIndependiente(agenteReemplazo, roles.auditor.agente) },
        };
        variantes.push({
          agente: agenteReemplazo,
          manifiesto: aplicarRolesAManifiesto(manReemplazo, rolesReemplazo),
        });
      }

      const deps = dependenciasTexto
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean);

      const archs = archivosAceptacionTexto
        .split('\n')
        .map((s) => s.trim())
        .filter(Boolean);

      tareas = [
        {
          id: tareaId.trim() || 'principal',
          criterio: criterio.trim(),
          depende_de: deps,
          variantes,
          revision_manual: revisionManual,
          archivos_aceptacion: archs,
          ...(cuentaFase ? { cuenta: cuentaFase } : {}),
        },
      ];
    }

    return {
      permisos_confirmados: permisos === 'completo',
      solicitud_id: solicitudId,
      titulo: titulo.trim(),
      ...(cuentaCodex ? { cuenta_codex: cuentaCodex } : {}),
      ...(cuentaClaude ? { cuenta_claude: cuentaClaude } : {}),
      ...(cuentaAgy ? { cuenta_agy: cuentaAgy } : {}),
      politica: {
        permisos,
        modo,
        intentos_por_agente: Number(intentosAgente),
        intentos_totales: Number(intentosTotales),
        sustituciones: Math.max(0, ...tareas.map((t: any) => (t.variantes?.length ?? 1) - 1)),
        estancamiento: Number(estancamiento),
        ...(ventanas_utc.length > 0 ? { ventanas_utc } : {}),
        ...(vence_en ? { vence_en } : {}),
        ...(maxInvocaciones ? { max_invocaciones: Number(maxInvocaciones) } : {}),
        ...(maxFasesPorCorrida !== undefined && maxFasesPorCorrida !== null ? { max_fases_por_corrida: Number(maxFasesPorCorrida) } : {}),
        concurrencia_maxima_fases: Number(concurrenciaFases),
        repartir_cuentas: repartirCuentas,
      },
      tareas,
    };
  }

  async function previsualizar() {
    error = null;
    validando = true;
    vistaPrevia = null;
    try {
      const solicitud = construirSolicitud();
      const res = await servicioObjetivos.previsualizar(solicitud);
      vistaPrevia = res;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      validando = false;
    }
  }

  async function guardar() {
    error = null;
    guardando = true;
    try {
      const solicitud = construirSolicitud();
      await servicioObjetivos.crear(solicitud);
      alCrear();
      alCerrar();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      guardando = false;
    }
  }
</script>

<Portal>
<div class="modal-telon" transition:suave|global role="dialog" tabindex="-1" use:focoDialogo={alCerrar} aria-modal="true" aria-labelledby="crear-titulo">
  <div class="modal-caja">
    <div class="modal-cab">
      <div>
        <span class="mono">TRABAJO PERSISTENTE</span>
        <h2 id="crear-titulo">Crear nuevo objetivo persistente</h2>
      </div>
      <button type="button" class="btn-ic" onclick={alCerrar} aria-label="Cerrar modal">
        <Icono nombre="cerrar" />
      </button>
    </div>

    <p class="modal-desc">
      Los objetivos se guardan siempre en pausa. El operador humano debe autorizar el inicio del trabajo.
      Las políticas y límites son inmutables por los modelos de IA.
    </p>

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{error}</span>
      </div>
    {/if}

    <form class="form-crear" onsubmit={(e) => { e.preventDefault(); void guardar(); }}>
      <SelectorPermisos valor={permisos} deshabilitado={guardando || validando} alCambiar={valor => { permisos = valor; vistaPrevia = null; }} />
      <!-- Datos Generales -->
      <section class="bloque-form">
        <h3 class="sec-titulo">Definición principal</h3>
        <label class="campo">
          <span class="etiqueta">Título del objetivo (1–200 caracteres):</span>
          <input
            type="text"
            maxlength="200"
            bind:value={titulo}
            placeholder="ej: Migración del módulo persistente y pruebas de integración"
            required
            disabled={guardando || validando}
          />
        </label>
      </section>

      <!-- Política de Autonomía e Intentos -->
      <section class="bloque-form">
        <h3 class="sec-titulo">Política de intentos y límites</h3>
        <div class="grid-2">
          <div class="campo"><span class="etiqueta">Autonomía según permisos</span><p>{permisos === 'estricto' ? 'Aprobación por fase.' : 'Avance de las fases sin aprobaciones adicionales.'}</p></div>

          <label class="campo">
            <span class="etiqueta">Intentos por agente:</span>
            <input
              type="number"
              min="1"
              max="10"
              bind:value={intentosAgente}
              disabled={guardando || validando}
              required
            />
          </label>
        </div>

        <div class="grid-2">
          <label class="campo">
            <span class="etiqueta">Intentos totales:</span>
            <input
              type="number"
              min="1"
              max="50"
              bind:value={intentosTotales}
              disabled={guardando || validando}
              required
            />
          </label>

          <label class="campo">
            <span class="etiqueta">Pausar tras fallos idénticos (estancamiento):</span>
            <input
              type="number"
              min="1"
              max="10"
              bind:value={estancamiento}
              disabled={guardando || validando}
              required
            />
          </label>
        </div>

        <div class="grid-2">
          <label class="campo">
            <span class="etiqueta">Máximo de invocaciones reservadas (opcional):</span>
            <input
              type="number"
              min="1"
              placeholder="600 si se deja vacío"
              bind:value={maxInvocaciones}
              disabled={guardando || validando}
            />
          </label>

          <label class="campo">
            <span class="etiqueta">Vencimiento: fecha y hora local del equipo (opcional):</span>
            <input
              type="datetime-local"
              bind:value={venceEn}
              disabled={guardando || validando}
              aria-describedby="vencimiento-ayuda"
            />
            <span id="vencimiento-ayuda" class="modal-desc">Se guarda como un instante UTC usando la zona horaria del equipo.</span>
          </label>
        </div>

        <label class="campo">
          <span class="etiqueta">Máximo de fases por corrida (opcional):</span>
          <input type="number" min="1" step="1" aria-label="Máximo de fases por corrida" placeholder="Sin límite" bind:value={maxFasesPorCorrida} disabled={guardando || validando || permisos === 'estricto'} />
        </label>
        <label class="campo">
          <span class="etiqueta">Concurrencia máxima de fases (1 a 4):</span>
          <input type="number" min="1" max="4" step="1" aria-label="Concurrencia máxima de fases" bind:value={concurrenciaFases} disabled={guardando || validando} />
        </label>
        <label class="casilla"><input type="checkbox" aria-label="Repartir fases entre las cuentas marcadas" bind:checked={repartirCuentas} disabled={guardando || validando} /><span>Repartir fases entre las cuentas marcadas</span></label>

        <!-- Ventana UTC -->
        <label class="casilla">
          <input
            type="checkbox"
            bind:checked={habilitarVentana}
            disabled={guardando || validando}
          />
          <span>Limitar nuevos intentos a una ventana horaria UTC</span>
        </label>
        <p class="modal-desc">
          La ventana limita nuevos intentos de trabajo pendiente. No detiene una misión activa al llegar
          la hora final ni programa repeticiones. Las automatizaciones recurrentes siguen pendientes.
          Quimera y el equipo deben estar funcionando; el equipo dormido no ejecuta trabajo y no se
          recuperan automáticamente ejecuciones perdidas.
        </p>
        <p class="modal-desc">Con o sin ventana, siguen vigentes la pausa, las dependencias, el vencimiento y los límites del motor. Una ventana abierta no garantiza un inicio inmediato. El motor tiene la última palabra al validar el horario.</p>

        {#if habilitarVentana}
          <div class="grid-2 ventana-campos">
            <label class="campo">
              <span class="etiqueta">Hora de inicio (UTC):</span>
              <input type="time" bind:value={horaInicio} disabled={guardando || validando} />
            </label>
            <label class="campo">
              <span class="etiqueta">Hora de fin (UTC):</span>
              <input type="time" bind:value={horaFin} disabled={guardando || validando} />
            </label>
          </div>
          <fieldset class="dias-ventana" disabled={guardando || validando}>
            <legend>Días de inicio (UTC)</legend>
            {#each DIAS_ISO as dia, i}
              <label class="casilla"><input type="checkbox" bind:group={diasVentana} value={i + 1} /><span>{dia}</span></label>
            {/each}
          </fieldset>
          <p class="modal-desc">Ningún día seleccionado significa todos los días. Si el inicio es posterior al fin, termina al día siguiente y corresponde al día de inicio.</p>
        {:else}
          <p class="modal-desc">Sin restricción horaria</p>
        {/if}
      </section>

      <!-- Tareas y Manifiesto -->
      <section class="bloque-form">
        <div class="sec-cab">
          <h3 class="sec-titulo">Plan de trabajo y manifiesto S0</h3>
          <p class="modal-desc">Escritura por defecto: todo el proyecto. Puedes restringirla en el manifiesto avanzado. Git, secretos, enlaces y rutas externas están protegidos.</p>
          <button
            type="button"
            class="btn-toggle-modo"
            onclick={() => (modoAvanzadoJson = !modoAvanzadoJson)}
          >
            {modoAvanzadoJson ? 'Cambiar a formulario guiado' : 'Pegar JSON de tareas directamente'}
          </button>
        </div>

        {#if modoAvanzadoJson}
          <SelectorCuentaCodex bind:cuentaCodex proveedor="Codex" deshabilitado={guardando || validando} />
          <SelectorCuentaAgente proveedor="claude" bind:cuenta={cuentaClaude} deshabilitado={guardando || validando} />
          <SelectorCuentaAgente proveedor="agy" bind:cuenta={cuentaAgy} deshabilitado={guardando || validando} />
          <label class="campo">
            <span class="etiqueta">Arreglo JSON de tareas con variantes y contratos:</span>
            <textarea
              rows="8"
              class="mono-area"
              bind:value={planJson}
              placeholder={EJEMPLO_PLAN_JSON}
              disabled={guardando || validando}
            ></textarea>
          </label>
        {:else}
          {#if agentePrimario === 'codex'}<SelectorCuentaCodex bind:cuentaCodex={cuentaFase} deshabilitado={guardando || validando} />
          {:else if agentePrimario === 'claude'}<SelectorCuentaAgente proveedor="claude" bind:cuenta={cuentaFase} deshabilitado={guardando || validando} />
          {:else}<SelectorCuentaAgente proveedor="agy" bind:cuenta={cuentaFase} deshabilitado={guardando || validando} />{/if}
          <div class="grid-2">
            <label class="campo">
              <span class="etiqueta">Identificador de tarea:</span>
              <input
                type="text"
                maxlength="64"
                bind:value={tareaId}
                disabled={guardando || validando}
                required
              />
            </label>

            <label class="campo">
              <span class="etiqueta">Depende de (IDs separados por coma):</span>
              <input
                type="text"
                bind:value={dependenciasTexto}
                placeholder="ej: tarea-previa, tarea-base"
                disabled={guardando || validando}
              />
            </label>
          </div>

          <label class="campo">
            <span class="etiqueta">Criterio de aceptación para auditoría (1–2000 chars):</span>
            <textarea
              rows="2"
              bind:value={criterio}
              placeholder="El criterio describe lo que el auditor debe verificar tras las pruebas."
              disabled={guardando || validando}
              required
            ></textarea>
          </label>

          <label class="campo">
            <span class="etiqueta">Archivos de aceptación protegidos (uno por línea, excluidos del alcance de escritura):</span>
            <textarea
              rows="2"
              class="mono-area"
              bind:value={archivosAceptacionTexto}
              placeholder="tests/aceptacion.test.js"
              disabled={guardando || validando}
            ></textarea>
          </label>

          <p>La aprobación por fase se define con el modo de permisos: {revisionManual ? 'activada en Estricto' : 'desactivada'}.</p>

          <div class="bloque-roles">
            <span class="etiqueta">Agentes, modelos y esfuerzo por rol:</span>
            <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={guardando || validando} />
          </div>

          <label class="casilla">
            <input
              type="checkbox"
              bind:checked={incluirReemplazo}
              disabled={guardando || validando}
            />
            <span>Configurar variante de reemplazo ({NOMBRE_AGENTE[agenteReemplazo]})</span>
          </label>

          <label class="campo">
            <span class="etiqueta">Manifiesto S0 ({NOMBRE_AGENTE[agentePrimario]}):</span>
            <textarea
              rows="6"
              class="mono-area"
              bind:value={manifiestoJson}
              disabled={guardando || validando}
              required
            ></textarea>
          </label>

          {#if incluirReemplazo}
            <label class="campo">
              <span class="etiqueta">Manifiesto S0 de reemplazo ({NOMBRE_AGENTE[agenteReemplazo]}):</span>
              <textarea
                rows="6"
                class="mono-area"
                bind:value={manifiestoReemplazoJson}
                disabled={guardando || validando}
                required
              ></textarea>
            </label>
          {/if}
        {/if}
      </section>

      {#if vistaPrevia}
        <section class="bloque-previa" aria-live="polite">
          <div class="sec-cab">
            <h3 class="sec-titulo">Vista previa validada por el motor</h3>
            <span class="badge-ok">Validado OK</span>
          </div>
          <ul class="lista-previa">
            {#each vistaPrevia.tareas as t (t.id)}
              <li>
                <strong>{t.id}</strong> · {t.agentes.join(' → ')} ·
                <span class="mono">{t.invocaciones_por_intento} invocaciones por intento</span>
                <p class="criterio-previa">{t.criterio}</p>
                {#if t.contratos?.length}
                  <div class="contratos-previa">
                    {#each t.contratos as c (c.agente)}
                      <span class="mono">
                        {c.agente}: repo <code>{c.proyecto}</code> (base: <code>{c.base.slice(0, 8)}</code>)
                      </span>
                    {/each}
                  </div>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      <div class="modal-pie">
        <button
          type="button"
          class="btn-sec"
          disabled={guardando || validando}
          onclick={previsualizar}
        >
          {validando ? 'Validando…' : 'Validar y previsualizar'}
        </button>

        <button
          type="submit"
          class="btn-pri"
          disabled={guardando || validando || !titulo.trim()}
        >
          {guardando ? 'Guardando…' : 'Guardar objetivo en pausa'}
        </button>

        <button
          type="button"
          class="btn-sec"
          disabled={guardando || validando}
          onclick={alCerrar}
        >
          Cancelar
        </button>
      </div>
    </form>
  </div>
</div>
</Portal>

<style>
  .modal-telon {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    display: grid;
    place-items: center;
    padding: 20px;
    z-index: 1000;
  }
  .modal-caja {
    width: 100%;
    max-width: 760px;
    max-height: 90vh;
    overflow-y: auto;
    background: var(--panel);
    border-radius: var(--r-lg);
    box-shadow: var(--sombra-panel);
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    border: 1px solid var(--linea2);
  }
  .modal-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .modal-cab h2 {
    font-size: 1.25rem;
    margin: 4px 0 0;
    color: var(--txt);
  }
  .modal-desc {
    margin: 0;
    font-size: 0.84375rem;
    color: var(--txt2);
    line-height: 1.45;
  }
  .alerta.error {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    background: var(--atnf);
    color: var(--atn);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
  }
  .form-crear {
    display: grid;
    gap: 16px;
  }
  .bloque-form {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 16px;
    display: grid;
    gap: 12px;
  }
  .sec-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .sec-titulo {
    font-size: 0.84375rem;
    margin: 0;
    color: var(--txt2);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    font-family: var(--mono);
  }
  .btn-toggle-modo {
    font-size: 0.75rem;
    color: var(--pri-t);
    font-weight: 600;
  }
  .btn-toggle-modo:hover {
    text-decoration: underline;
  }
  .grid-2 {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 12px;
  }
  .dias-ventana {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    min-width: 0;
    font-size: 0.8125rem;
  }
  .campo {
    display: grid;
    gap: 4px;
  }
  .bloque-roles {
    display: grid;
    gap: 8px;
  }
  .etiqueta {
    font-size: 0.78125rem;
    font-weight: 600;
    color: var(--txt);
  }
  input[type='text'], input[type='number'], input[type='time'], input[type='datetime-local'], textarea {
    width: 100%;
    border-radius: 8px;
    border: 1px solid var(--linea2);
    background: var(--bg);
    color: var(--txt);
    font: 0.84375rem var(--sans);
    padding: 8px 10px;
  }
  .mono-area {
    font: 0.71875rem var(--mono);
    line-height: 1.4;
  }
  .casilla {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
    color: var(--txt);
    cursor: pointer;
  }
  .ventana-campos {
    margin-top: 4px;
  }
  .bloque-previa {
    background: var(--panel);
    border: 1px solid var(--pri);
    border-radius: var(--r-md);
    padding: 14px;
    display: grid;
    gap: 10px;
  }
  .badge-ok {
    font: 0.6875rem var(--mono);
    background: color-mix(in srgb, var(--ok) 20%, transparent);
    color: var(--ok);
    padding: 2px 6px;
    border-radius: 99px;
  }
  .lista-previa {
    margin: 0;
    padding-left: 18px;
    display: grid;
    gap: 8px;
  }
  .criterio-previa {
    margin: 2px 0;
    font-size: 0.78125rem;
    color: var(--txt2);
  }
  .contratos-previa {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
    font-size: 0.71875rem;
    color: var(--txt3);
  }
  .modal-pie {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    border-top: 1px solid var(--linea);
    padding-top: 14px;
  }
  .btn-pri {
    height: 38px;
    padding: 0 18px;
    border-radius: 9px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.8125rem;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-sec {
    height: 38px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
  }
  .btn-pri:disabled, .btn-sec:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
