<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { empresario } from '../estado/empresario.svelte';
  import { sesion } from '../estado/sesion.svelte';

  let {
    oncontar,
    ontrabajo,
  }: {
    oncontar: () => void;
    ontrabajo: () => void;
  } = $props();

  const primerNombre = $derived(sesion.usuario?.nombre.split(' ')[0] ?? 'empresario');
  const empresa = $derived(sesion.usuario?.empresa ?? 'Tu negocio');
  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto).length);

  const etiquetaEtapa: Record<string, string> = {
    recibido: 'Recibido',
    en_revision: 'En revisión',
    propuesta: 'Propuesta lista',
    aceptado: 'Aceptado',
    en_marcha: 'En marcha',
  };
</script>

<div class="emp-inicio">
  <section class="movil-card saludo">
    <div class="saludo-top">
      <span class="logo-sm" aria-hidden="true"><Logo /></span>
      <div>
        <span class="mono">{empresa}</span>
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
      <span class="pill-etapa">{etiquetaEtapa[empresario.trabajo.etapa] ?? 'En proceso'}</span>
    </div>
    <h2>{empresario.trabajo.titulo}</h2>
    <p class="movil-sub">{empresario.trabajo.consultor} · {empresario.trabajo.enviadoHace}</p>
    <p class="presu">{empresario.trabajo.presupuesto}</p>

    <button type="button" class="movil-sec btn-ver" onclick={ontrabajo}>
      Ver avance y decisiones
      {#if pendientes > 0}
        <span class="badge-inline">{pendientes}</span>
      {/if}
    </button>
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
  .btn-contar { margin-top: 16px; min-height: 54px; font-size: 15.5px; }

  .estado-trabajo { display: grid; gap: 6px; }
  .est-cab { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .pill-etapa {
    padding: 4px 10px;
    border-radius: 99px;
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    font: 600 11.5px var(--mono);
  }
  :global([data-theme='dark']) .pill-etapa { color: var(--ac); }
  .estado-trabajo h2 { margin: 2px 0 0; font-size: 17px; font-weight: 700; }
  .presu { margin: 2px 0 6px; font-weight: 600; font-size: 13.5px; color: var(--ac); }
  .btn-ver { margin-top: 4px; }
  .badge-inline {
    min-width: 22px;
    height: 22px;
    padding: 0 6px;
    border-radius: 99px;
    background: var(--ambar);
    color: #fff;
    font: 700 11px var(--mono);
    display: grid;
    place-items: center;
  }
</style>
