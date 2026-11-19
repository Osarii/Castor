<script lang="ts">
  import BarraInferior, { type DestinoBarra } from '../componentes/BarraInferior.svelte';
  import { empresario } from '../estado/empresario.svelte';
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
</script>

<main class="movil-cuerpo">
  {#if tab === 'inicio'}
    <InicioEmpresario
      oncontar={() => (tab = 'contar')}
      ontrabajo={() => (tab = 'trabajo')}
    />
  {:else if tab === 'contar'}
    <ContarProblema onverTrabajo={() => (tab = 'trabajo')} />
  {:else if tab === 'trabajo'}
    <MiTrabajoEmpresario />
  {:else}
    <YoEmpresario />
  {/if}
</main>

<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => (tab = id as TabEmpresario)} />
