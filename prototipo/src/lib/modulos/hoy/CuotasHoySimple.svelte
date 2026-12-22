<script lang="ts">
  import { usarNavegacion } from '$lib/estado';
  import type { ResumenCuotaCuenta } from '$lib/servicios/planVivo';
  import IconoAgente from '$lib/ui/IconoAgente.svelte';
  import { progreso } from '$lib/ui/movimiento';
  import { gruposCuota } from './portadaHoyModelo';

  let { cuotas, consumoLinea }: {
    cuotas: readonly ResumenCuotaCuenta[];
    consumoLinea: string | null;
  } = $props();

  const nav = usarNavegacion();
  const grupos = $derived(gruposCuota(cuotas));
  const valores = new Map<string, number>();
</script>

<section id="cuotas-hoy" aria-labelledby="titulo-cuotas-hoy">
  <h3 id="titulo-cuotas-hoy">Cuotas</h3>
  {#each grupos as g (g.proveedor)}
    <button type="button" class="grupo" data-fila onclick={() => nav.irSeccion('cuotas')}>
      <span class="linea"><strong><IconoAgente agente={g.proveedor} tamano={15} />{g.nombre}</strong><span>{g.resumen}</span></span>
      <span class="barras">
        {#each g.cuentas as c (c.id)}
          <span class="pista-cuota" role="img" aria-label={c.lectura} title={c.lectura} data-tono={c.tono}>
            <span use:progreso={{ valor: (c.disponible ?? 0) / 100, id: c.id, valores }}></span>
          </span>
        {/each}
      </span>
      {#if g.nota}<small title={g.nota}>{g.nota}</small>{/if}
    </button>
  {:else}
    <p>Sin cuentas con datos de cuota todavía.</p>
  {/each}
  {#if consumoLinea}
    <button type="button" class="consumo" onclick={() => nav.irSeccion('consumo')} title="Ver detalle del consumo de hoy">{consumoLinea[0].toLocaleUpperCase('es-CR')}{consumoLinea.slice(1)}</button>
  {/if}
</section>

<style>
  section { min-width:0; }
  h3 { margin:0 0 10px; color:var(--hoy-titulo); font-size:21px; font-weight:700; letter-spacing:-.015em; }
  .grupo { display:block; width:calc(100% + 20px); margin:0 -10px 3px; padding:7px 10px; border-radius:10px; }
  .grupo:hover { background:var(--hoy-fila); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .linea { display:flex; justify-content:space-between; gap:10px; font-size:15px; }
  .linea strong { display:inline-flex; align-items:center; gap:7px; color:var(--txt); font-weight:600; }
  .linea > span { color:var(--txt2); font-variant-numeric:tabular-nums; }
  .barras { display:flex; gap:5px; margin-top:7px; }
  .pista-cuota { flex:1; height:9px; overflow:hidden; border-radius:3px; background:var(--figura-pendiente); }
  .pista-cuota > span { display:block; height:100%; background:var(--figura-lista); transform-origin:left; }
  .pista-cuota[data-tono='rojo'] > span { background:var(--figura-atencion); }
  small { display:block; margin-top:6px; overflow:hidden; color:var(--txt2); font-size:13px; text-overflow:ellipsis; white-space:nowrap; }
  .consumo { margin-top:6px; padding:4px 0; color:var(--txt2); font-size:13px; }
  .consumo:hover { color:var(--hoy-titulo); }
  p { margin:0; color:var(--txt2); font-size:14px; }
</style>
