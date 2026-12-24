<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { fotogramas } from '$lib/ui/movimiento';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { ControlCupos } from '$lib/modulos/cerebro/controlCupos.svelte';
  import { importeUSD } from '$lib/modulos/cerebro/gasto';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import Prisma from './dibujo/Prisma.svelte';
  import Camino from './dibujo/Camino.svelte';

  const id = $props.id();
  const c = new ControlCupos(() => 'gasto');
  onMount(() => { void c.ejecutar(() => c.actualizar()); return () => { c.montado = false; }; });
  // El motor cuenta el día en UTC.
  const renueva = new Date(Date.UTC(2026, 0, 1)).toLocaleTimeString('es-CR', { hour: 'numeric', minute: '2-digit' });
  const gasto = $derived(c.estado?.config.gasto);
  const reservado = $derived(c.estado?.reservado_centavos ?? 0);
  const parte = $derived(gasto ? Math.min(1, reservado / gasto.diario_centavos) : 0);
  const lleno = $derived(!!gasto && reservado >= gasto.diario_centavos);
  const crecer = (nodo: SVGElement) => {
    if (movimientoReducido()) return;
    const marcha = fotogramas(nodo as unknown as HTMLElement, [{ clipPath: 'inset(0 100% 0 0)' }, { clipPath: 'inset(0 0 0 0)' }], .6, 'expo.out', .2);
    return { destroy: marcha.matar };
  };
</script>

{#snippet dibujo(ancho: number)}
  {#if !c.estado}<div class="hueco">{#if !c.error}<CargaEscritorio mensaje="Cargando presupuesto…" />{:else}<p>Sin datos para mostrar.</p>{/if}</div>
  {:else}
    {@const d = 54}
    {@const w = ancho - d - 8}
    {@const llamadas = gasto ? gasto.diario_centavos / gasto.invocacion_centavos : 0}
    <svg width={ancho} height="196" aria-hidden="true">
      <Prisma x={2} y={140} ancho={w} alto={96} {d} hueca />
      {#if gasto && reservado}<g use:crecer><Prisma x={2} y={140} ancho={Math.max(6, w * parte)} alto={96} {d} tono={lleno ? 'rojo' : 'lista'} /></g>{/if}
      {#if gasto && llamadas <= 60}<g class="marcas">{#each Array.from({ length: Math.floor(llamadas) }, (_, i) => i + 1) as i (i)}<path d="M{2 + w * i / llamadas} 148v8" />{/each}</g>{/if}
      <Camino puntos={[[8, 174], [ancho - 16, 174]]} tono={lleno ? 'corte' : gasto ? 'luz' : 'quieto'} />
    </svg>
    <p class="leyenda">{gasto ? 'Cada marca es una llamada al máximo permitido.' : 'Claude no tiene límite: no se reserva nada antes de llamar.'}</p>
  {/if}
{/snippet}

<PantallaAjuste {dibujo} encabezado="Presupuesto de Claude" estado={c.estado ? (gasto ? (lleno ? 'Límite alcanzado' : 'Con límite') : 'Sin límite') : undefined} mal={lleno} ocupado={c.ocupado}
  titulo={!c.estado ? (c.error ? 'No se pudo leer el presupuesto' : 'Leyendo tu presupuesto') : !gasto ? 'Sin límite diario' : lleno ? 'Se llegó al límite de hoy' : `Van ${importeUSD(reservado)} de ${importeUSD(gasto.diario_centavos)}`}
  detalle={!c.estado ? undefined : gasto ? `Es lo reservado hoy. Se renueva a las ${renueva}` : 'Poné uno si usás Claude pagando por uso.'}
  datos={gasto ? [['Queda hoy', importeUSD(Math.max(0, gasto.diario_centavos - reservado))], ['Por llamada', `Hasta ${importeUSD(gasto.invocacion_centavos)}`]] : c.estado ? [['Reservado hoy', importeUSD(reservado)]] : []}>
  {#snippet acciones()}
    {#if c.pendiente}
      <button type="submit" form={`${id}-gasto`} class="aj-b grande lleno" disabled={c.ocupado}>Guardar presupuesto</button>
      <button type="button" class="aj-b grande suelto" disabled={c.ocupado} onclick={() => c.descartar()}>Descartar</button>
    {:else}<button type="button" class="aj-b grande suelto" disabled={c.ocupado} onclick={() => c.ejecutar(() => c.actualizar())}>{c.error ? 'Reintentar' : 'Actualizar'}</button>{/if}
  {/snippet}
  {#if c.error}<p class="aj-aviso mal" role="alert">{c.error}</p>{/if}
  {#if c.mensaje}<p class="aj-aviso" role="status">{c.mensaje}</p>{/if}
  {#if c.estado}
    <form id={`${id}-gasto`} aria-label="Presupuesto de Claude" onsubmit={e => { e.preventDefault(); void c.ejecutar(() => c.guardar()); }}>
      <LineaAjuste titulo="Poner un límite por día" detalle="Claude reserva un importe antes de cada llamada. Con el límite activo, las fases de Codex y Gravity se pausan antes de llamar.">
        {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" disabled={c.ocupado} bind:checked={c.usarGasto} />{/snippet}
      </LineaAjuste>
      {#if c.usarGasto}
        <LineaAjuste titulo="Límite por día" detalle="En dólares. Cambiarlo no borra lo que ya se reservó hoy.">
          {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-campo monto" type="text" inputmode="decimal" maxlength="10" required disabled={c.ocupado} bind:value={c.diarioGasto} />{/snippet}
        </LineaAjuste>
        <LineaAjuste titulo="Máximo por llamada" detalle="Se reserva completo aunque la llamada falle o use menos. La última del día se ajusta a lo que queda.">
          {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-campo monto" type="text" inputmode="decimal" maxlength="10" required disabled={c.ocupado} bind:value={c.invocacionGasto} />{/snippet}
        </LineaAjuste>
        <LineaAjuste titulo="Acepto que es un estimado" detalle="Puede pasarse un poco y no cubre cobros fuera de Quimera.">
          {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} type="checkbox" required disabled={c.ocupado} bind:checked={c.aceptadoGasto} />{/snippet}
        </LineaAjuste>
      {/if}
    </form>
    <p class="aj-nota">Funciona con Claude Code 2.1.217 o más nuevo.</p>
  {/if}
</PantallaAjuste>

<style>
  .hueco { display:grid; place-items:center; min-height:180px; color:var(--txt2); }
  .hueco p { margin:0; }
  svg { display:block; overflow:visible; }
  .marcas { stroke:var(--aj-hilo); stroke-width:2; }
  .leyenda { margin:4px 0 0; font-size:14px; color:var(--txt2); }
  .monto { width:112px; text-align:end; font-variant-numeric:tabular-nums; }
</style>
