<script lang="ts">
  import { onMount } from 'svelte';
  import { avisosPendientes, cargarAvisos, cargarTrabajos, irProyecto, ir, irSeccion, proyectos, trabajos, reuniones } from '$lib/estado';
  const avisos = $derived(avisosPendientes());
  const pendientes = $derived(trabajos.lista.filter((t) => t.esperandoFde));
  const reunionesHoy = $derived(reuniones.lista.filter((r) => r.ahora));
  onMount(() => { if (!trabajos.cargado) void cargarTrabajos(); if (!avisosPendientes().length) void cargarAvisos(); });
  function abrirTrabajo(id: string) {
    const p = proyectos.lista.find((p) => p.trabajo_id === id);
    if (p) irProyecto(p.id, 'fases'); else irSeccion('proyectos');
  }
</script>
<main class="tablero hoy">
  <header><p class="mono">Entra → Proyecto → Fases → Entrega</p><h1>Hoy</h1><p class="sub">Decisiones y eventos que necesitan tu atención.</p></header>
  {#if trabajos.error}<p role="alert">No se pudieron cargar los trabajos: {trabajos.error}</p>{/if}
  <section class="bloque"><h2>Necesita tu decisión <span>{pendientes.length + avisos.length}</span></h2>
    {#each pendientes as t}<button onclick={() => abrirTrabajo(t.id)}><strong>{t.titulo}</strong><small>{t.etapaActual || 'Trabajo en espera'} · Revisar fases</small></button>{/each}
    {#each avisos as a}<button onclick={() => abrirTrabajo(a.trabajoId)}><strong>{a.titulo}</strong><small>{a.trabajoNombre} · Revisar trabajo</small></button>{/each}
    {#if pendientes.length + avisos.length === 0}<p>Sin decisiones pendientes. Revisa tus proyectos o las entradas nuevas.</p>{/if}
  </section>
  <section class="bloque"><h2>Reuniones de hoy <span>{reunionesHoy.length}</span></h2>
    {#each reunionesHoy as r}<button onclick={() => ir('reuniones')}><strong>{r.cliente}</strong><small>{r.hora} · {r.detalle}</small></button>{/each}
    {#if !reunionesHoy.length}<p>No hay reuniones marcadas para hoy.</p>{/if}
  </section>
</main>
<style>
  .hoy{display:grid;align-content:start;gap:22px}.hoy header p:first-child{color:var(--pri)}.bloque{background:var(--panel);border:1px solid var(--linea);border-radius:18px;padding:20px;max-width:920px}.bloque h2{font-size: 1.0625rem;margin:0 0 12px}.bloque h2 span{font: 600 0.75rem var(--mono);color:var(--atn);margin-left:8px}.bloque button{display:grid;text-align:left;width:100%;padding:12px 0;border-top:1px solid var(--linea);gap:3px}.bloque button:hover strong{color:var(--pri)}.bloque small,.bloque p{color:var(--txt2);font-size: 0.8125rem}.bloque p{margin:12px 0 0}button:focus-visible{outline:2px solid var(--pri);outline-offset:2px}
</style>
