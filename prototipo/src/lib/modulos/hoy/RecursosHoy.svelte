<script lang="ts">
  import { automatizaciones } from '$lib/modulos/automatizaciones/estado';
  import { usarNavegacion, type TareaVisible } from '$lib/estado';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { plegable } from '$lib/ui/transicion';
  import { abreviarTokens, type ListadoConsumo, type Precios } from '$lib/servicios/consumo';
  import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
  import { consumoHoy, cuotasHoy, fechaDeHoy, proximoHoy } from './recursosHoyModelo';

  let { tareas, cuentas, uso, ahora, abrirFase }: {
    tareas: TareaVisible[]; cuentas: ReadonlyMap<string, CuotaCuenta>; uso?: { listado: ListadoConsumo; precios: Precios };
    ahora: number; abrirFase: (t: TareaVisible, e: MouseEvent, fase?: string) => void;
  } = $props();
  const nav = usarNavegacion();
  const cuotas = $derived(cuotasHoy(cuentas, ahora));
  const proximas = $derived(proximoHoy(tareas, cuotas, $automatizaciones.error ? [] : $automatizaciones.lista, ahora));
  const usoDelDia = $derived(uso && consumoHoy(uso.listado.filas, uso.precios, new Date(ahora)));
  let metrica = $state<'tokens' | 'llamadas'>('tokens');
  const maxima = $derived(Math.max(1, ...(usoDelDia?.horas.map(h => h[metrica] ?? 0) ?? [])));
  const dolares = new Intl.NumberFormat('es-CR', { style: 'currency', currency: 'USD', maximumFractionDigits: 4 });
</script>

<section aria-labelledby="hoy-proximo">
  <h3 id="hoy-proximo">Próximo</h3>
  {#if proximas.length}
    <ul class="eventos">
      {#each proximas as fila (fila.id)}
        <li>
          {#snippet item()}
            <span><strong>{fila.titulo}</strong><small>{fila.detalle}</small></span>
            <small class="hora">{fila.fecha ? fechaDeHoy(fila.fecha, ahora) : 'Hora sin datos'}</small>
          {/snippet}
          {#if fila.tarea}
            <button class="fila-escritorio evento" data-fila onclick={e => abrirFase(fila.tarea!, e, fila.fase)}
              oncontextmenu={e => void menuEntidad(e, { tipo: 'fase', abrir: () => abrirFase(fila.tarea!, e, fila.fase) })}>{@render item()}</button>
          {:else}
            {@const destino = fila.automatizacion ? 'automatizaciones' : 'cuotas'}
            <button class="fila-escritorio evento" data-fila onclick={() => nav.irSeccion(destino)}
              oncontextmenu={e => void menuEntidad(e, { tipo: 'herramienta', abrir: () => nav.irSeccion(destino) })}>{@render item()}</button>
          {/if}
        </li>
      {/each}
    </ul>
  {:else}<p>Sin actividad programada registrada.</p>{/if}
  {#if $automatizaciones.error}<p role="status">Automatizaciones sin actualizar.</p>{/if}
</section>

<section aria-labelledby="hoy-consumo">
  <div class="titulo">
    <h3 id="hoy-consumo">Consumo de hoy</h3>
    {#if usoDelDia?.llamadas}
      <select class="control-vista" aria-label="Métrica por hora" bind:value={metrica}
        onkeydown={e => { if (['ArrowDown', 'ArrowUp', 'Home', 'End', 'j', 'k'].includes(e.key)) e.stopPropagation(); }}>
        <option value="tokens">Tokens</option><option value="llamadas">Llamadas</option>
      </select>
    {/if}
  </div>
  {#if usoDelDia?.llamadas}
    {@const { horas, costo, fechas, personalizada, llamadas, total } = usoDelDia}
    <div class="cifras">
      <strong>{costo.disponible ? `≈ ${dolares.format(costo.valor)}${costo.parcial ? ' parcial' : ''}` : 'Costo sin datos'}</strong>
      <small>{llamadas} {llamadas === 1 ? 'llamada registrada' : 'llamadas registradas'}</small>
    </div>
    {#if fechas.length || personalizada}
      <p>Tarifas consultadas {fechas.join(', ')}{personalizada ? (fechas.length ? ' · Ajustes personalizados' : 'en ajustes personalizados') : ''}</p>
    {/if}
    {#if metrica === 'tokens' && !horas.some(h => h.tokens !== undefined)}
      <p>Tokens por hora sin datos.</p>
    {:else}
      <svg viewBox="0 0 240 58" width="240" height="58" role="img" aria-label={metrica === 'tokens' ? 'Tokens de entrada y salida por hora' : 'Llamadas registradas por hora'}>
        <path d="M0 51H240 M0 27H240" />
        {#each horas as h (h.hora)}
          {@const valor = h[metrica]}
          {#if valor}
            {@const alto = Math.max(1, valor / maxima * 48)}
            <rect x={h.hora * 10 + 1} y={51 - alto} width="7" height={alto} rx="1">
              <title>{String(h.hora).padStart(2, '0')}:00 · {valor.toLocaleString('es-CR')} {metrica}</title>
            </rect>
          {/if}
        {/each}
      </svg>
      <div class="horas" aria-hidden="true"><span>00:00</span><span>06:00</span><span>12:00</span><span>18:00</span></div>
      <details use:plegable>
        <summary>Ver datos por hora</summary>
        <ul>
          {#each horas.filter(h => h.llamadas) as h (h.hora)}
            <li>{String(h.hora).padStart(2, '0')}:00 · {h.llamadas} {h.llamadas === 1 ? 'llamada' : 'llamadas'} · {h.tokens == null ? 'Tokens sin datos' : `${abreviarTokens(h.tokens)} tokens`}</li>
          {/each}
        </ul>
      </details>
    {/if}
    {#if total.cache_lectura != null}<p>{abreviarTokens(total.cache_lectura)} tokens reutilizados de caché</p>{/if}
    {#if total.cache_escritura != null}<p>{abreviarTokens(total.cache_escritura)} tokens guardados en caché</p>{/if}
  {:else}
    <p>{usoDelDia ? 'Sin llamadas fechadas hoy.' : 'Consumo sin datos.'}</p>
  {/if}
  {#if uso?.listado.ilegibles}<p role="status">Algunos registros de consumo no se pudieron leer.</p>{/if}

  <h4>Cuota por cuenta</h4>
  {#each cuotas as cuenta (cuenta.id)}
    <div class="cuenta">
      <strong>{cuenta.cuenta}</strong>
      {#each cuenta.ventanas as v (v.nombre)}
        <div class="ventana">
          <small>{v.nombre}{v.restante == null ? ' · Cuota sin datos' : ` · ${v.restante.toLocaleString('es-CR')} % disponible`}</small>
          {#if v.restante != null}
            <div class="medidor" role="meter" aria-label={`${cuenta.cuenta} · ${v.nombre}`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={v.restante}>
              <span style:width={v.restante + '%'}></span>
            </div>
          {/if}
          <small>{v.marcaReinicio == null ? 'Reinicio sin datos' : `Reinicio ${fechaDeHoy(v.marcaReinicio, ahora)}`}</small>
        </div>
      {:else}<small>Cuota sin datos</small>{/each}
    </div>
  {:else}<p>Cuotas sin datos.</p>{/each}
</section>

<style>
  section { padding-block:12px; border-top:1px solid var(--linea); }
  h3 { margin:0 0 6px; font-size:14px; }
  .titulo,.cifras,.horas { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  h4 { margin:12px 0 4px; font-size:12px; border-top:1px solid var(--linea); padding-top:9px; }
  ul { margin:0; padding:0; list-style:none; }
  .eventos li+li,.cuenta+.cuenta { border-top:1px solid var(--linea); }
  .evento { display:flex; justify-content:space-between; align-items:baseline; gap:8px; text-align:start; width:100%; height:auto; padding:5px 4px; }
  .evento span { display:grid; min-width:0; }
  .evento strong,.cuenta strong { font-size:12px; overflow-wrap:anywhere; }
  .hora { text-align:end; flex:none; }
  small,p,details,.horas { font-size:11px; color:var(--txt3); }
  p { margin:5px 0; }
  .cifras { margin:4px 0; }
  svg { display:block; width:100%; height:auto; }
  svg path { stroke:var(--linea); fill:none; }
  svg rect,.medidor span { fill:var(--ok); background:var(--ok); }
  .horas { margin-bottom:5px; }
  .cuenta,.ventana { display:grid; gap:3px; padding-block:4px; }
  .medidor { height:4px; border-radius:var(--r-control); background:var(--linea2); overflow:hidden; }
  .medidor span { display:block; height:100%; }
  summary { cursor:default; }
</style>
