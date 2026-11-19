<script lang="ts">
  import { estaEnLinea, reintentarConexion } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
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

<div class="fde-ini">
  <section class="movil-card">
    <div class="marca-row">
      <span class="logo-sm" aria-hidden="true"><Logo /></span>
      <div>
        <span class="mono">Control remoto · Castor</span>
        <h1 class="movil-h1">Bienvenido de nuevo, {primerNombre}</h1>
      </div>
    </div>

    <div class="cifras" aria-label="Resumen de tus trabajos">
      <button type="button" class="cifra" onclick={() => onirTab('trabajos')}>
        <b>{cifras.activos}</b>
        <span>Activos</span>
      </button>
      <button type="button" class="cifra alerta" onclick={() => onirTab('avisos')}>
        <b>{cifras.esperando}</b>
        <span>Esperando</span>
      </button>
      <button type="button" class="cifra" onclick={() => onirTab('trabajos')}>
        <b>{cifras.terminados}</b>
        <span>Terminados</span>
      </button>
    </div>
  </section>

  <section class="movil-card pc-card" aria-label="Estado de conexión">
    <div class="pc-top">
      <div class="pc-id">
        <span class="pc-ic"><Icono nombre="wifi" /></span>
        <div>
          <strong>{enLinea ? 'En línea' : 'Sin conexión'}</strong>
          <small>Supabase · {cifras.activos} trabajos activos</small>
        </div>
      </div>
      <span class="pill-pc" class:vivo={enLinea}>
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
    {#if reciente}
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
      <Icono nombre="qr" />Vincular escritorio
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
  .marca-row { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
  .logo-sm { width: 38px; height: 38px; flex: none; }
  .cifras { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .cifra {
    min-height: 74px;
    padding: 10px 8px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 2px;
  }
  .cifra b { font-size: 25px; font-weight: 700; color: var(--verde); font-variant-numeric: tabular-nums; }
  :global([data-theme='dark']) .cifra b { color: var(--ac); }
  .cifra.alerta b { color: var(--ambar); }
  .cifra span { font-size: 12px; color: var(--tx-2); }

  .pc-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap; }
  .pc-id { display: flex; align-items: center; gap: 10px; }
  .pc-ic {
    width: 38px; height: 38px; border-radius: 11px; background: var(--bloque-2);
    color: var(--ac); display: grid; place-items: center; flex: none;
  }
  .pc-id strong { display: block; font-size: 14.5px; }
  .pc-id small { display: block; font-size: 12px; color: var(--tx-2); }
  .pill-pc {
    padding: 4px 10px; border-radius: 99px;
    background: var(--ambar-bg); color: var(--ambar); font: 600 11.5px var(--mono);
  }
  .pill-pc.vivo { background: rgba(124, 179, 66, 0.18); color: var(--verde); }
  :global([data-theme='dark']) .pill-pc.vivo { color: var(--ac); }
  .pc-nota { margin: 8px 0 0; font-size: 13px; color: var(--tx-2); line-height: 1.45; }

  .retomar-btn {
    width: 100%;
    margin-top: 8px;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    text-align: left;
    display: grid;
    gap: 4px;
  }
  .ret-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .retomar-btn small { font-size: 12.5px; color: var(--tx-2); }

  .rapidas { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  @media (max-width: 380px) {
    .rapidas { grid-template-columns: 1fr; }
  }
</style>
