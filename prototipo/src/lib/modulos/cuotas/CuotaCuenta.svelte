<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import BarraUso from '$lib/ui/BarraUso.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { untrack } from 'svelte';
  import type { PeriodoCuota } from './cuotasVistaModelo';
  import { fechaLectura, ventanas, type Proveedor } from './modelo';
  import { formatoUsd } from './usoLocalModelo';
  import { lecturasCuotas } from './estado';
  import { servicioCuotas } from './servicio';

  let { proveedor, cuenta, servicio = servicioCuotas, autoConsultar = true, conectada = false, ventanaDestacada }: {
    proveedor: Proveedor; cuenta: string; servicio?: typeof servicioCuotas;
    autoConsultar?: boolean; ventanaDestacada?: PeriodoCuota;
    /** Codex solo se consulta solo si la cuenta ya tiene sesión: abrir su servidor cuesta. */
    conectada?: boolean;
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
    if (autoConsultar && (proveedor !== 'codex' || conectada)) untrack(() => { if (!lectura) void consultar(); });
  });
</script>

<section aria-label="Cuota de {cuenta}">
  {#if cargando && !lectura}<CargaEscritorio mensaje="Consultando cuota…" />{:else}
  <div class="ventanas" aria-live="polite" aria-busy={cargando}>
    {#each ventanas(lectura) as ventana}
      <div class="ventana" class:destacada={ventanaDestacada === ventana.nombre}>
        <div class="valor">
          <span>{ventana.nombre === 'Sesión' ? 'Límite de 5 horas' : 'Límite semanal'}</span>
          <strong>{ventana.usado == null ? 'Sin porcentaje' : `${Math.round(ventana.usado)} % usado`}</strong>
        </div>
        {#if ventana.usado !== null}
          <BarraUso valor={ventana.usado} etiqueta={`${ventana.nombre === 'Sesión' ? 'Límite de 5 horas' : 'Límite semanal'}: porcentaje usado`} id={ventana.nombre} {valores} />
          {#if ventana.reinicio !== 'Sin dato'}<span class="reinicio">Reinicia: {ventana.reinicio}</span>{/if}
          {#if ventana.reinicioPasado}<span class="aviso">Ya se reinició; vuelve a consultar.</span>{/if}
        {/if}
        {#if ventana.costoApi}
          <span class="costo" title={ventana.costoApi.modelosSinTarifa.length ? `Sin tarifa conocida: ${ventana.costoApi.modelosSinTarifa.join(', ')}` : 'Tarifas públicas por millón de tokens'}>≈ {formatoUsd(ventana.costoApi.usd)} si fuera por API{ventana.costoApi.modelosSinTarifa.length ? ' (parcial)' : ''}</span>
        {/if}
      </div>
    {/each}
  </div>
  {#if proveedor === 'claude' && lectura && !lectura.datos}<p>Claude no informa el porcentaje de sus límites a otras apps; el costo sale del historial local de esta cuenta.</p>{/if}
  {/if}
  <footer>
    <span>Recibido: {fechaLectura(lectura)}</span>
    <button class="b" type="button" title="Mínimo cinco minutos entre consultas por perfil" disabled={cargando} onclick={consultar}>{cargando ? 'Consultando…' : 'Consultar cuota'}</button>
  </footer>
  {#if error}<p role="alert">{error} {lectura?.datos ? 'Lectura sin actualizar.' : ''}</p>{/if}
  {#if lectura?.motivo}<details use:plegable><summary>Por qué falta la lectura</summary><p>{lectura.motivo}</p></details>{/if}
</section>

<style>
  section { container:cuotas / inline-size; display:grid; gap:8px; min-width:0; font-size:var(--f-sec); }
  .ventanas { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:12px; }
  .ventana { display:grid; align-content:start; gap:4px; min-width:0; }
  .destacada { border-inline-start:2px solid var(--acento-texto); padding-inline-start:8px; }
  .valor,footer { display:flex; align-items:center; justify-content:space-between; gap:6px; flex-wrap:wrap; }
  strong { color:var(--txt); font-variant-numeric:tabular-nums; }
  .reinicio,footer,details,p { color:var(--txt2); overflow-wrap:anywhere; line-height:1.4; }
  .aviso { color:var(--atn); }
  .costo { color:var(--txt2); font-variant-numeric:tabular-nums; }
  p { margin:0; }
  summary { cursor:default; }
  @container cuotas (max-width:380px) { .ventanas { grid-template-columns:1fr; } }
</style>
