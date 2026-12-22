<script lang="ts">
  import { abreviarTokens } from '$lib/servicios/consumo';
  import { ventanas, type Lectura } from '../cuotas/modelo';
  import { formatoUsd } from '../cuotas/usoLocalModelo';
  import { textoReinicio } from '$lib/shell/armazonModelo';
  import { progreso } from '$lib/ui/movimiento';
  import { tonoCuotaSimple } from '../hoy/hoySimpleModelo';
  import { cuentaRegresivaCuota } from './registroAgentesModelo';

  let { cuota, ahora, compacta = false }: { cuota?: Lectura; ahora: number; compacta?: boolean } = $props();
  const formato = new Intl.NumberFormat('es-CR', { maximumFractionDigits: 1 });
  const valores = new Map<string, number>();
  const lecturas = $derived(ventanas(cuota, ahora));
  const validas = $derived(lecturas.filter(v => v.restante != null && !v.reinicioPasado));
  const visibles = $derived(compacta ? [...validas].sort((a, b) => a.restante! - b.restante!).slice(0, 1) : validas);
</script>

{#each visibles as v (v.nombre)}
  {@const restante = v.restante!}
  {@const cuenta = cuentaRegresivaCuota(restante, v.marcaReinicio, ahora)}
  {@const reinicio = textoReinicio(v.marcaReinicio, ahora).replace(/^reinicia\b/, 'Vuelve')}
  <div class="ventana">
    <div class="lectura"><span>{v.nombre}</span><strong>{restante === 0 ? 'Cuota agotada' : `${formato.format(restante)} % disponible`}</strong></div>
    <div class="pista-cuota" aria-hidden="true" data-tono={tonoCuotaSimple(restante)}>
      <span use:progreso={{ valor: restante / 100, id: v.nombre, valores }}></span>
    </div>
    {#if cuenta}<span role="timer" title={reinicio}>Se reinicia en {cuenta}</span>
    {:else}<span>{reinicio[0].toLocaleUpperCase('es-CR')}{reinicio.slice(1)}</span>{/if}
  </div>
{/each}
{#if !compacta || !visibles.length}
  {#each lecturas.filter(v => v.tokensLocales != null).slice(0, compacta ? 1 : undefined) as v (v.nombre)}
    <div class="ventana">{v.costoApi ? `≈ ${formatoUsd(v.costoApi.usd)} si fuera por API` : `${abreviarTokens(v.tokensLocales!)} tokens locales`} · {v.nombre === 'Sesión' ? 'últimas 5 h' : 'últimos 7 días'}</div>
  {/each}
{/if}
{#if !validas.length && (compacta || (cuota && !lecturas.some(v => v.tokensLocales != null)))}
  <div class="ventana">
    <div class="lectura"><span>Cuota</span><strong>Sin dato</strong></div>
    <div class="pista-cuota" aria-hidden="true"></div>
    {#if lecturas.some(v => v.reinicioPasado)}<span>Pendiente de actualizar</span>{/if}
  </div>
{/if}

<style>
  .ventana { display:grid; gap:5px; min-width:0; color:var(--txt2); font-size:13px; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
  .ventana + .ventana { margin-top:10px; }
  .lectura { display:flex; flex-wrap:wrap; justify-content:space-between; gap:2px 8px; }
  strong { color:var(--txt); font-weight:600; }
  .pista-cuota { height:9px; overflow:hidden; border-radius:3px; background:var(--figura-pendiente); }
  .pista-cuota > span { display:block; height:100%; background:var(--figura-lista); transform-origin:left; }
  .pista-cuota[data-tono='rojo'] > span { background:var(--figura-atencion); }
  .pista-cuota[data-tono='rojo'] + span { color:var(--hoy-rojo-texto); }
</style>
