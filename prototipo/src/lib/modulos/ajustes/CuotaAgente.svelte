<script lang="ts">
  import { abreviarTokens } from '$lib/servicios/consumo';
  import { ventanas } from '../cuotas/modelo';
  import { textoReinicio } from '$lib/shell/armazonModelo';
  import type { Lectura } from '../cuotas/modelo';
  let { cuota, ahora, compacta = false }: { cuota?: Lectura; ahora: number; compacta?: boolean } = $props();
  const lecturas = $derived(ventanas(cuota, ahora));
  const validas = $derived(lecturas.filter(v => v.restante != null && !v.reinicioPasado));
  const visibles = $derived(compacta ? [...validas].sort((a, b) => a.restante! - b.restante!).slice(0, 1) : validas);
</script>

{#each visibles as v (v.nombre)}
  <div class="ventana">
    <span>{v.nombre} · {new Intl.NumberFormat('es-CR', { maximumFractionDigits: 1 }).format(v.restante!)} % disponible</span>
    <progress max="100" value={v.restante} aria-label={`Cuota de ${v.nombre.toLowerCase()} disponible`}></progress>
    {#if v.marcaReinicio !== null}<span>{textoReinicio(v.marcaReinicio, ahora)}</span>{/if}
  </div>
{/each}
{#if !compacta || !visibles.length}
  {#each lecturas.filter(v => v.tokensLocales != null).slice(0, compacta ? 1 : undefined) as v (v.nombre)}
    <div class="ventana">{abreviarTokens(v.tokensLocales!)} tokens locales · {v.nombre === 'Sesión' ? 'últimas 5 h' : 'últimos 7 días'}</div>
  {/each}
{/if}

<style>
  .ventana { display:grid; gap:4px; color:var(--txt2); font-size:var(--f-sec); }
  .ventana + .ventana { margin-top:9px; }
  progress { display:block; width:100%; height:5px; appearance:none; border:0; overflow:hidden; border-radius:4px; background:var(--campo); }
  progress::-webkit-progress-bar { background:var(--campo); border-radius:4px; }
  progress::-webkit-progress-value { background:var(--pri-t); border-radius:4px; }
  progress::-moz-progress-bar { background:var(--pri-t); border-radius:4px; }
</style>
