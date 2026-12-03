<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { fechaLectura, ventanas, type Proveedor } from './modelo';
  import { lecturasCuotas } from './estado';
  import { servicioCuotas } from './servicio';

  let { proveedor, cuenta, servicio = servicioCuotas }: {
    proveedor: Proveedor; cuenta: string; servicio?: typeof servicioCuotas;
  } = $props();
  const lectura = $derived($lecturasCuotas[`${proveedor}:${cuenta}`] ?? null);
  let cargando = $state(false);
  let error = $state('');
  async function consultar() {
    if (cargando) return;
    cargando = true;
    error = '';
    try { await servicio.consultar(proveedor, cuenta); }
    catch { error = 'No se pudo verificar la cuota. Vuelve a consultar.'; }
    finally { cargando = false; }
  }
  onMount(() => { if (proveedor !== 'codex' && !lectura) void consultar(); });
</script>

<section aria-label="Cuota de {cuenta}">
  <div class="ventanas" aria-live="polite" aria-busy={cargando}>
    {#each ventanas(lectura) as ventana}
      <div class="ventana">
        <div class="valor"><span>{ventana.nombre}</span><strong>{ventana.usado == null ? '—' : `${Math.round(ventana.usado)} % usado`}</strong></div>
        {#if ventana.usado !== null}
          <meter min="0" max="100" value={ventana.usado} aria-label={`${ventana.nombre}: porcentaje usado`}></meter>
        {:else}
          <span class="sin-dato">{ventana.motivo}</span>
        {/if}
        <span class="reinicio">Reinicia: {ventana.reinicio === 'Sin dato' ? '— · sin fecha' : ventana.reinicio}</span>
        {#if ventana.reinicioPasado}<span class="aviso">Reinicio pasado; vuelve a consultar.</span>{/if}
      </div>
    {/each}
  </div>
  <footer>
    <span>Recibido: {fechaLectura(lectura)}</span>
    {#if proveedor === 'codex' || error}
      <button class="b" type="button" title="Consulta a pedido; mínimo cinco minutos entre consultas por perfil. Puede contactar al proveedor." disabled={cargando} onclick={consultar}>{cargando ? 'Consultando…' : 'Consultar cuota'}</button>
    {/if}
  </footer>
  {#if error}<p transition:suave|global role="alert">{error} {lectura?.datos ? 'Se conserva la lectura anterior.' : ''}</p>{/if}
  {#if lectura?.motivo}<details use:plegable><summary>Detalle de disponibilidad</summary><p>{lectura.motivo}</p></details>{/if}
</section>

<style>
  section { container:cuotas / inline-size; display:grid; gap:8px; min-width:0; font-size:var(--f-sec); }
  .ventanas { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .ventana { display:grid; align-content:start; gap:4px; min-width:0; }
  .valor,footer { display:flex; align-items:center; justify-content:space-between; gap:6px; flex-wrap:wrap; }
  strong { color:var(--txt); font-variant-numeric:tabular-nums; }
  .reinicio,.sin-dato,footer,details,p { color:var(--txt2); overflow-wrap:anywhere; line-height:1.4; }
  .aviso { color:var(--atn); }
  p { margin:0; }
  summary { cursor:pointer; }
  meter { appearance:none; width:100%; height:6px; border:0; border-radius:var(--r-capsula); background:var(--linea2); overflow:hidden; }
  meter::-webkit-meter-bar { background:var(--linea2); border:0; border-radius:var(--r-capsula); }
  meter::-webkit-meter-optimum-value { background:var(--pri-t); }
  meter::-moz-meter-bar { background:var(--pri-t); }
  @container cuotas (max-width:380px) { .ventanas { grid-template-columns:1fr; } }
</style>
