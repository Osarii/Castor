<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import CuentaCorreoMovil from '../componentes/CuentaCorreoMovil.svelte';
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
  import { iniciarNavegacionMovil } from '../navegacion';
  import ContarProblema from './ContarProblema.svelte';
  import InicioEmpresario from './InicioEmpresario.svelte';
  import MiTrabajoEmpresario from './MiTrabajoEmpresario.svelte';
  import YoEmpresario from './YoEmpresario.svelte';

  type TabEmpresario = 'inicio' | 'contar' | 'trabajo' | 'yo';
  let tab = $state<TabEmpresario>('inicio');
  let navegacion: ReturnType<typeof iniciarNavegacionMovil> | null = null;

  function irTab(destino: TabEmpresario) { navegacion?.ir(destino); }

  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto).length);

  const DESTINOS: DestinoBarra[] = $derived([
    { id: 'inicio', etiqueta: 'Inicio', icono: 'panel' },
    { id: 'contar', etiqueta: 'Contar', icono: 'mic' },
    { id: 'trabajo', etiqueta: 'Mi trabajo', icono: 'maletin', insignia: pendientes },
    { id: 'yo', etiqueta: 'Cuenta', icono: 'usuario' },
  ]);

  onMount(() => {
    navegacion = iniciarNavegacionMovil('empresario', 'inicio', (ruta) => {
      if (['inicio', 'contar', 'trabajo', 'yo'].includes(ruta)) tab = ruta as TabEmpresario;
    });
    if (sesion.perfil?.id) void cargarDatosEmpresario(sesion.perfil.id);
  });

  onDestroy(() => { navegacion?.destruir(); detenerRealtimeEmpresario(); });
</script>

<CuentaCorreoMovil abrir={() => irTab('yo')} />
<main class="movil-cuerpo">
  <BannerAvisoReal
    aviso={empresario.bannerAviso}
    onresolver={resolverAvisoEmpresario}
    oncerrar={cerrarBannerEmpresario}
    onverBandeja={() => irTab('trabajo')}
  />

  {#if empresario.error}
    <p transition:suave|global class="err-emp" role="alert">{empresario.error}</p>
  {/if}

  <div class="vistas-moviles">
  {#if tab === 'inicio'}
    <InicioEmpresario oncontar={() => irTab('contar')} ontrabajo={() => irTab('trabajo')} />
  {:else if tab === 'contar'}
    <ContarProblema onverTrabajo={() => irTab('trabajo')} />
  {:else if tab === 'trabajo'}
    <MiTrabajoEmpresario oncontar={() => irTab('contar')} />
  {:else}
    <YoEmpresario />
  {/if}
  </div>
</main>

<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => irTab(id as TabEmpresario)} />

<style>
  .err-emp {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--atnf);
    color: var(--atn);
    font-size: 0.8125rem;
  }
</style>
