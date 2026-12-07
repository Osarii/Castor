<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import BarraUso from '$lib/ui/BarraUso.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { untrack } from 'svelte';
  import type { PeriodoCuota } from './cuotasVistaModelo';
  import { fechaLectura, ventanas, type Proveedor } from './modelo';
  import { lecturasCuotas } from './estado';
  import { servicioCuotas } from './servicio';

  let { proveedor, cuenta, servicio = servicioCuotas, autoConsultar = true, ventanaDestacada }: {
    proveedor: Proveedor; cuenta: string; servicio?: typeof servicioCuotas;
    autoConsultar?: boolean; ventanaDestacada?: PeriodoCuota;
  } = $props();
  const lectura = $derived($lecturasCuotas[`${proveedor}:${cuenta}`] ?? null);
  const valores = new Map<string, number>();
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
  $effect(() => {
    if (autoConsultar && proveedor !== 'codex') untrack(() => { if (!lectura) void consultar(); });
  });
</script>

<section aria-label="Cuota de {cuenta}">
  {#if cargando && !lectura}<CargaEscritorio mensaje="Consultando cuota…" />{:else}
  <div class="ventanas" aria-live="polite" aria-busy={cargando}>
    {#each ventanas(lectura) as ventana}
      <div class="ventana" class:destacada={ventanaDestacada === ventana.nombre}>
        {#if ventana.tokensLocales !== null}
          <div class="valor">
            <span>{ventana.nombre === 'Sesión' ? 'Últimas 5 horas' : 'Últimos 7 días'}</span>
            <strong>{ventana.tokensLocales.toLocaleString('es-CR')} tokens</strong>
          </div>
        {:else}
        <div class="valor"><span>{ventana.nombre}</span><strong>{ventana.usado == null ? '—' : `${Math.round(ventana.usado)} % usado`}</strong></div>
        {#if ventana.usado !== null}
          <BarraUso valor={ventana.usado} etiqueta={`${ventana.nombre}: porcentaje usado`} id={ventana.nombre} {valores} />
        {:else}
          <span class="sin-dato">{ventana.motivo}</span>
        {/if}
        <span class="reinicio">Reinicia: {ventana.reinicio === 'Sin dato' ? '— · sin fecha' : ventana.reinicio}</span>
        {#if ventana.reinicioPasado}<span class="aviso">Reinicio pasado; vuelve a consultar.</span>{/if}
        {/if}
      </div>
    {/each}
  </div>
  {#if lectura?.usoLocal}<p>Uso registrado en el historial local de este perfil, incluida la caché. El límite oficial de Claude y su hora de reinicio no están disponibles.</p>{/if}
  {/if}
  <footer>
    <span>Recibido: {fechaLectura(lectura)}</span>
    {#if proveedor !== 'agy' || error}
      <button class="b" type="button" title="Mínimo cinco minutos entre consultas por perfil" disabled={cargando} onclick={consultar}>{cargando ? 'Consultando…' : proveedor === 'claude' ? 'Actualizar uso local' : 'Consultar cuota'}</button>
    {/if}
  </footer>
  {#if error}<p role="alert">{error} {lectura?.datos ? 'Lectura sin actualizar.' : ''}</p>{/if}
  {#if lectura?.motivo}<details use:plegable><summary>Por qué falta la lectura</summary><p>{lectura.motivo}</p></details>{/if}
</section>

<style>
  section { container:cuotas / inline-size; display:grid; gap:8px; min-width:0; font-size:var(--f-sec); }
  .ventanas { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .ventana { display:grid; align-content:start; gap:4px; min-width:0; }
  .destacada { border-inline-start:2px solid var(--ok); padding-inline-start:8px; }
  .valor,footer { display:flex; align-items:center; justify-content:space-between; gap:6px; flex-wrap:wrap; }
  strong { color:var(--txt); font-variant-numeric:tabular-nums; }
  .reinicio,.sin-dato,footer,details,p { color:var(--txt2); overflow-wrap:anywhere; line-height:1.4; }
  .aviso { color:var(--atn); }
  p { margin:0; }
  summary { cursor:default; }
  @container cuotas (max-width:380px) { .ventanas { grid-template-columns:1fr; } }
</style>
