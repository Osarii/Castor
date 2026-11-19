<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import {
    cargarDispositivos,
    descontarSegundoQr,
    desvincularEquipo,
    dispositivos,
    generarQrVinculacion,
    irVistaTrabajos,
    simularEscaneoQr,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { generarMatrizQr } from '$lib/util/qr';

  let pestana = $state<'escritorio' | 'celular'>('escritorio');
  let nombreCelular = $state('Celular de Ana');
  let reloj = 0;

  const matriz = $derived(
    dispositivos.codigoQr ? generarMatrizQr(dispositivos.codigoQr.cargaQr) : null
  );

  const tiempoTexto = $derived.by(() => {
    const s = Math.max(0, dispositivos.segundosRestantes);
    const min = Math.floor(s / 60);
    const seg = s % 60;
    return `${String(min).padStart(2, '0')}:${String(seg).padStart(2, '0')}`;
  });

  const vencido = $derived(Boolean(dispositivos.codigoQr) && dispositivos.segundosRestantes <= 0);

  onMount(async () => {
    if (dispositivos.lista.length === 0) await cargarDispositivos();
    if (!dispositivos.codigoQr && !dispositivos.recienVinculado) {
      await generarQrVinculacion();
    }
    reloj = window.setInterval(() => {
      if (dispositivos.codigoQr && dispositivos.segundosRestantes > 0) {
        descontarSegundoQr();
      }
    }, 1000);
  });

  onDestroy(() => {
    if (reloj) clearInterval(reloj);
  });

  async function escanear() {
    if (!dispositivos.codigoQr || vencido) {
      await generarQrVinculacion();
    }
    await simularEscaneoQr(nombreCelular);
  }
</script>

<div class="vincular">
  <section class="trab-hoja">
    <span class="mono">Sin contraseñas · conexión directa</span>
    <h2 class="trab-h2">Vincular mi celular</h2>
    <p class="trab-guia">
      Usa tu celular como control remoto de Castor de escritorio. Todo el trabajo pesado sigue corriendo en tu computadora.
    </p>

    <div class="tabs" role="tablist" aria-label="Vista de vinculación">
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'escritorio'}
        class="tab"
        onclick={() => (pestana = 'escritorio')}
      >
        <Icono nombre="portatil" />En tu escritorio
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={pestana === 'celular'}
        class="tab"
        onclick={() => (pestana = 'celular')}
      >
        <Icono nombre="celular" />En tu celular
      </button>
    </div>

    {#if dispositivos.error}
      <p class="err" role="alert">{dispositivos.error}</p>
    {/if}

    {#if dispositivos.recienVinculado}
      <div class="exito" role="status" aria-live="polite">
        <span class="exito-ic"><Icono nombre="hecho" /></span>
        <h3>Celular vinculado</h3>
        <p>
          <strong>{dispositivos.recienVinculado.nombre}</strong> quedó conectado con tu escritorio.
          El estado ya aparece como <strong>Conectado</strong>.
        </p>
        <button type="button" class="trab-cta" onclick={() => irVistaTrabajos('inicio')}>
          Ir al inicio
        </button>
        <button type="button" class="trab-link" onclick={generarQrVinculacion}>
          Vincular otro celular
        </button>
      </div>
    {:else if pestana === 'escritorio'}
      <div class="qr-panel">
        {#if matriz && dispositivos.codigoQr}
          <div class="qr-marco" class:vencido aria-label="Código QR generado localmente">
            <svg viewBox="-2 -2 33 33" class="qr-svg" role="img" aria-label={`Código QR ${dispositivos.codigoQr.codigo}`}>
              <rect x="-2" y="-2" width="33" height="33" rx="2" fill="#faf8f0" />
              {#each matriz as fila, r (r)}
                {#each fila as oscuro, c (c)}
                  {#if oscuro}
                    <rect x={c} y={r} width="1" height="1" fill="#0b3d2e" />
                  {/if}
                {/each}
              {/each}
            </svg>
          </div>

          <div class="codigo-box">
            <span class="mono">Código de un solo uso</span>
            <strong class="codigo mono">{dispositivos.codigoQr.codigo}</strong>
            <span class="cuenta" class:alerta={vencido}>
              {#if vencido}
                Código vencido
              {:else}
                Expira en {tiempoTexto}
              {/if}
            </span>
          </div>

          <div class="qr-acciones">
            {#if vencido}
              <button type="button" class="trab-cta" onclick={generarQrVinculacion}>
                Generar código nuevo
              </button>
            {:else}
              <button type="button" class="trab-cta" onclick={() => (pestana = 'celular')}>
                Abrir cámara en el celular
              </button>
              <button type="button" class="trab-link" onclick={generarQrVinculacion}>
                Cambiar código
              </button>
            {/if}
          </div>
        {:else}
          <button type="button" class="trab-cta" onclick={generarQrVinculacion}>
            Generar código QR
          </button>
        {/if}
      </div>
    {:else}
      <div class="escaner">
        <div class="visor" aria-hidden="true">
          <div class="marco-visor">
            <span class="linea-scan"></span>
            <Icono nombre="qr" />
          </div>
          <p class="visor-txt">Apunta la cámara al código QR de tu escritorio</p>
        </div>

        <label class="campo-nombre">
          <span>Nombre de este celular</span>
          <input type="text" bind:value={nombreCelular} placeholder="Ej. Celular de Ana" />
        </label>

        <button
          type="button"
          class="trab-cta"
          disabled={dispositivos.vinculando}
          onclick={escanear}
        >
          {dispositivos.vinculando ? 'Vinculando…' : 'Simular escaneo'}
        </button>
      </div>
    {/if}
  </section>

  <section class="trab-hoja" aria-label="Dispositivos vinculados">
    <div class="lista-cab">
      <h3>Dispositivos vinculados</h3>
      <span class="mono">{dispositivos.lista.length}</span>
    </div>

    <ul class="equipos">
      {#each dispositivos.lista as d (d.id)}
        <li class="equipo">
          <span class="eq-ic">
            <Icono nombre={d.sistema === 'mac' ? 'portatil' : d.sistema === 'movil' ? 'celular' : 'monitor'} />
          </span>
          <div class="eq-txt">
            <strong>{d.nombre}</strong>
            <small>{d.detalle}</small>
          </div>
          {#if d.actual}
            <span class="actual-pill mono">Este equipo</span>
          {:else}
            <button
              type="button"
              class="btn-desv"
              onclick={() => desvincularEquipo(d.id)}
            >
              Desvincular
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  </section>

  <div class="trab-priv-linea">
    <span class="trab-priv-txt">
      <Icono nombre="candado" />
      Sin analíticas. Tu audio no se comparte.
    </span>
    <button type="button" class="trab-link priv-link" onclick={() => irVistaTrabajos('privacidad')}>
      Privacidad
    </button>
  </div>
</div>

<style>
  .vincular { display: grid; gap: 12px; }
  .tabs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 16px;
  }
  .tab {
    min-height: 44px;
    padding: 0 12px;
    border-radius: 12px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    color: var(--tx-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    font-size: 13.5px;
    font-weight: 600;
  }
  .tab[aria-selected='true'] {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    border-color: var(--lima);
  }
  .qr-panel {
    display: grid;
    justify-items: center;
    gap: 14px;
    text-align: center;
  }
  .qr-marco {
    width: 210px;
    height: 210px;
    padding: 10px;
    border-radius: 18px;
    background: #faf8f0;
    border: 1px solid var(--line-2);
    box-shadow: var(--sombra-blq);
  }
  .qr-marco.vencido { opacity: 0.35; }
  .qr-svg { width: 100%; height: 100%; display: block; shape-rendering: crispEdges; }
  .codigo-box { display: grid; gap: 3px; }
  .codigo { font-size: 18px; font-weight: 700; letter-spacing: 0.06em; color: var(--t-punt); }
  .cuenta { font-size: 12.5px; color: var(--tx-2); font-variant-numeric: tabular-nums; }
  .cuenta.alerta { color: var(--ambar); font-weight: 600; }
  .qr-acciones { width: 100%; display: grid; gap: 4px; }

  .escaner { display: grid; gap: 14px; }
  .visor {
    padding: 24px 16px;
    border-radius: 18px;
    background: var(--destacado);
    color: var(--destacado-tx);
    display: grid;
    justify-items: center;
    gap: 12px;
    text-align: center;
  }
  .marco-visor {
    position: relative;
    width: 150px;
    height: 150px;
    border: 2px dashed var(--destacado-2);
    border-radius: 16px;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .marco-visor :global(.ic) { width: 42px; height: 42px; opacity: 0.55; }
  .linea-scan {
    position: absolute;
    left: 8px;
    right: 8px;
    height: 2px;
    background: var(--lima);
    animation: escanear 2.2s ease-in-out infinite;
  }
  @keyframes escanear {
    0%, 100% { top: 16px; }
    50% { top: calc(100% - 18px); }
  }
  .visor-txt { margin: 0; font-size: 13px; color: var(--destacado-2); }
  .campo-nombre { display: grid; gap: 6px; font-size: 13.5px; font-weight: 600; }
  .campo-nombre input {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 12px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
    font-weight: 400;
  }

  .exito {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 10px;
    padding: 12px 6px;
  }
  .exito-ic {
    width: 52px;
    height: 52px;
    border-radius: 50%;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    display: grid;
    place-items: center;
  }
  .exito-ic :global(.ic) { width: 28px; height: 28px; }
  .exito h3 { margin: 0; font-size: 20px; }
  .exito p { margin: 0; color: var(--tx-2); font-size: 14px; }

  .lista-cab { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .lista-cab h3 { margin: 0; font-size: 15.5px; }
  .equipos { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; }
  .equipo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
  }
  .eq-ic {
    width: 36px; height: 36px; border-radius: 10px; background: var(--bloque);
    color: var(--ac); display: grid; place-items: center; flex: none;
  }
  .eq-txt { flex: 1; min-width: 0; display: grid; }
  .eq-txt strong { font-size: 14px; }
  .eq-txt small { font-size: 12px; color: var(--tx-3); }
  .actual-pill {
    padding: 4px 8px;
    border-radius: 8px;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
  }
  .btn-desv {
    min-height: 44px;
    padding: 0 12px;
    border-radius: 10px;
    background: var(--t-peligro-bg);
    color: var(--t-peligro);
    font-size: 12.5px;
    font-weight: 600;
    flex: none;
  }
  .err {
    margin: 0 0 12px;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
  .priv-link { min-height: 36px; padding: 0 4px; }
</style>
