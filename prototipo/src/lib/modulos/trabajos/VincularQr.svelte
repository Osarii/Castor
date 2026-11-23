<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { irVistaTrabajos } from '$lib/estado';
  import {
    actualizarCuentaRegresivaQr,
    authFde,
    cerrarSesionEscritorio,
    desvincularDispositivoReal,
    generarCodigoQrReal,
    verificarCanjeCodigo,
  } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { generarMatrizQr } from '$lib/util/qr';
  import LoginFdeEscritorio from './LoginFdeEscritorio.svelte';

  let reloj = 0;
  let sondeo = 0;

  const matriz = $derived(
    authFde.codigoActivo ? generarMatrizQr(authFde.codigoActivo.cargaQr) : null
  );

  const tiempoTexto = $derived.by(() => {
    const s = Math.max(0, authFde.segundosRestantes);
    const min = Math.floor(s / 60);
    const seg = s % 60;
    return `${String(min).padStart(2, '0')}:${String(seg).padStart(2, '0')}`;
  });

  const vencido = $derived(Boolean(authFde.codigoActivo) && authFde.segundosRestantes <= 0);

  onMount(async () => {
    // La sesión ya la carga App.svelte al arrancar; volver a pedirla aquí desmontaba esta pantalla en bucle.
    if (authFde.usuario && !authFde.codigoActivo && !authFde.recienVinculado) {
      await generarCodigoQrReal();
    }
    reloj = window.setInterval(() => {
      if (authFde.codigoActivo) actualizarCuentaRegresivaQr();
    }, 1000);
    sondeo = window.setInterval(() => {
      if (authFde.usuario && authFde.codigoActivo && authFde.segundosRestantes > 0) {
        void verificarCanjeCodigo();
      }
    }, 2000);
  });

  onDestroy(() => {
    if (reloj) clearInterval(reloj);
    if (sondeo) clearInterval(sondeo);
  });
</script>

<div class="vincular">
  <section class="trab-hoja">
    {#if !authFde.configurado}
      <span class="mono">Configuración pendiente</span>
      <h2 class="trab-h2">Falta configurar Supabase</h2>
      <p class="trab-guia">
        Agrega <code>VITE_SUPABASE_URL</code> y <code>VITE_SUPABASE_ANON_KEY</code> en <code>.env.local</code> para iniciar sesión y generar códigos QR reales.
      </p>
    {:else if authFde.cargando}
      <p class="trab-guia">Comprobando sesión de consultor FDE…</p>
    {:else if !authFde.usuario}
      <LoginFdeEscritorio />
    {:else}
      <div class="sesion-cab">
        <div>
          <span class="mono">Sesión FDE · {authFde.usuario.correo}</span>
          <h2 class="trab-h2">Vincular mi celular</h2>
        </div>
        <button type="button" class="btn-salir" onclick={() => void cerrarSesionEscritorio()}>
          Cerrar sesión
        </button>
      </div>

      <p class="trab-guia">
        Escanea este código con la cámara del iPhone o desde «Soy FDE · Entrar con QR» en Castor móvil. Sin contraseñas en el celular.
      </p>

      {#if authFde.error}
        <p class="err" role="alert">{authFde.error}</p>
      {/if}

      {#if authFde.recienVinculado}
        <div class="exito" role="status" aria-live="polite">
          <span class="exito-ic"><Icono nombre="hecho" /></span>
          <h3>Celular vinculado</h3>
          <p>Tu celular ya quedó conectado con Castor de escritorio.</p>
          <button type="button" class="trab-cta" onclick={() => void generarCodigoQrReal()}>
            Generar otro código
          </button>
        </div>
      {:else if matriz && authFde.codigoActivo}
        <div class="qr-panel">
          <div class="qr-marco" class:vencido aria-label="Código QR de un solo uso">
            <svg viewBox="-2 -2 33 33" class="qr-svg" role="img" aria-label={`Código QR ${authFde.codigoActivo.codigo}`}>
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
            <strong class="codigo mono">{authFde.codigoActivo.codigo}</strong>
            <span class="cuenta" class:alerta={vencido}>
              {vencido ? 'Código vencido' : `Expira en ${tiempoTexto}`}
            </span>
          </div>

          <button type="button" class="trab-cta" onclick={() => void generarCodigoQrReal()}>
            Generar otro
          </button>
        </div>
      {:else}
        <button type="button" class="trab-cta" onclick={() => void generarCodigoQrReal()}>
          Generar código QR
        </button>
      {/if}
    {/if}
  </section>

  {#if authFde.usuario}
    <section class="trab-hoja" aria-label="Dispositivos vinculados">
      <div class="lista-cab">
        <h3>Dispositivos vinculados</h3>
        <span class="mono">{authFde.dispositivosReales.length}</span>
      </div>

      {#if authFde.dispositivosReales.length === 0}
        <p class="vacio-eq">Aún no hay celulares vinculados a tu cuenta.</p>
      {:else}
        <ul class="equipos">
          {#each authFde.dispositivosReales as d (d.id)}
            <li class="equipo">
              <span class="eq-ic"><Icono nombre="celular" /></span>
              <div class="eq-txt">
                <strong>{d.nombre}</strong>
                <small>Vinculado el {new Date(d.vinculado).toLocaleDateString('es')}</small>
              </div>
              <button
                type="button"
                class="btn-desv"
                onclick={() => void desvincularDispositivoReal(d.id)}
              >
                Desvincular
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}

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
  .sesion-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; flex-wrap: wrap; }
  .btn-salir {
    min-height: 44px; padding: 0 12px; border-radius: 10px;
    background: var(--bloque-2); border: 1px solid var(--line-2);
    color: var(--tx-2); font-size: 13px; font-weight: 600;
  }
  .qr-panel { display: grid; justify-items: center; gap: 14px; text-align: center; }
  .qr-marco {
    width: 210px; height: 210px; padding: 10px; border-radius: 18px;
    background: #faf8f0; border: 1px solid var(--line-2); box-shadow: var(--sombra-blq);
  }
  .qr-marco.vencido { opacity: 0.35; }
  .qr-svg { width: 100%; height: 100%; display: block; shape-rendering: crispEdges; }
  .codigo-box { display: grid; gap: 3px; }
  .codigo { font-size: 22px; font-weight: 700; letter-spacing: 0.1em; color: var(--t-punt); }
  .cuenta { font-size: 12.5px; color: var(--tx-2); font-variant-numeric: tabular-nums; }
  .cuenta.alerta { color: var(--ambar); font-weight: 600; }

  .exito { display: grid; justify-items: center; text-align: center; gap: 10px; padding: 12px 6px; }
  .exito-ic {
    width: 52px; height: 52px; border-radius: 50%;
    background: color-mix(in srgb, var(--ok) 20%, transparent); color: var(--ok); display: grid; place-items: center;
  }
  .exito-ic :global(.ic) { width: 28px; height: 28px; }
  .exito h3 { margin: 0; font-size: 20px; }
  .exito p { margin: 0; color: var(--tx-2); font-size: 14px; }

  .lista-cab { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .lista-cab h3 { margin: 0; font-size: 15.5px; }
  .vacio-eq { margin: 0; font-size: 13.5px; color: var(--tx-2); }
  .equipos { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; }
  .equipo {
    display: flex; align-items: center; gap: 10px; padding: 10px 12px;
    border-radius: 14px; background: var(--bloque-2); border: 1px solid var(--line);
  }
  .eq-ic {
    width: 36px; height: 36px; border-radius: 10px; background: var(--bloque);
    color: var(--ac); display: grid; place-items: center; flex: none;
  }
  .eq-txt { flex: 1; min-width: 0; display: grid; }
  .eq-txt strong { font-size: 14px; }
  .eq-txt small { font-size: 12px; color: var(--tx-3); }
  .btn-desv {
    min-height: 44px; padding: 0 12px; border-radius: 10px;
    background: var(--t-peligro-bg); color: var(--t-peligro); font-size: 12.5px; font-weight: 600; flex: none;
  }
  .err { margin: 0 0 12px; padding: 10px 12px; border-radius: 11px; background: var(--ambar-bg); color: var(--ambar); font-size: 13px; }
  .priv-link { min-height: 36px; padding: 0 4px; }
</style>
