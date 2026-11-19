<script lang="ts">
  import { cerrarHojaNuevo, crearNuevoTrabajo, dispositivos, trabajos } from '$lib/estado';
  import type { SectorTrabajo } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';

  const RESPONSABLES = ['Ana Mora (yo)', 'Castor con mi revisión', 'Por asignar'];
  const SECTORES: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística', 'Servicios'];

  let cliente = $state('');
  let nombre = $state('');
  let sector = $state<SectorTrabajo>('Comercio');
  let responsable = $state(RESPONSABLES[0]);
  let guardando = $state(false);
  let errorLocal = $state<string | null>(null);

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!dispositivos.escritorioConectado) {
      errorLocal = 'Sin conexión con el escritorio. Reconecta para crear trabajos.';
      return;
    }
    if (!cliente.trim()) {
      errorLocal = 'Escribe el nombre del cliente.';
      return;
    }
    guardando = true;
    errorLocal = null;
    const res = await crearNuevoTrabajo({
      cliente: cliente.trim(),
      titulo: nombre.trim() || undefined,
      sector,
      responsable,
    });
    guardando = false;
    if (res) {
      cliente = '';
      nombre = '';
      responsable = RESPONSABLES[0];
    }
  }
</script>

{#if trabajos.hojaNuevoAbierta}
  <div class="hoja-fondo" role="presentation" onclick={cerrarHojaNuevo}></div>
  <div
    class="hoja-panel"
    role="dialog"
    aria-modal="true"
    aria-labelledby="hoja-nuevo-titulo"
  >
    <div class="asa" aria-hidden="true"></div>
    <div class="hoja-cab">
      <div>
        <span class="mono">Se creará en tu escritorio</span>
        <h2 id="hoja-nuevo-titulo">Nuevo trabajo</h2>
      </div>
      <button type="button" class="btn-cerrar" aria-label="Cerrar hoja" onclick={cerrarHojaNuevo}>
        <Icono nombre="cerrar" />
      </button>
    </div>

    <form class="form" onsubmit={enviar}>
      <label class="campo">
        <span>Cliente</span>
        <input
          type="text"
          placeholder="Ej. Panadería El Trigo"
          bind:value={cliente}
          required
        />
      </label>

      <label class="campo">
        <span>Nombre del trabajo <small>(opcional)</small></span>
        <input
          type="text"
          placeholder="Ej. Pedidos diarios conectados"
          bind:value={nombre}
        />
      </label>

      <div class="campo">
        <span>Sector</span>
        <div class="chips" role="group" aria-label="Sector del trabajo">
          {#each SECTORES as s (s)}
            <button
              type="button"
              class="chip"
              aria-pressed={sector === s}
              onclick={() => (sector = s)}
            >
              {s}
            </button>
          {/each}
        </div>
      </div>

      <div class="campo">
        <span>Quién lo atiende</span>
        <div class="radios">
          {#each RESPONSABLES as r (r)}
            <button
              type="button"
              class="radio-op"
              aria-pressed={responsable === r}
              onclick={() => (responsable = r)}
            >
              {r}
            </button>
          {/each}
        </div>
      </div>

      {#if errorLocal}
        <p class="err" role="alert">{errorLocal}</p>
      {/if}

      <button
        type="submit"
        class="trab-cta"
        disabled={guardando || !dispositivos.escritorioConectado}
      >
        {guardando ? 'Creando en el escritorio…' : 'Crear trabajo'}
      </button>
    </form>
  </div>
{/if}

<style>
  .hoja-fondo {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(11, 36, 20, 0.45);
    animation: entra 0.16s var(--e-out);
  }
  .hoja-panel {
    position: fixed;
    left: 50%;
    bottom: 0;
    transform: translateX(-50%);
    z-index: 41;
    width: min(560px, 100%);
    max-height: 88vh;
    overflow: auto;
    background: var(--bloque);
    border-radius: 24px 24px 0 0;
    padding: 12px 20px 24px;
    box-shadow: var(--sombra), 0 -1px 0 var(--line-2);
    animation: subir 0.24s var(--e-res);
  }
  @keyframes subir {
    from { transform: translate(-50%, 40px); opacity: 0.4; }
  }
  .asa {
    width: 42px;
    height: 4px;
    border-radius: 99px;
    background: var(--line-2);
    margin: 0 auto 12px;
  }
  .hoja-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
    margin-bottom: 14px;
  }
  .hoja-cab h2 { font-size: 20px; margin: 2px 0 0; }
  .btn-cerrar {
    width: 44px;
    height: 44px;
    display: grid;
    place-items: center;
    border-radius: 12px;
    color: var(--tx-2);
    background: var(--bloque-2);
  }
  .form { display: grid; gap: 14px; }
  .campo { display: grid; gap: 6px; font-size: 13.5px; font-weight: 600; }
  .campo small { font-weight: 400; color: var(--tx-3); }
  .campo input {
    width: 100%;
    min-height: 44px;
    padding: 0 14px;
    border-radius: 12px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
    font-weight: 400;
  }
  .chips, .radios { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip, .radio-op {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 11px;
    border: 1px solid var(--line);
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 13px;
    font-weight: 500;
  }
  .chip[aria-pressed='true'], .radio-op[aria-pressed='true'] {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    border-color: var(--lima);
    font-weight: 600;
  }
  .err {
    margin: 0;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
</style>
