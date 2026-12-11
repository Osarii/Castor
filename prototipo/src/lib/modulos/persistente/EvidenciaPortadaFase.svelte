<script lang="ts">
  import { falloTrazaLegible } from './textoHumanoModelo';
  import { plegable } from '$lib/ui/transicion';
  import { leerFase, type TareaObjetivo, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import EvidenciaVisibleFase from './EvidenciaVisibleFase.svelte';
  import PastillaAreaFase from './PastillaAreaFase.svelte';

  let { fase, proyecto }: { fase: TareaObjetivo; proyecto: string } = $props();
  let vista = $state<VistaEvidenciaFase>();
  let error = $state('');
  const run = $derived(fase.mision ?? fase.historial_misiones?.at(-1));
  const activa = $derived(fase.estado === 'en_curso');
  $effect(() => {
    if (!run) return;
    const id = run, contexto = proyecto, enCurso = activa;
    let vigente = true, pendiente = false;
    async function cargar() {
      if (pendiente) return;
      pendiente = true;
      try {
        const datos = await leerFase(id, contexto, true);
        if (vigente) { vista = datos; error = ''; }
      } catch (e) {
        if (vigente && !enCurso) error = String(e);
      } finally { pendiente = false; }
    }
    void cargar();
    const intervalo = enCurso ? setInterval(cargar, 3500) : undefined;
    return () => { vigente = false; clearInterval(intervalo); };
  });
</script>

{#if run}
  <details use:plegable>
    <summary>{fase.plan_fase?.titulo ?? fase.criterio}<PastillaAreaFase area={fase.plan_fase?.area} /></summary>
    {#if fase.plan_fase?.motivo_fase_unica}<p>{fase.plan_fase.motivo_fase_unica}</p>{/if}
    {#if vista?.evidence.run_id === run}<EvidenciaVisibleFase {vista} />
    {:else if error}<p role="status">No se pudo leer la evidencia de esta corrida. {falloTrazaLegible(error)}</p>
    {:else}<p role="status">{activa ? 'Esperando el resumen del agente…' : 'Cargando evidencia…'}</p>{/if}
  </details>
{/if}

<style>
  details { padding: 8px 10px; border-bottom: 1px solid var(--linea); }
  summary { cursor: default; overflow-wrap: anywhere; font-size: .8125rem; }
  p { font-size: .8125rem; color: var(--txt2); }
</style>
