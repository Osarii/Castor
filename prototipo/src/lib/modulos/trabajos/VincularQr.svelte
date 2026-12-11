<script lang="ts">
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { onMount } from 'svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { irSeccion, irVistaTrabajos } from '$lib/estado';
  import {
    actualizarCuentaRegresivaQr,
    authFde,
    AVISO_CONSULTOR,
    cerrarSesionEscritorio,
    desvincularDispositivoReal,
    generarCodigoQrReal,
    verificarCanjeCodigo,
  } from '$lib/estado/authEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { generarMatrizQr } from '$lib/util/qr';

  let { visible = true }: { visible?: boolean } = $props();
  let montado = $state(false);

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

  onMount(() => {
    montado = true;
    // La sesión ya la carga App.svelte al arrancar; volver a pedirla aquí desmontaba esta pantalla en bucle.
    if (authFde.usuario && !authFde.codigoActivo && !authFde.recienVinculado) {
      void generarCodigoQrReal();
    }
  });

  sondearVisible(() => {
    actualizarCuentaRegresivaQr();
  }, 1000, () => montado && visible);
  sondearVisible(async () => {
      if (authFde.usuario && authFde.codigoActivo && authFde.segundosRestantes > 0) {
        await verificarCanjeCodigo();
      }
  }, 2000, () => montado && visible, false);
</script>

<div class="vincular">
  <Tarjeta>
    {#if !authFde.configurado}
      <EstadoVacio titulo="Vinculación sin configurar" icono="qr">
        <button class="control-vista" onclick={() => irSeccion('ajustes')}>Abrir Ajustes</button>
      </EstadoVacio>
    {:else if authFde.cargando}
      <EstadoVacio tipo="cargando" titulo="Comprobando sesión de consultor…" />
    {:else if !authFde.usuario?.esFde}
      <EstadoVacio titulo={AVISO_CONSULTOR} icono="usuario">
        <button class="control-vista" onclick={() => irSeccion('ajustes')}>Abrir Ajustes</button>
      </EstadoVacio>
    {:else}
      <div class="sesion-cab">
        <div>
          <button type="button" class="b" onclick={() => irSeccion('ajustes')}>Cuenta · {authFde.usuario.correo || 'Vincular correo'}</button>
          <h2 class="trab-h2">Vincular mi celular</h2>
        </div>
        <button type="button" class="btn-salir" disabled={authFde.cerrandoSesion} onclick={() => void cerrarSesionEscritorio()}>
          {authFde.cerrandoSesion ? 'Cerrando sesión…' : 'Cerrar sesión'}
        </button>
      </div>

      <p class="trab-guia">Escanea el código con Quimera móvil o con la cámara del iPhone.</p>

      {#if authFde.error}
        <p class="err" role="alert">{authFde.error}</p>
      {/if}

      {#if authFde.recienVinculado}
        <div class="exito" role="status" aria-live="polite">
          <span class="exito-ic"><Icono nombre="hecho" /></span>
          <h3>Celular vinculado</h3>
          <p>Tu celular ya quedó conectado con Quimera de escritorio.</p>
          <button type="button" class="trab-cta" onclick={() => void generarCodigoQrReal()}>
            Generar otro código
          </button>
        </div>
      {:else if matriz && authFde.codigoActivo}
        <div class="qr-panel">
          <div class="qr-marco" class:vencido aria-label="Código QR de un solo uso">
            <svg viewBox="-2 -2 33 33" class="qr-svg" role="img" aria-label={`Código QR ${authFde.codigoActivo.codigo}`}>
              <rect x="-2" y="-2" width="33" height="33" rx="2" fill="var(--blanco-qr)" />
              {#each matriz as fila, r (r)}
                {#each fila as oscuro, c (c)}
                  {#if oscuro}
                    <rect x={c} y={r} width="1" height="1" fill="var(--tinta-qr)" />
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
  </Tarjeta>

  {#if authFde.dispositivosReales.length}
    <Tarjeta titulo="Dispositivos vinculados">
        <ul class="equipos">
          {#each authFde.dispositivosReales as d (d.id)}
            <li class="equipo">
              <span class="eq-ic"><Icono nombre="celular" /></span>
              <div class="eq-txt">
                <strong>{d.nombre}</strong>
                <small>Vinculado el {new Date(d.vinculado).toLocaleDateString('es-CR')}</small>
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
    </Tarjeta>
  {/if}

  <ComoFunciona>
    <p>El código es temporal y de un solo uso. El teléfono aparece en Dispositivos cuando se completa el vínculo.</p>
    {#if !authFde.configurado}<p>La app requiere la URL y la clave pública de Supabase para iniciar sesión y generar el QR.</p>{/if}
  </ComoFunciona>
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
  .trab-cta { min-height:40px; width:auto; }
  .vincular { display: grid; gap: 12px; }
  .sesion-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; flex-wrap: wrap; }
  .btn-salir {
    min-height: var(--h-control); padding: 0 12px; border-radius: 10px;
    background: var(--panel); border: 1px solid var(--linea2);
    color: var(--txt2); font-size: 0.8125rem; font-weight: 600;
  }
  .qr-panel { display: grid; justify-items: center; gap: 14px; text-align: center; }
  .qr-marco {
    width: 210px; height: 210px; padding: 10px; border-radius: 18px;
    background: var(--blanco-qr); border: 1px solid var(--linea2); box-shadow: none;
  }
  .qr-marco.vencido { opacity: 0.35; }
  .qr-svg { width: 100%; height: 100%; display: block; shape-rendering: crispEdges; }
  .codigo-box { display: grid; gap: 3px; }
  .codigo { font-size: 1.375rem; font-weight: 700; letter-spacing: 0.1em; color: var(--t-punt); }
  .cuenta { font-size: 0.78125rem; color: var(--txt2); font-variant-numeric: tabular-nums; }
  .cuenta.alerta { color: var(--atn); font-weight: 600; }

  .exito { display: grid; justify-items: center; text-align: center; gap: 10px; padding: 12px 6px; }
  .exito-ic {
    width: 52px; height: 52px; border-radius: 50%;
    background: color-mix(in srgb, var(--ok) 20%, transparent); color: var(--ok); display: grid; place-items: center;
  }
  .exito-ic :global(.ic) { width: 28px; height: 28px; }
  .exito h3 { margin: 0; font-size: 1.25rem; }
  .exito p { margin: 0; color: var(--txt2); font-size: 0.875rem; }

  .equipos { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; }
  .equipo {
    display: flex; align-items: center; gap: 10px; padding: 10px 12px;
    border-radius: var(--r-tarjeta); background: var(--tarjeta-vidrio); border: 1px solid var(--linea);
  }
  .eq-ic {
    width: 36px; height: 36px; border-radius: 10px; background: var(--panel);
    color: var(--pri-t); display: grid; place-items: center; flex: none;
  }
  .eq-txt { flex: 1; min-width: 0; display: grid; }
  .eq-txt strong { font-size: 0.875rem; }
  .eq-txt small { font-size: 0.75rem; color: var(--txt3); }
  .btn-desv {
    min-height: var(--h-accion-tarjeta); padding: 0 12px; border-radius: 10px;
    background: var(--t-peligro-bg); color: var(--t-peligro); font-size: 0.78125rem; font-weight: 600; flex: none;
  }
  .err { margin: 0 0 12px; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem; }
  .priv-link { min-height: var(--h-accion-tarjeta); padding: 0 4px; }
</style>
