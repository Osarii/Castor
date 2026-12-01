<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    servicioObjetivos,
    type DiagnosticoProveedores,
    type DiagnosticoPlanHost,
  } from '$lib/servicios/objetivos';

  let {
    objetivoId,
    alCerrar,
  }: {
    objetivoId?: string;
    alCerrar: () => void;
  } = $props();

  let cargando = $state(true);
  let guardandoObs = $state(false);
  let error = $state<string | null>(null);
  let aviso = $state<string | null>(null);

  let proveedores = $state<DiagnosticoProveedores | null>(null);
  let planHost = $state<DiagnosticoPlanHost | null>(null);

  // Formulario de validación de host
  let tipoComprobacion = $state('continuidad');
  let resultadoAprobado = $state(true);
  let notasObservacion = $state('');

  const COMPROBACIONES = {
    continuidad: 'La misión continúa al cerrar el cliente',
    recuperacion: 'El reinicio conserva los intentos y la evidencia',
    sustitucion: 'El motor cambia al implementador autorizado',
    paralelismo: 'Dos proyectos avanzan sin compartir su ejecución',
  };

  onMount(() => {
    void diagnosticar();
  });

  async function diagnosticar() {
    cargando = true;
    error = null;
    try {
      const [prov, host] = await Promise.all([
        servicioObjetivos.comprobarProveedores(),
        servicioObjetivos.comprobarPlanHost(objetivoId),
      ]);
      proveedores = prov;
      planHost = host;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      cargando = false;
    }
  }

  async function registrarObservacion(e: SubmitEvent) {
    e.preventDefault();
    if (!objetivoId || guardandoObs) return;
    const texto = notasObservacion.trim();
    if (!texto) {
      error = 'Escriba una observación sobre la prueba en el host';
      return;
    }

    guardandoObs = true;
    error = null;
    aviso = null;
    try {
      await servicioObjetivos.registrarValidacionHost(objetivoId, {
        comprobacion: tipoComprobacion,
        aprobada: resultadoAprobado,
        notas: texto,
        fecha: new Date().toISOString(),
      });
      notasObservacion = '';
      aviso = 'Observación de validación registrada con éxito en el objetivo.';
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      guardandoObs = false;
    }
  }
</script>

<Portal>
<div transition:suave|global class="modal-telon" role="dialog" tabindex="-1" use:focoDialogo={alCerrar} aria-modal="true" aria-labelledby="diag-titulo">
  <div class="modal-caja">
    <div class="modal-cab">
      <div>
        <span class="mono">DIAGNÓSTICO DEL SISTEMA</span>
        <h2 id="diag-titulo">Proveedores y entorno de host</h2>
      </div>
      <button type="button" class="btn-ic" onclick={alCerrar} aria-label="Cerrar modal">
        <Icono nombre="cerrar" />
      </button>
    </div>

    <p class="modal-desc">
      Comprobación del estado de los agentes (Codex, Antigravity, Claude) y el aislamiento del host antes de despachar intentos.
    </p>

    {#if aviso}
      <div class="alerta exito" role="status">
        <Icono nombre="check" />
        <span>{aviso}</span>
      </div>
    {/if}

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{error}</span>
      </div>
    {/if}

    {#if cargando}
      <div class="vacio">
        <Icono nombre="girando" clase="gira" />
        <p>Verificando disponibilidad de herramientas y permisos del host…</p>
      </div>
    {:else}
      <div class="seccion-diagnostico">
        <h3 class="sec-titulo">Proveedores de agentes</h3>
        <div class="grid-prov">
          <div class="card-prov" class:ok={proveedores?.codex}>
            <div class="cab-prov">
              <strong>Codex</strong>
              <span class="badge" class:ok={proveedores?.codex}>
                {proveedores?.codex ? 'Listo' : 'No disponible'}
              </span>
            </div>
            <p>Implementador nativo con sandbox en macOS.</p>
          </div>

          <div class="card-prov" class:ok={proveedores?.antigravity}>
            <div class="cab-prov">
              <strong>Antigravity</strong>
              <span class="badge" class:ok={proveedores?.antigravity}>
                {proveedores?.antigravity ? 'Listo' : 'No disponible'}
              </span>
            </div>
            <p>Implementador complementario para sustituciones.</p>
          </div>

          <div class="card-prov" class:ok={proveedores?.claude}>
            <div class="cab-prov">
              <strong>Claude</strong>
              <span class="badge" class:ok={proveedores?.claude}>
                {proveedores?.claude ? 'Listo' : 'No disponible'}
              </span>
            </div>
            <p>Supervisor y auditor de veredictos PASS / REPAIR / BLOCK.</p>
          </div>
        </div>

        {#if proveedores?.motivo_aislamiento}
          <p class="aviso-detalle"><b>Aislamiento:</b> {proveedores.motivo_aislamiento}</p>
        {/if}
        {#if proveedores?.motivo_git}
          <p class="aviso-detalle"><b>Git de confianza:</b> {proveedores.motivo_git}</p>
        {/if}

        <h3 class="sec-titulo" style="margin-top: 14px;">Compatibilidad del host</h3>
        <div class="card-host">
          <div class="fila-host">
            <span>Ejecución en host:</span>
            <strong class:ok-tx={planHost?.host_ok}>{planHost?.host_ok ? 'Aceptada' : 'No confirmada'}</strong>
          </div>
          <div class="fila-host">
            <span>Aislamiento compatible:</span>
            <strong class:ok-tx={planHost?.aislamiento_compatible}>
              {planHost?.aislamiento_compatible ? 'Compatible' : 'Incompatible'}
            </strong>
          </div>
          {#if planHost?.espera_turno}
            <p class="aviso-turno">Hay otro proyecto en curso. Este esperará su turno automáticamente.</p>
          {/if}
        </div>

        {#if objetivoId}
          <details use:plegable class="plegable-obs">
            <summary>Registrar validación observada en el host</summary>
            <form class="form-obs" onsubmit={registrarObservacion}>
              <label class="campo">
                <span class="etiqueta">Tipo de comprobación:</span>
                <select bind:value={tipoComprobacion} disabled={guardandoObs}>
                  {#each Object.entries(COMPROBACIONES) as [id, texto] (id)}
                    <option value={id}>{texto}</option>
                  {/each}
                </select>
              </label>

              <label class="campo">
                <span class="etiqueta">Resultado observado:</span>
                <select bind:value={resultadoAprobado} disabled={guardandoObs}>
                  <option value={true}>Superada</option>
                  <option value={false}>Pendiente o fallida</option>
                </select>
              </label>

              <label class="campo">
                <span class="etiqueta">Observaciones y notas del operador:</span>
                <textarea
                  rows="3"
                  maxlength="1000"
                  bind:value={notasObservacion}
                  disabled={guardandoObs}
                  placeholder="Detalles sobre el comportamiento verificado..."
                  required
                ></textarea>
              </label>

              <button
                type="submit"
                class="btn-pri"
                disabled={guardandoObs || !notasObservacion.trim()}
              >
                {guardandoObs ? 'Registrando…' : 'Registrar observación'}
              </button>
            </form>
          </details>
        {/if}
      </div>
    {/if}

    <div class="modal-pie">
      <button type="button" class="btn-sec" onclick={alCerrar}>Cerrar</button>
      <button type="button" class="btn-sec" disabled={cargando} onclick={diagnosticar}>
        <Icono nombre="girando" clase={cargando ? "gira" : ""} /> Recomprobar
      </button>
    </div>
  </div>
</div>
</Portal>

<style>
  .modal-telon {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    display: grid;
    place-items: center;
    padding: 20px;
    z-index: 1000;
  }
  .modal-caja {
    width: 100%;
    max-width: 620px;
    max-height: 88vh;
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
    font-size: 1.125rem;
    margin: 4px 0 0;
    color: var(--txt);
  }
  .modal-desc {
    margin: 0;
    font-size: 0.84375rem;
    color: var(--txt2);
    line-height: 1.45;
  }
  .alerta {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
  }
  .alerta.exito {
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    color: var(--ok);
    border: 1px solid var(--ok);
  }
  .alerta.error {
    background: var(--atnf);
    color: var(--atn);
    border: 1px solid color-mix(in srgb, var(--atn) 25%, transparent);
  }
  .vacio {
    padding: 40px 20px;
    text-align: center;
    display: grid;
    place-items: center;
    gap: 8px;
    color: var(--txt2);
  }
  .seccion-diagnostico {
    display: grid;
    gap: 8px;
  }
  .sec-titulo {
    font-size: 0.84375rem;
    margin: 0 0 6px;
    color: var(--txt2);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    font-family: var(--mono);
  }
  .grid-prov {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: 10px;
  }
  .card-prov {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 12px;
    display: grid;
    gap: 6px;
  }
  .card-prov.ok {
    border-color: color-mix(in srgb, var(--ok) 40%, transparent);
  }
  .cab-prov {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .badge {
    font: 0.6875rem var(--mono);
    padding: 2px 6px;
    border-radius: 99px;
    background: var(--atnf);
    color: var(--atn);
  }
  .badge.ok {
    background: color-mix(in srgb, var(--ok) 20%, transparent);
    color: var(--ok);
  }
  .card-prov p {
    margin: 0;
    font-size: 0.75rem;
    color: var(--txt2);
    line-height: 1.35;
  }
  .aviso-detalle {
    margin: 6px 0 0;
    font-size: 0.78125rem;
    color: var(--txt2);
  }
  .card-host {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 12px 14px;
    display: grid;
    gap: 6px;
    font-size: 0.8125rem;
  }
  .fila-host {
    display: flex;
    justify-content: space-between;
  }
  .ok-tx {
    color: var(--ok);
  }
  .aviso-turno {
    margin: 6px 0 0;
    font-size: 0.75rem;
    color: var(--atn);
  }
  .plegable-obs {
    margin-top: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 12px;
  }
  .plegable-obs summary {
    font-size: 0.8125rem;
    font-weight: 600;
    cursor: pointer;
  }
  .form-obs {
    margin-top: 10px;
    display: grid;
    gap: 10px;
  }
  .campo {
    display: grid;
    gap: 4px;
  }
  .etiqueta {
    font-size: 0.78125rem;
    color: var(--txt2);
  }
  select, textarea {
    width: 100%;
    border-radius: 8px;
    border: 1px solid var(--linea2);
    background: var(--bg);
    color: var(--txt);
    font: 0.8125rem var(--sans);
    padding: 8px 10px;
  }
  .modal-pie {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    border-top: 1px solid var(--linea);
    padding-top: 12px;
    margin-top: auto;
  }
  .btn-pri {
    height: 34px;
    padding: 0 16px;
    border-radius: 9px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.8125rem;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-sec {
    height: 34px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .btn-pri:disabled, .btn-sec:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
