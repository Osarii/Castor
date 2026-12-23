<script lang="ts">
  import { untrack } from 'svelte';
  import { alternarMovimiento, caja } from '$lib/ui/movimiento';
  import { modalNativo } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import ResumenAnalisisReforzado from './ResumenAnalisisReforzado.svelte';
  import { nombreTipoSingular } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import {
    formatearCommitCorto,
    formatearShaCorto,
    type ProyectoDestino,
  } from './instalacionModelo';
  import {
    PALABRA_CONFIRMACION_ACTIVAR,
    puedeConfirmarActivacionReforzada,
    type ElementoReforzado,
  } from './reforzadoModelo';
  import { servicioReforzado } from './reforzadoServicio';

  let {
    proyecto,
    elemento,
    alActivado,
    alCancelar,
  }: {
    proyecto: ProyectoDestino;
    elemento: ElementoReforzado;
    alActivado: (activado: ElementoReforzado) => void;
    alCancelar: () => void;
  } = $props();

  let paso = $state<1 | 2>(1);
  let confEjecucionRed = $state(false);
  let confAislamiento = $state(false);
  let confSegunda = $state(false);
  let textoConfirmacion = $state('');
  let activando = $state(false);
  let error = $state('');

  $effect(() => {
    const idEl = elemento.id;
    const sha = elemento.sha256Total;
    void sha;
    untrack(() => {
      if (!idEl) return;
      paso = 1;
      confEjecucionRed = false;
      confAislamiento = false;
      confSegunda = false;
      textoConfirmacion = '';
      activando = false;
      error = '';
    });
  });

  function alCancelarDialogo(evento: Event) {
    evento.preventDefault();
    if (!activando) alCancelar();
  }

  function avanzarASegunda() {
    if (!estadoPaso.ok) return;
    paso = 2;
    error = '';
  }

  async function confirmarActivacion() {
    if (activando || paso !== 2 || !estadoPaso.ok) return;
    activando = true;
    error = '';
    try {
      const activado = await servicioReforzado().activarReforzado({
        proyectoId: proyecto.id,
        id: elemento.id,
        commitSha: elemento.commitSha,
        sha256Total: elemento.sha256Total,
        primeraConfirmacion: true,
        segundaConfirmacion: true,
        confirmacionTexto: textoConfirmacion.trim(),
      });
      alActivado(activado);
    } catch (e) {
      error = limpiarErrorBiblioteca(e, 'No se pudo activar este elemento.');
      activando = false;
    }
  }

  const estadoPaso = $derived(
    puedeConfirmarActivacionReforzada(
      elemento,
      paso,
      confEjecucionRed,
      confAislamiento,
      confSegunda,
      textoConfirmacion,
    ),
  );
</script>

<dialog
  class="modal-quimera"
  use:modalNativo transition:alternarMovimiento|global={caja}
  aria-modal="true"
  aria-labelledby="titulo-activar-l5"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape' && !activando) { e.preventDefault(); alCancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <p class="contexto">
        Paso {paso} de 2 · {paso === 1 ? 'Primera confirmación' : 'Segunda confirmación'} · {nombreTipoSingular(elemento.tipo)}
      </p>
      <h3 id="titulo-activar-l5">Activar en {proyecto.nombre}: {elemento.name}</h3>
      <p class="nota mono">
        Commit {formatearCommitCorto(elemento.commitSha)} · sha256:{formatearShaCorto(elemento.sha256Total)}
      </p>
    </div>
    <BotonPagina variante="discreto" tamano="fila" disabled={activando} onclick={alCancelar} aria-label="Cancelar activación">
      <Icono nombre="cerrar" tamano={15} />
      Cerrar
    </BotonPagina>
  </header>

  <div class="contenido">
    <ol class="pasos-ind" aria-label="Progreso de activación">
      <li class:actual={paso === 1} class:hecho={paso === 2}>
        <span class="num">{paso === 2 ? '✓' : '1'}</span>
        <span>Revisión de riesgos y aislamiento</span>
      </li>
      <li class:actual={paso === 2}>
        <span class="num">2</span>
        <span>Confirmación escrita ({PALABRA_CONFIRMACION_ACTIVAR})</span>
      </li>
    </ol>

    <ResumenAnalisisReforzado analisis={elemento.analisis} compacto />

    {#if paso === 1}
      <section class="paso-bloque" aria-label="Primera confirmación">
        <h4>1. Primera confirmación obligatoria</h4>
        <label class="casilla">
          <input type="checkbox" bind:checked={confEjecucionRed} disabled={activando || !elemento.analisis.tieneContenidoActivable} />
          <span>Revisé exactamente qué programas ejecuta y a qué direcciones externas o locales se conecta.</span>
        </label>
        <label class="casilla">
          <input type="checkbox" bind:checked={confAislamiento} disabled={activando || !elemento.analisis.tieneContenidoActivable} />
          <span>
            Entiendo que solo se activa para este proyecto y únicamente en el implementador dentro del aislamiento
            (servidores MCP solo en Claude; nunca en Codex, Gravity, supervisor ni auditor; nunca hooks, ajustes ni mods).
          </span>
        </label>
      </section>
    {:else}
      <section class="paso-bloque segunda" aria-label="Segunda confirmación definitiva">
        <h4>2. Segunda confirmación definitiva</h4>
        <p class="nota">
          Al confirmar, Quimera volverá a verificar la huella <span class="mono">{formatearShaCorto(elemento.sha256Total)}</span>
          en disco antes de habilitarlo únicamente en <strong>{proyecto.nombre}</strong>.
        </p>
        <label class="casilla">
          <input type="checkbox" bind:checked={confSegunda} disabled={activando} />
          <span>Confirmo por segunda vez que quiero activar «{elemento.name}» en este proyecto.</span>
        </label>
        <div class="campo-confirmar">
          <label for="campo-confirmar-activar">
            Escribe <span class="mono">{PALABRA_CONFIRMACION_ACTIVAR}</span> para confirmar
          </label>
          <input
            id="campo-confirmar-activar"
            type="text"
            bind:value={textoConfirmacion}
            disabled={activando}
            autocomplete="off"
            placeholder={PALABRA_CONFIRMACION_ACTIVAR}
          />
        </div>
      </section>
    {/if}

    {#if error}
      <div class="aviso-estado error" role="alert">
        <Icono nombre="alerta" tamano={16} />
        <div class="tx"><strong>No se pudo activar</strong><span>{error}</span></div>
      </div>
    {/if}
  </div>

  <footer class="pie">
    <p class="nota" aria-live="polite">
      {estadoPaso.ok ? (paso === 1 ? 'Primera confirmación completa. Continúa a la segunda confirmación.' : 'Listo para activar dentro del aislamiento.') : estadoPaso.motivo}
    </p>
    <div class="acciones-pie">
      {#if paso === 2}
        <BotonPagina variante="discreto" tamano="fila" disabled={activando} onclick={() => { paso = 1; }}>
          Volver al paso 1
        </BotonPagina>
      {/if}
      <BotonPagina variante="discreto" tamano="fila" disabled={activando} onclick={alCancelar}>Cancelar</BotonPagina>
      {#if paso === 1}
        <BotonPagina variante="lleno" tamano="fila" disabled={!estadoPaso.ok} onclick={avanzarASegunda}>
          Continuar a 2.ª confirmación
        </BotonPagina>
      {:else}
        <BotonPagina
          variante="lleno"
          tamano="fila"
          disabled={!estadoPaso.ok || activando}
          ocupado={activando}
          textoOcupado="Activando…"
          onclick={confirmarActivacion}
        >
          Confirmar y activar
        </BotonPagina>
      {/if}
    </div>
  </footer>
</dialog>

<style>
  .modal-quimera { width: min(56rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0; border: 0; border-radius: 16px; background: var(--hoy-fondo); color: var(--txt); font: 14px/1.4 var(--sans); display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden; box-shadow: 0 20px 60px color-mix(in srgb, var(--bg) 55%, transparent); }
  .modal-quimera::backdrop { background: color-mix(in srgb, var(--bg) 70%, transparent); }
  .cabecera { display: flex; flex-wrap: wrap; align-items: flex-start; justify-content: space-between; gap: 12px 16px; padding: 20px 24px 16px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .titulos { display: grid; gap: 4px; min-width: 0; flex: 1; }
  .contexto { margin: 0; font-size: 13px; color: var(--txt2); }
  h3 { margin: 0; font: 700 clamp(24px, 3vw, 32px)/1.06 var(--titulo); letter-spacing: -0.02em; color: var(--hoy-titulo); overflow-wrap: anywhere; }
  h4 { margin: 0; font: 600 15px var(--sans); color: var(--txt); }
  .contenido { overflow: auto; overscroll-behavior: contain; padding: 18px 24px; display: grid; gap: 16px; align-content: start; }
  .pasos-ind { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; list-style: none; margin: 0; padding: 0; }
  .pasos-ind li { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-radius: 10px; background: var(--hoy-fila); color: var(--txt3); font-size: 13px; font-weight: 500; }
  .pasos-ind li.actual { color: var(--hoy-titulo); font-weight: 600; }
  .pasos-ind li.hecho { color: var(--hoy-verde); }
  .num { display: grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; background: var(--hoy-suave); font-size: 13px; font-weight: 600; flex: none; }
  .paso-bloque { display: grid; gap: 10px; padding: 14px 16px; border-radius: 12px; background: var(--hoy-fila); }
  .casilla { display: flex; align-items: flex-start; gap: 8px; color: var(--txt); font-size: 13px; line-height: 1.45; }
  .campo-confirmar { display: grid; gap: 6px; font-size: 13px; color: var(--txt2); }
  .campo-confirmar input { max-width: 18rem; min-height: 36px; padding: 6px 12px; border: 0; border-radius: 10px; background: var(--hoy-suave); color: var(--txt); font: 500 14px var(--mono); }
  .campo-confirmar input:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .nota { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; }
  .aviso-estado { display: flex; align-items: flex-start; gap: 10px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 13px; }
  .aviso-estado > :global(.ic), .aviso-estado strong { color: var(--hoy-rojo-texto); }
  .aviso-estado .tx { display: grid; gap: 2px; }
  .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 14px 24px; background: var(--hoy-fila); border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); }
  .pie .nota { flex: 1 1 18rem; }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 8px; }
  @media (max-width: 560px) { .modal-quimera { width: calc(100vw - 1rem); max-height: calc(100dvh - 1rem); }
  .pasos-ind { grid-template-columns: minmax(0, 1fr); }
  }
</style>
