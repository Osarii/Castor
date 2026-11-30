<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import { crearProyectoPropio } from '$lib/estado/proyectos.svelte';
  import { normalizarErrorServidor } from '$lib/estado/servidor';
  import Icono from '$lib/ui/Icono.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';

  let {
    abierto = false,
    alCerrar = () => {},
  }: {
    abierto: boolean;
    alCerrar: () => void;
  } = $props();

  let nombre = $state('');
  let repo = $state('');
  let baseCommit = $state('');
  let guardando = $state(false);
  let error = $state<string | null>(null);

  function cerrar() {
    if (guardando) return;
    error = null;
    alCerrar();
  }

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    const nom = nombre.trim();
    if (!nom) {
      error = 'Escribe un nombre para el proyecto.';
      return;
    }
    guardando = true;
    error = null;
    try {
      await crearProyectoPropio({
        nombre: nom,
        repo: repo.trim() || undefined,
        base_commit: baseCommit.trim() || undefined,
      });
      nombre = '';
      repo = '';
      baseCommit = '';
      alCerrar();
    } catch (err) {
      error = normalizarErrorServidor(err).mensaje;
    } finally {
      guardando = false;
    }
  }
</script>

{#if abierto}
<Portal>
  <div class="modal-fondo" role="presentation" onclick={cerrar}></div>
  <div
    class="modal-caja"
    transition:suave|global role="dialog"
    tabindex="-1"
    aria-modal="true"
    aria-labelledby="crear-proy-titulo"
    use:focoDialogo={cerrar}
  >
    <div class="modal-cab">
      <div>
        <span class="mono-etiqueta">PROYECTO PROPIO</span>
        <h2 id="crear-proy-titulo">Nuevo proyecto</h2>
      </div>
      <button
        type="button"
        class="btn-cerrar"
        aria-label="Cerrar ventana"
        onclick={cerrar}
        disabled={guardando}
      >
        <Icono nombre="cerrar" />
      </button>
    </div>

    <form class="form" onsubmit={enviar}>
      <label class="campo">
        <span>Nombre del proyecto *</span>
        <input
          type="text"
          bind:value={nombre}
          placeholder="Ej. Mi Proyecto o Tienda en Línea"
          required
          disabled={guardando}
        />
        <small>Identificador visible en la barra y en los chats de agentes.</small>
      </label>

      <label class="campo">
        <span>Ruta del repositorio <small class="opcional">(opcional)</small></span>
        <input
          type="text"
          bind:value={repo}
          placeholder="Ej. /Users/tu-usuario/proyectos/mi-repo"
          disabled={guardando}
        />
        <small>Ubicación local en tu equipo para tareas de código y pruebas.</small>
      </label>

      <label class="campo">
        <span>Commit base <small class="opcional">(opcional)</small></span>
        <input
          type="text"
          bind:value={baseCommit}
          placeholder="Ej. main o commit hash inicial"
          disabled={guardando}
        />
        <small>Rama o commit de partida para las misiones de trabajo.</small>
      </label>

      {#if error}
        <div class="aviso-error" role="alert">
          <Icono nombre="alerta" />
          <span>{error}</span>
        </div>
      {/if}

      <div class="acciones">
        <button
          type="button"
          class="btn-sec"
          onclick={cerrar}
          disabled={guardando}
        >
          Cancelar
        </button>
        <button
          type="submit"
          class="btn-pri"
          disabled={guardando || !nombre.trim()}
        >
          {#if guardando}
            <Icono nombre="girando" />
            <span>Creando…</span>
          {:else}
            <Icono nombre="mas" />
            <span>Crear proyecto</span>
          {/if}
        </button>
      </div>
    </form>
  </div>
</Portal>
{/if}

<style>
  .modal-fondo {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(0, 0, 0, 0.65);
    backdrop-filter: var(--blur, blur(12px));
    -webkit-backdrop-filter: var(--blur, blur(12px));
    animation:none;
  }
  .modal-caja {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    z-index: 51;
    width: min(480px, calc(100vw - 32px));
    padding: 24px;
    border-radius: 16px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.35);
    animation:none;
  }
  @keyframes aparecer {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes entrar {
    from { transform: translate(-50%, calc(-50% + 20px)); opacity: 0; }
    to { transform: translate(-50%, -50%); opacity: 1; }
  }
  .modal-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
    margin-bottom: 18px;
  }
  .mono-etiqueta {
    font: 600 0.6875rem var(--mono);
    letter-spacing: 0.08em;
    color: var(--pri-t);
  }
  .modal-cab h2 {
    font-size: 1.25rem;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: 2px 0 0;
  }
  .btn-cerrar {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border-radius: 10px;
    background: var(--campo);
    color: var(--txt2);
    border: 1px solid var(--linea);
    transition: background-color 0.2s, color 0.2s;
  }
  .btn-cerrar:hover:not(:disabled) {
    background: var(--hover);
    color: var(--txt);
  }
  .btn-cerrar :global(.ic) {
    width: 16px;
    height: 16px;
  }
  .form {
    display: grid;
    gap: 14px;
  }
  .campo {
    display: grid;
    gap: 5px;
    font-size: 0.8125rem;
    font-weight: 600;
  }
  .campo .opcional {
    font-weight: 400;
    color: var(--txt3);
  }
  .campo input {
    width: 100%;
    min-height: 42px;
    padding: 0 12px;
    border-radius: 11px;
    border: 1px solid var(--linea2);
    background: var(--campo);
    color: var(--txt);
    font-size: 0.84375rem;
    font-weight: 400;
    outline: none;
    transition: border-color var(--t-medio);
  }
  .campo input:focus {
    border-color: var(--pri-t);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--pri) 22%, transparent);
  }
  .campo small {
    font-weight: 400;
    font-size: 0.71875rem;
    color: var(--txt3);
    line-height: 1.3;
  }
  .aviso-error {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--rojo) 12%, transparent);
    border: 1px solid color-mix(in srgb, var(--rojo) 30%, transparent);
    color: var(--rojo);
    font-size: 0.78125rem;
  }
  .aviso-error :global(.ic) {
    width: 16px;
    height: 16px;
    flex: none;
  }
  .acciones {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--linea);
  }
  .btn-sec,
  .btn-pri {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    padding: 0 14px;
    border-radius: 10px;
    font-size: 0.8125rem;
    font-weight: 600;
    cursor: pointer;
    transition: background-color 0.2s, opacity 0.2s;
  }
  .btn-sec {
    background: var(--campo);
    color: var(--txt2);
    border: 1px solid var(--linea2);
  }
  .btn-sec:hover:not(:disabled) {
    background: var(--hover);
    color: var(--txt);
  }
  .btn-pri {
    background: var(--pri);
    color: var(--sobre-pri);
    border: none;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-pri:hover:not(:disabled) {
    filter: brightness(1.08);
  }
  .btn-pri:disabled,
  .btn-sec:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .btn-pri :global(.ic),
  .btn-sec :global(.ic) {
    width: 15px;
    height: 15px;
  }
  .btn-pri :global(.girando) {
    animation: girar 0.9s linear infinite;
  }
  @keyframes girar {
    to { transform: rotate(360deg); }
  }
</style>
