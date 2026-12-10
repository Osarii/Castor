<script lang="ts">
  import { abreviarTokens } from '$lib/servicios/consumo';
  import { ventanas, type Lectura } from '../cuotas/modelo';
  import { formatoUsd } from '../cuotas/usoLocalModelo';
  import { textoReinicio } from '$lib/shell/armazonModelo';
  import { arcoCuota } from '$lib/ui/movimiento';
  import { cuentaRegresivaCuota, giroCuota } from './registroAgentesModelo';

  let { cuota, ahora, compacta = false }: { cuota?: Lectura; ahora: number; compacta?: boolean } = $props();
  const formato = new Intl.NumberFormat('es-CR', { maximumFractionDigits: 1 });
  const lecturas = $derived(ventanas(cuota, ahora));
  const validas = $derived(lecturas.filter(v => v.restante != null && !v.reinicioPasado));
  const visibles = $derived(compacta ? [...validas].sort((a, b) => a.restante! - b.restante!).slice(0, 1) : validas);
</script>

{#each visibles as v (v.nombre)}
  {@const restante = v.restante!}
  {@const grados = giroCuota(restante)}
  {@const cuenta = cuentaRegresivaCuota(restante, v.marcaReinicio, ahora)}
  <div class="ventana">
    <span class="anillo" class:agotado={restante === 0} aria-hidden="true">
      <span class="mitad derecha"><span class="arco" use:arcoCuota={grados[0]}></span></span>
      <span class="mitad izquierda"><span class="arco" use:arcoCuota={grados[1]}></span></span>
    </span>
    <div>
      <strong>{v.nombre} · {restante === 0 ? 'Cuota agotada' : `${formato.format(restante)} % disponible`}</strong>
      {#if cuenta}<span role="timer" title={textoReinicio(v.marcaReinicio, ahora)}>Se reinicia en {cuenta}</span>
      {:else if v.marcaReinicio !== null}<span>{textoReinicio(v.marcaReinicio, ahora)}</span>
      {:else if restante === 0}<span>El proveedor no indicó la hora de reinicio.</span>{/if}
    </div>
  </div>
{/each}
{#if !compacta || !visibles.length}
  {#each lecturas.filter(v => v.tokensLocales != null).slice(0, compacta ? 1 : undefined) as v (v.nombre)}
    <div class="ventana">{v.costoApi ? `≈ ${formatoUsd(v.costoApi.usd)} si fuera por API` : `${abreviarTokens(v.tokensLocales!)} tokens locales`} · {v.nombre === 'Sesión' ? 'últimas 5 h' : 'últimos 7 días'}</div>
  {/each}
{/if}
{#if cuota && !validas.length && !lecturas.some(v => v.tokensLocales != null)}
  <div class="ventana">{lecturas.some(v => v.reinicioPasado) ? 'Cuota pendiente de actualizar' : 'Cuota no disponible'}</div>
{/if}

<style>
  .ventana { display:flex; align-items:center; gap:8px; color:var(--txt2); font-size:var(--f-sec); font-variant-numeric:tabular-nums; }
  .ventana + .ventana { margin-top:8px; }
  .ventana div { display:grid; gap:2px; }
  strong { color:var(--txt); font-weight:600; }
  .anillo { position:relative; display:block; width:30px; aspect-ratio:1; flex:none; border-radius:50%; background:var(--linea); }
  .anillo.agotado { background:var(--atn); }
  .anillo::after { content:''; position:absolute; inset:4px; border-radius:50%; background:var(--panel); }
  .mitad, .arco { position:absolute; inset:0; border-radius:50%; }
  .derecha { clip-path:inset(0 0 0 50%); }
  .izquierda { clip-path:inset(0 50% 0 0); }
  .derecha .arco { clip-path:inset(0 50% 0 0); }
  .izquierda .arco { clip-path:inset(0 0 0 50%); }
  .arco { background:var(--traza-en-curso); }
</style>
