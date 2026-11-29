<script lang="ts">
  import {
    abrirHojaNuevo,
    abrirTrabajo,
    cargarAvisos,
    cargarTrabajos,
    conteoAvisosPendientes,
    estaEnLinea,
    irVistaTrabajos,
    reintentarConexion,
    resumenTrabajos,
    trabajos,
    trabajoReciente,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';

  const cifras = $derived(resumenTrabajos());
  const reciente = $derived(trabajoReciente());
  const pendientes = $derived(conteoAvisosPendientes());
  const enLinea = $derived(estaEnLinea());
  const nombreFde = $derived(trabajos.perfil?.nombre.split(' ')[0] ?? 'consultor');

  async function reintentar() {
    await reintentarConexion(async () => {
      await Promise.all([cargarTrabajos(), cargarAvisos()]);
    });
  }
</script>

<div class="inicio">
  <section class="trab-hoja cab-inicio">
    <div class="marca-row">
      <span class="logo-wrap" aria-hidden="true"><Logo /></span>
      <div>
        <span class="mono">Control remoto · Quimera</span>
        <h2 class="trab-h2">Bienvenido de nuevo, {nombreFde}</h2>
      </div>
    </div>

    <div class="cifras" aria-label="Resumen de tus trabajos">
      <button type="button" class="cifra" onclick={() => irVistaTrabajos('tablero')}>
        <b>{cifras.activos}</b>
        <span>Activos</span>
      </button>
      <button type="button" class="cifra alerta" onclick={() => irVistaTrabajos('avisos')}>
        <b>{Math.max(cifras.esperando, pendientes)}</b>
        <span>Esperando</span>
      </button>
      <button type="button" class="cifra" onclick={() => irVistaTrabajos('tablero')}>
        <b>{cifras.terminados}</b>
        <span>Terminados</span>
      </button>
    </div>
  </section>

  <section class="trab-hoja tarjeta-pc" aria-label="Estado de conexión">
    <div class="pc-cab">
      <div class="pc-id">
        <span class="pc-ic"><Icono nombre="wifi" /></span>
        <div>
          <p class="pc-titulo">
            {enLinea ? 'En línea' : 'Sin conexión'}
          </p>
          <p class="pc-sub">Supabase · {cifras.activos} trabajos activos</p>
        </div>
      </div>
      <span class="estado-pill" class:vivo={enLinea}>
        <i class="punto-estado" class:activo={enLinea} class:esperando={!enLinea}></i>
        {enLinea ? 'En línea' : 'Solo lectura'}
      </span>
    </div>
    <p class="pc-nota">
      {#if enLinea}
        Los cambios y avisos se sincronizan con Supabase en tiempo real.
      {:else}
        Sin conexión con Supabase. Puedes consultar tus trabajos en solo lectura o reintentar.
      {/if}
    </p>
    {#if !enLinea}
      <button type="button" class="trab-sec btn-reco" onclick={() => void reintentar()}>
        <Icono nombre="wifi" />Reintentar
      </button>
    {/if}
  </section>

  {#if pendientes > 0}
    <button type="button" class="aviso-atajo" onclick={() => irVistaTrabajos('avisos')}>
      <span class="aviso-ic"><Icono nombre="campana" /></span>
      <span class="aviso-txt">
        <b>{pendientes} {pendientes === 1 ? 'decisión te espera' : 'decisiones te esperan'}</b>
        <small>Toca para revisar reparaciones y respuestas pendientes</small>
      </span>
      <Icono nombre="sig" />
    </button>
  {/if}

  {#if reciente}
    <section class="trab-hoja retomar" aria-label="Retomar último trabajo">
      <span class="mono">Retomar</span>
      <button type="button" class="retomar-btn" onclick={() => abrirTrabajo(reciente.id)}>
        <div class="retomar-top">
          <i class="punto-estado" class:esperando={reciente.esperandoFde} class:activo={!reciente.esperandoFde}></i>
          <h3>{tituloCorto(reciente.titulo) || reciente.titulo}</h3>
          <Icono nombre="sig" />
        </div>
        <p class="retomar-sub">{etiquetaEmpresario(reciente.empresario.nombre, reciente.empresario.negocio)} · {etiquetaEstadoTrabajo(reciente.estadoDb ?? reciente.estado)}</p>
        {#if reciente.ultimoEvento}
          <p class="retomar-ev">{reciente.ultimoEvento}</p>
        {/if}
      </button>
    </section>
  {/if}

  <div class="rapidas" aria-label="Acciones rápidas">
    <button type="button" class="trab-sec rapida" onclick={() => irVistaTrabajos('vincular')}>
      <Icono nombre="qr" />
      <span>Vincular escritorio</span>
    </button>
    <button
      type="button"
      class="trab-cta rapida"
      disabled={!enLinea}
      onclick={abrirHojaNuevo}
    >
      <Icono nombre="mas" />
      <span>Nuevo trabajo</span>
    </button>
  </div>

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
  .inicio { display: grid; gap: 12px; }
  .marca-row { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
  .logo-wrap { width: 38px; height: 38px; flex: none; }
  .cifras { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .cifra {
    min-height: 74px;
    padding: 10px 8px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 2px;
    transition: border-color 0.16s, background-color 0.16s;
  }
  .cifra:hover { border-color: var(--linea2); background: var(--hover); }
  .cifra b { font-size: 1.625rem; font-weight: 700; line-height: 1.05; color: var(--t-punt); font-variant-numeric: tabular-nums; }
  .cifra.alerta b { color: var(--atn); }
  .cifra span { font-size: 0.75rem; color: var(--txt2); font-weight: 500; }

  .pc-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; flex-wrap: wrap; }
  .pc-id { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .pc-ic {
    width: 40px; height: 40px; border-radius: 12px; background: var(--panel);
    display: grid; place-items: center; color: var(--pri-t); flex: none;
  }
  .pc-titulo { margin: 0; font-weight: 700; font-size: 0.9375rem; }
  .pc-sub { margin: 2px 0 0; font-size: 0.78125rem; color: var(--txt2); }
  .estado-pill {
    display: inline-flex; align-items: center; gap: 6px; padding: 5px 10px; border-radius: 99px;
    background: var(--atnf); color: var(--atn); font: 600 0.71875rem var(--mono);
  }
  .estado-pill.vivo { background: var(--sel); color: var(--pri-t); }
  .pc-nota { margin: 10px 0 0; font-size: 0.8125rem; color: var(--txt2); line-height: 1.45; }
  .btn-reco { margin-top: 12px; width: 100%; }

  .aviso-atajo {
    width: 100%;
    min-height: 58px;
    padding: 12px 14px;
    border-radius: 16px;
    background: var(--atnf);
    border: 1px solid var(--atn);
    color: var(--txt);
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
  }
  .aviso-ic {
    width: 36px; height: 36px; border-radius: 10px; background: var(--panel);
    color: var(--atn); display: grid; place-items: center; flex: none;
  }
  .aviso-txt { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .aviso-txt b { font-size: 0.875rem; }
  .aviso-txt small { font-size: 0.75rem; color: var(--txt2); }

  .retomar-btn {
    width: 100%;
    margin-top: 8px;
    padding: 14px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    text-align: left;
    display: grid;
    gap: 4px;
    transition: border-color 0.16s, background-color 0.16s;
  }
  .retomar-btn:hover { border-color: var(--linea2); background: var(--hover); }
  .retomar-top { display: flex; align-items: center; gap: 8px; }
  .retomar-top h3 { margin: 0; font-size: 0.9375rem; font-weight: 700; flex: 1; min-width: 0; }
  .retomar-sub { margin: 0; padding-left: 17px; font-size: 0.8125rem; color: var(--txt2); }
  .retomar-ev { margin: 4px 0 0; padding-left: 17px; font-size: 0.75rem; color: var(--txt3); }

  .rapidas { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .rapida { width: 100%; min-height: 48px; padding: 0 12px; }
  .priv-link { min-height: 36px; padding: 0 4px; }

  @media (max-width: 380px) {
    .rapidas { grid-template-columns: 1fr; }
  }
</style>
