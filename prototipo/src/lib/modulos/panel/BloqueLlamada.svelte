<script lang="ts">
  import { servicios } from '$lib/servicios';
  import type { Reunion, Turno } from '$lib/tipos';

  let { reuniones }: { reuniones: Reunion[] } = $props();
  const ultima = $derived(reuniones.find((r) => r.id) ?? null);
  let turnos = $state<Turno[]>([]);
  // Los turnos que chocan entre sí los marca el servidor al extraer los requisitos: nada se inventa aquí.
  const choques = $derived(turnos.filter((t) => t.choque).slice(0, 2));

  $effect(() => {
    const id = ultima?.id;
    turnos = [];
    if (!id) return;
    let vigente = true;
    servicios.obtenerTranscripcion(id).then((t) => { if (vigente) turnos = t; }).catch(() => {});
    return () => { vigente = false; };
  });
</script>

<div class="blq llamada">
  {#if ultima}
    <div class="blq-cab"><h2>Última llamada · {ultima.cliente}</h2><span class="mono">{ultima.cuando} · {ultima.hora}</span></div>
    {#if choques.length === 2}
      <div class="choque">
        <div class="q"><span class="mono">{choques[0].t}</span>«{choques[0].texto}»</div>
        <span class="vs mono" aria-label="contradice">≠</span>
        <div class="q"><span class="mono">{choques[1].t}</span>«{choques[1].texto}»</div>
      </div>
    {:else}
      <p class="sin">{ultima.detalle}. No hay contradicciones marcadas en esta llamada.</p>
    {/if}
  {:else}
    <div class="blq-cab"><h2>Última llamada</h2></div>
    <p class="sin">Aún no hay llamadas transcritas.</p>
  {/if}
</div>

<style>
  .llamada { grid-column: span 7; }
  .choque { display: grid; grid-template-columns: 1fr auto 1fr; gap: 10px; align-items: center; }
  .q { background: var(--panel); border-radius: 12px; padding: 10px 12px; font-size: 0.8125rem; color: var(--txt2); }
  .q .mono { display: block; color: var(--atn); margin-bottom: 4px; }
  .vs { font-size: 0.8125rem; font-weight: 700; color: var(--atn); }
.sin { margin: 0; color: var(--txt3); }
</style>
