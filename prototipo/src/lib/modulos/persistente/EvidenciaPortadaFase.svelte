<script lang="ts">
  import { falloTrazaLegible } from './textoHumanoModelo';
  import { plegable } from '$lib/ui/transicion';
  import { leerFase, type TareaObjetivo, type VistaEvidenciaFase } from '$lib/servicios/objetivos';
  import EvidenciaVisibleFase from './EvidenciaVisibleFase.svelte';
  import type { EstadoFaseHoy } from '$lib/servicios/planVivo';
  import { etiquetaFase, tituloFase } from '$lib/modulos/tablero/fasesModelo';
  import { AREAS_FASE } from './planFasesModelo';

  let { fase, tono, proyecto, abrir }: { fase: TareaObjetivo; tono: EstadoFaseHoy; proyecto: string; abrir: () => void } = $props();
  let abierta = $state(false);
  // Solo se lee la evidencia que se pide ver.
  let pedida = $state(false);
  $effect(() => { if (abierta) pedida = true; });
  let vista = $state<VistaEvidenciaFase>();
  let error = $state('');
  const run = $derived(fase.mision ?? fase.historial_misiones?.at(-1));
  const activa = $derived(fase.estado === 'en_curso');
  $effect(() => {
    if (!run || !pedida) return;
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
  <details use:plegable bind:open={abierta}>
    <summary data-fase={tono} title={fase.plan_fase && AREAS_FASE[fase.plan_fase.area]}>
      <i aria-hidden="true"></i><span><b>{tituloFase(fase)}</b><small>{etiquetaFase(fase.estado, tono)}</small></span><em>{abierta ? 'Ocultar' : 'Ver evidencia'}</em>
    </summary>
    <div class="evidencia">
    {#if fase.plan_fase?.motivo_fase_unica}<p>{fase.plan_fase.motivo_fase_unica}</p>{/if}
    {#if vista?.evidence.run_id === run}<EvidenciaVisibleFase {vista} />
    {:else if error}<p role="status">No se pudo leer la evidencia de esta corrida. {falloTrazaLegible(error)}</p>
    {:else}<p role="status">{activa ? 'Esperando el resumen del agente…' : 'Cargando evidencia…'}</p>{/if}
      <button type="button" class="control-vista" onclick={abrir}>Abrir en Fases</button>
    </div>
  </details>
{/if}

<style>
  summary { display:flex; align-items:flex-start; gap:16px; margin:0 -12px; padding:9px 12px; border-radius:12px; list-style:none; cursor:default; }
  summary::-webkit-details-marker { display:none; }
  summary:hover { background:var(--hoy-fila); }
  summary:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  i { flex:none; inline-size:13px; block-size:13px; margin:5px 3px 0; border-radius:2.5px; background:var(--figura-pendiente); transform:rotate(45deg); }
  [data-fase='verificada'] i { background:var(--figura-lista); }
  [data-fase='en_curso'] i { background:var(--figura-curso); }
  [data-fase='atencion'] i { background:var(--figura-atencion); }
  span { flex:1; min-width:0; }
  b { display:block; color:var(--txt); font-size:16px; font-weight:600; line-height:1.4; overflow-wrap:anywhere; }
  small { color:var(--txt2); font-size:14px; }
  em { flex:none; color:var(--txt2); font-size:14px; font-style:normal; font-weight:600; line-height:1.6; }
  .evidencia { padding:4px 0 14px 35px; }
  p { font-size:14px; color:var(--txt2); }
  .evidencia > button { margin-top:10px; }
  @media (hover:hover) and (pointer:fine) {
    details:not([open]) em { opacity:0; }
    summary:is(:hover, :focus-visible) em { opacity:1; }
  }
</style>
