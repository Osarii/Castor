<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import BannerAvisoReal from '../componentes/BannerAvisoReal.svelte';
  import BarraInferior, { type DestinoBarra } from '../componentes/BarraInferior.svelte';
  import {
    cargarDatosEmpresario,
    cerrarBannerEmpresario,
    detenerRealtimeEmpresario,
    empresario,
    resolverAvisoEmpresario,
  } from '../estado/empresario.svelte';
  import { sesion } from '../estado/sesion.svelte';
  import ContarProblema from './ContarProblema.svelte';
  import InicioEmpresario from './InicioEmpresario.svelte';
  import MiTrabajoEmpresario from './MiTrabajoEmpresario.svelte';
  import YoEmpresario from './YoEmpresario.svelte';

  type TabEmpresario = 'inicio' | 'contar' | 'trabajo' | 'yo';
  let tab = $state<TabEmpresario>('inicio');

  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto).length);

  const DESTINOS: DestinoBarra[] = $derived([
    { id: 'inicio', etiqueta: 'Inicio', icono: 'panel' },
    { id: 'contar', etiqueta: 'Contar', icono: 'mic' },
    { id: 'trabajo', etiqueta: 'Mi trabajo', icono: 'maletin', insignia: pendientes },
    { id: 'yo', etiqueta: 'Yo', icono: 'usuario' },
  ]);

  onMount(() => {
    if (sesion.perfil?.id) void cargarDatosEmpresario(sesion.perfil.id);
  });

  onDestroy(() => detenerRealtimeEmpresario());
</script>

<main class="movil-cuerpo">
  <BannerAvisoReal
    aviso={empresario.bannerAviso}
    onresolver={(id) => void resolverAvisoEmpresario(id)}
    oncerrar={cerrarBannerEmpresario}
    onverBandeja={() => (tab = 'trabajo')}
  />

  {#if empresario.error}
    <p class="err-emp" role="alert">{empresario.error}</p>
  {/if}

  {#if tab === 'inicio'}
    <InicioEmpresario oncontar={() => (tab = 'contar')} ontrabajo={() => (tab = 'trabajo')} />
  {:else if tab === 'contar'}
    <ContarProblema onverTrabajo={() => (tab = 'trabajo')} />
  {:else if tab === 'trabajo'}
    <MiTrabajoEmpresario oncontar={() => (tab = 'contar')} />
  {:else}
    <YoEmpresario />
  {/if}
</main>

<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => (tab = id as TabEmpresario)} />

<style>
  .err-emp {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
</style>
