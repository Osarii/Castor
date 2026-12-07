<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { estaEnLinea, reintentarConexion } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { cargarDatosFde, fde, resumenCifrasFde, trabajoRecienteFde } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let {
    onirTab,
    onabrirTrabajo,
  }: {
    onirTab: (tab: 'inicio' | 'trabajos' | 'avisos' | 'yo') => void;
    onabrirTrabajo: (id: string) => void;
  } = $props();

  const cifras = $derived(resumenCifrasFde());
  const reciente = $derived(trabajoRecienteFde());
  const enLinea = $derived(estaEnLinea());
  const primerNombre = $derived(sesion.perfil?.nombre.trim().split(' ')[0] || 'consultor');

  async function reintentar() {
    await reintentarConexion(async () => {
      if (sesion.perfil?.id) await cargarDatosFde(sesion.perfil.id);
    });
  }
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="fde-ini">
  <section class="movil-card resumen-card">
    <div class="marca-row">
      <span class="mono">Control remoto · Hola, {primerNombre}</span>
    </div>
    <h1 class="movil-h1 hero-title">Tus trabajos <span>en marcha</span></h1>

    <div class="cifras" aria-label="Resumen de tus trabajos">
      <button type="button" class="cifra" onclick={() => onirTab('trabajos')}>
        <b>{cifras.activos}</b>
        <span>Activos</span>
      </button>
      <button type="button" class="cifra alerta" onclick={() => onirTab('avisos')}>
        <b>{cifras.pendientes}</b>
        <span>Avisos pendientes</span>
      </button>
      <button type="button" class="cifra" onclick={() => onirTab('yo')}>
        <b>{fde.dispositivos.length}</b>
        <span>Dispositivos</span>
      </button>
    </div>
    {#if cifras.pausados > 0}
      <p class="movil-sub resumen-pausa">{cifras.pausados} {cifras.pausados === 1 ? 'trabajo pausado' : 'trabajos pausados'} · {cifras.terminados} terminados</p>
    {:else if cifras.terminados > 0}
      <p class="movil-sub resumen-pausa">{cifras.terminados} terminados</p>
    {/if}
  </section>

  <section class="movil-card pc-card" aria-label="Estado de conexión">
    <div class="pc-top">
      <div class="pc-id">
        <span class="pc-ic"><Icono nombre="wifi" /></span>
        <div>
          <strong>{enLinea ? 'En línea' : 'Sin conexión'}</strong>
          <small>Servicio de datos · {cifras.activos} trabajos activos</small>
        </div>
      </div>
      <span class="pill-pc" class:vivo={enLinea}>
        {enLinea ? 'En línea' : 'Solo lectura'}
      </span>
    </div>
    <p class="pc-nota">
      {#if enLinea}
        Los avisos se sincronizan al recibirlos y al reconectar.
      {:else}
        Sin conexión. Puedes consultar los datos ya cargados o reintentar.
      {/if}
    </p>
    {#if !enLinea}
      <button
        type="button"
        class="movil-sec"
        style="margin-top:10px"
        onclick={() => void reintentar()}
      >
        <Icono nombre="wifi" />Reintentar
      </button>
    {/if}
  </section>

  <section class="movil-card" aria-label="Retomar último trabajo">
    <span class="mono">Retomar</span>
    {#if fde.cargando}
      <p class="movil-sub">Cargando trabajos…</p>
    {:else if reciente}
      <button type="button" class="retomar-btn" onclick={() => onabrirTrabajo(reciente.id)}>
        <div class="ret-top">
          <strong>{tituloCorto(reciente.titulo) || reciente.titulo}</strong>
          <Icono nombre="sig" />
        </div>
        <small>{etiquetaEmpresario(reciente.empresario_nombre, reciente.empresario_negocio)} · {etiquetaEstadoTrabajo(reciente.estado)}</small>
      </button>
    {:else}
      <p class="movil-sub" style="margin-top:6px">
        Aún no tienes trabajos. Crea uno nuevo o espera a que un empresario envíe un problema.
      </p>
    {/if}
  </section>

  <div class="rapidas">
    <button type="button" class="movil-sec" onclick={() => onirTab('yo')}>
      <Icono nombre="panel" />Ver dispositivos
    </button>
    <button
      type="button"
      class="movil-cta"
      disabled={!enLinea}
      onclick={() => (fde.hojaNuevoAbierta = true)}
    >
      <Icono nombre="mas" />Nuevo trabajo
    </button>
  </div>

  <div class="movil-priv">
    <Icono nombre="candado" />
    <span>Sin analíticas. Tu audio no se comparte.</span>
  </div>
</div>

<style>
  .fde-ini { display: grid; gap: 12px; }
  .resumen-card { border-top: 3px solid var(--pri); }
  .marca-row { display: flex; align-items: center; margin-bottom: 4px; }
  .hero-title { max-width: 10ch; margin: 2px 0 18px; font-size: clamp(2.55rem, 12vw, 3.45rem); }
  .hero-title span { display: block; color: var(--pri); text-shadow: none; }
  .cifras { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0; border: 2px solid var(--txt); }
  .cifra {
    min-width: 0;
    min-height: 82px;
    padding: 10px 8px;
    border-radius: 0;
    background: var(--bg);
    border: 0;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 2px;
  }
  .cifra + .cifra { border-left: 1px solid var(--txt2); }
  .cifra:first-child { background: var(--pri); color: #fff; }
  .cifra b { font: 900 2.2rem/0.95 Impact, Haettenschweiler, 'Arial Narrow Bold', 'Nunito Variable', sans-serif; color: inherit; font-variant-numeric: tabular-nums; }
  .cifra.alerta b { color: var(--atn); }
  .cifra:first-child span { color: #fff; }
  .cifra span { font-size: 0.625rem; font-weight: 800; color: var(--txt2); text-transform: uppercase; letter-spacing: 0.06em; text-align:center; }
  .resumen-pausa { margin-top: 10px; }

  .pc-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap; }
  .pc-id { display: flex; align-items: center; gap: 10px; }
  .pc-ic {
    width: 38px; height: 38px; border-radius: 0; background: var(--panel-2); border:1px solid var(--linea2);
    color: var(--pri-t); display: grid; place-items: center; flex: none;
  }
  .pc-id strong { display: block; font-size: 0.90625rem; }
  .pc-id small { display: block; font-size: 0.75rem; color: var(--txt2); }
  .pill-pc {
    padding: 4px 10px; border-radius: 0;
    background: var(--atnf); color: var(--atn); font: 600 0.71875rem var(--mono);
  }
  .pill-pc.vivo { background: var(--prif); color: var(--pri-t); }
  :global([data-theme='dark']) .pill-pc.vivo { color: var(--pri-t); }
  .pc-nota { margin: 8px 0 0; font-size: 0.8125rem; color: var(--txt2); line-height: 1.45; }

  .retomar-btn {
    width: 100%;
    margin-top: 8px;
    padding: 12px 14px;
    border-radius: 0;
    background: var(--panel-2);
    border: 1px solid var(--linea);
    text-align: left;
    display: grid;
    gap: 4px;
  }
  .ret-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .retomar-btn small { font-size: 0.78125rem; color: var(--txt2); }

  .rapidas { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  @media (max-width: 380px) {
    .rapidas { grid-template-columns: 1fr; }
  }
</style>
