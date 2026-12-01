<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { empresario, trabajoActivoEmpresario } from '../estado/empresario.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let {
    oncontar,
    ontrabajo,
  }: {
    oncontar: () => void;
    ontrabajo: () => void;
  } = $props();

  const primerNombre = $derived(sesion.perfil?.nombre.trim().split(' ')[0] || 'hola');
  const negocio = $derived(sesion.perfil?.negocio.trim() || 'Tu negocio');
  const activo = $derived(trabajoActivoEmpresario());
  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto).length);

  const etiquetaEtapa: Record<string, string> = {
    recibido: 'Recibido',
    revision: 'En revisión',
    propuesta: 'Propuesta lista',
    aceptado: 'Aceptado',
    en_marcha: 'En marcha',
    terminado: 'Terminado',
  };
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="emp-inicio">
  <section class="movil-card saludo">
    <div class="saludo-top">
      <span class="logo-sm" aria-hidden="true"><Logo /></span>
      <div>
        <span class="mono">{negocio}</span>
        <h1 class="movil-h1">Hola, {primerNombre}</h1>
      </div>
    </div>
    <p class="movil-sub">
      Cuéntanos qué te quita tiempo en tu negocio. Con palabras normales, sin términos técnicos.
    </p>

    <button type="button" class="movil-cta btn-contar" onclick={oncontar}>
      <Icono nombre="mic" />Contar mi problema
    </button>
  </section>

  <section class="movil-card estado-trabajo" aria-label="Estado de tu trabajo actual">
    <div class="est-cab">
      <span class="mono">Tu trabajo actual</span>
      {#if activo}
        <span class="pill-etapa">{etiquetaEtapa[activo.estado] ?? activo.estado}</span>
      {/if}
    </div>

    {#if empresario.cargando}
      <p class="movil-sub">Cargando tus trabajos…</p>
    {:else if activo}
      <h2>{activo.titulo}</h2>
      <p class="movil-sub">{activo.resumen}</p>
      <button type="button" class="movil-sec btn-ver" onclick={ontrabajo}>
        Ver avance y decisiones
        {#if pendientes > 0}
          <span class="badge-inline">{pendientes}</span>
        {/if}
      </button>
    {:else}
      <h2>Aún no tienes trabajos</h2>
      <p class="movil-sub">
        Cuando nos cuentes un problema, aquí verás su avance paso a paso y cualquier decisión pendiente.
      </p>
    {/if}
  </section>

  <div class="movil-priv">
    <Icono nombre="candado" />
    <span>Sin analíticas. Tu audio no se comparte.</span>
  </div>
</div>

<style>
  .emp-inicio { display: grid; gap: 12px; }
  .saludo-top { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; }
  .logo-sm { width: 40px; height: 40px; flex: none; }
  .btn-contar { margin-top: 16px; min-height: 54px; font-size: 0.96875rem; }

  .estado-trabajo { display: grid; gap: 6px; }
  .est-cab { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .pill-etapa {
    padding: 4px 10px;
    border-radius: 99px;
    background: var(--prif);
    color: var(--pri-t);
    font: 600 0.71875rem var(--mono);
  }
  :global([data-theme='dark']) .pill-etapa { color: var(--pri-t); }
  .estado-trabajo h2 { margin: 2px 0 0; font-size: 1.0625rem; font-weight: 700; }
  .btn-ver { margin-top: 6px; }
  .badge-inline {
    min-width: 22px;
    height: 22px;
    padding: 0 6px;
    border-radius: 99px;
    background: var(--atn);
    color: var(--sobre-aviso);
    font: 700 0.6875rem var(--mono);
    display: grid;
    place-items: center;
  }
</style>
