<script lang="ts">
  import { untrack } from 'svelte';
  import { modalNativo, suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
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
  class="modal-activar tarjeta"
  use:modalNativo
  transition:suave|global
  aria-modal="true"
  aria-labelledby="titulo-activar-l5"
  oncancel={alCancelarDialogo}
  onkeydown={(e) => { if (e.key === 'Escape' && !activando) { e.preventDefault(); alCancelar(); } }}
>
  <header class="cabecera">
    <div class="titulos">
      <div class="etiquetas">
        <span class="pil necesita">Paso {paso} de 2 · {paso === 1 ? 'Primera confirmación' : 'Segunda confirmación'}</span>
        <span class="pil hecha">{nombreTipoSingular(elemento.tipo)}</span>
      </div>
      <h3 id="titulo-activar-l5">Activar en {proyecto.nombre}: {elemento.name}</h3>
      <p class="nota mono">
        Commit {formatearCommitCorto(elemento.commitSha)} · sha256:{formatearShaCorto(elemento.sha256Total)}
      </p>
    </div>
    <button type="button" class="b chico fantasma" disabled={activando} onclick={alCancelar} aria-label="Cancelar activación">
      <Icono nombre="cerrar" />
      Cerrar
    </button>
  </header>

  <div class="contenido">
    <ol class="pasos-ind" aria-label="Progreso de activación">
      <li class:actual={paso === 1} class:hecho={paso === 2}>
        <span class="num mono">{paso === 2 ? '✓' : '1'}</span>
        <span>Revisión de riesgos y aislamiento</span>
      </li>
      <li class:actual={paso === 2}>
        <span class="num mono">2</span>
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
        <div class="campo">
          <label for="campo-confirmar-activar">
            Escribe <span class="mono">{PALABRA_CONFIRMACION_ACTIVAR}</span> para confirmar
          </label>
          <div class="entrada">
            <Icono nombre="escudo" />
            <input
              id="campo-confirmar-activar"
              type="text"
              bind:value={textoConfirmacion}
              disabled={activando}
              autocomplete="off"
              placeholder={PALABRA_CONFIRMACION_ACTIVAR}
            />
          </div>
        </div>
      </section>
    {/if}

    {#if error}
      <div class="banda" role="alert" transition:suave|global>
        <Icono nombre="alerta" />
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
        <button type="button" class="b" disabled={activando} onclick={() => { paso = 1; }}>
          <Icono nombre="atras" />
          Volver al paso 1
        </button>
      {/if}
      <button type="button" class="b" disabled={activando} onclick={alCancelar}>Cancelar</button>
      {#if paso === 1}
        <button type="button" class="b primario" disabled={!estadoPaso.ok} onclick={avanzarASegunda}>
          <Icono nombre="sig" />
          Continuar a 2.ª confirmación
        </button>
      {:else}
        <button type="button" class="b primario" disabled={!estadoPaso.ok || activando} onclick={confirmarActivacion}>
          <Icono nombre={activando ? 'girando' : 'escudo'} clase={activando ? 'gira' : ''} />
          {activando ? 'Activando…' : 'Confirmar y activar'}
        </button>
      {/if}
    </div>
  </footer>
</dialog>

<style>
  .modal-activar {
    width: min(56rem, calc(100vw - 2rem)); max-height: calc(100dvh - 2rem); margin: auto; padding: 0;
    color: var(--txt); background: var(--panel); border: 1px solid var(--linea);
    border-radius: var(--r-dialogo); box-shadow: var(--sombra-panel);
    display: grid; grid-template-rows: auto minmax(0, 1fr) auto; overflow: hidden;
  }
  .modal-activar::backdrop { background: color-mix(in srgb, var(--bg) 72%, transparent); }
  .cabecera, .pie { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem; padding: 1rem 1.25rem; background: var(--panel); }
  .cabecera { border-bottom: 1px solid var(--linea); align-items: start; }
  .pie { border-top: 1px solid var(--linea); }
  .titulos { display: grid; gap: 0.3rem; min-width: 0; flex: 1; }
  .etiquetas { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  h3, h4, p { margin: 0; }
  h3 { font-size: var(--f-dialogo); overflow-wrap: anywhere; }
  h4 { font-size: var(--f-base); font-weight: 650; }
  .contenido { overflow: auto; padding: 1rem 1.25rem; display: grid; gap: 0.85rem; align-content: start; }
  .pasos-ind { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.5rem; list-style: none; margin: 0; padding: 0; }
  .pasos-ind li { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.7rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); color: var(--txt3); font-size: var(--f-sec); font-weight: 550; }
  .pasos-ind li.actual { background: var(--sel); border-color: var(--pri); color: var(--pri-t); }
  .pasos-ind li.hecho { background: var(--okf); border-color: var(--ok); color: var(--ok); }
  .pasos-ind .num { display: grid; place-items: center; width: 1.35rem; height: 1.35rem; border-radius: var(--r-boton); border: 1px solid currentColor; font-size: var(--f-etiqueta); flex: none; }
  .paso-bloque { display: grid; gap: 0.65rem; padding: 0.85rem; border: 1px solid var(--linea2); border-radius: var(--r-sm); background: var(--campo); }
  .paso-bloque.segunda { border-color: var(--pri); }
  .casilla { display: flex; align-items: start; gap: 0.5rem; color: var(--txt); font-size: var(--f-sec); line-height: 1.45; cursor: pointer; }
  .nota { font-size: var(--f-sec); color: var(--txt3); line-height: 1.45; }
  .nota strong { color: var(--txt2); }
  .acciones-pie { display: flex; flex-wrap: wrap; gap: 0.5rem; }
</style>
