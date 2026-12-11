<script lang="ts">
  import '../../src/app.css';
  import { tick } from 'svelte';
  import LineaTiempoTraza from '../../src/lib/modulos/persistente/LineaTiempoTraza.svelte';
  import { AcumuladorTraza, type SpanTraza } from '../../src/lib/modulos/persistente/trazaModelo';
  import type { PasoActividadRust } from '../../src/lib/servicios/vistaFases';
  import FasesResumen from '../../src/lib/modulos/persistente/FasesResumen.svelte';
  import { objetivosEstres } from '../../src/lib/modulos/persistente/estresPintadoModelo';
  import { mockIPC } from '@tauri-apps/api/mocks';

  const modelo = new AcumuladorTraza();
  const fases = new URLSearchParams(location.search).has('fases');
  const objetivo = objetivosEstres(0)[0];
  let eventos: PasoActividadRust[] = [];
  mockIPC((comando, args) => {
    if (comando === 'actividad_corrida') return { pasos: eventos.slice(Number(args?.desde ?? 0)), total: eventos.length,
      paso_vivo: { tipo: 'agente', inicio_ms: eventos[0]?.ts ?? Date.now(), agente: 'codex', rol: 'implementador' } };
    if (comando === 'objetivos' && args?.accion === 'trabajando') return { trabajando: true };
    if (comando === 'fase_evidencia') throw new Error('os error 2');
    throw new Error('Operación fuera del ensayo: ' + comando);
  });
  let spans = $state.raw<SpanTraza[]>([]);
  // El ensayo mide el modelo, el parche DOM de Svelte y el layout forzado, sin agentes.
  Object.assign(window, { agregarActividad: async (pasos: PasoActividadRust[]) => {
    eventos.push(...pasos);
    const inicio = performance.now();
    modelo.agregar(pasos);
    spans = modelo.instantanea();
    await tick();
    document.querySelector('main')!.getBoundingClientRect();
    return performance.now() - inicio;
  } });
</script>

<main>
  {#if fases}
    <FasesResumen {objetivo} />
  {:else}
    <h3>Plan de fases · Mini Tickets</h3>
    <LineaTiempoTraza {spans} activa={true} tokensParciales={false} visible={() => true} />
  {/if}
</main>

<style>
  main { padding:16px; height:100vh; overflow:auto; background:var(--bg); color:var(--txt); }
</style>
