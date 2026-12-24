<script lang="ts">
  import { contar } from '$lib/ui/movimiento';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
  import type { AgenteActivo } from './armazonModelo';
  import type { usarDatosArmazon } from './datosArmazon.svelte';
  import { fraseActividad, textoVerificadas } from './contadorEstadoModelo';
  import { menuEntidad } from './menuEntidad';

  let { datos, activos, lados, verificadas, detalleMotor, alternarMotor, abrirAgentes, abrirVerificadas, abrirConsumo, abrirCuotas }: {
    datos: ReturnType<typeof usarDatosArmazon>;
    /** Los trabajos de cada agente; sin valor cuando la lectura no está al día. */
    activos?: readonly AgenteActivo[][];
    /** Las fases del proyecto en el que se trabaja. */
    lados?: readonly TonoLado[];
    verificadas?: number;
    /** Si el detalle del motor está abierto; sin valor donde no se puede abrir. */
    detalleMotor?: boolean;
    alternarMotor: () => void; abrirAgentes: () => void; abrirVerificadas: () => void; abrirConsumo: () => void; abrirCuotas: () => void;
  } = $props();

  const motor = $derived(datos.motor == null ? 'Motor sin dato' : datos.motor ? 'Motor en línea' : 'El motor no responde');
  const frase = $derived(activos ? fraseActividad(activos) : 'Actividad sin dato');
  const consumo = $derived(datos.consumo ?? 'Sin dato');
  const cuotas = $derived(datos.cuotasBarra);
  const lecturaCuotas = $derived(cuotas.length ? cuotas.map(c => `${c.proveedor}, ${c.agotada ? `sin cuota, ${c.texto}` : c.texto}`).join('; ') : 'sin dato');
  function contexto(evento: MouseEvent, text: string, action: () => void) {
    void menuEntidad(evento, { tipo: 'herramienta', acciones: [{ id: 'abrir', text, action }] });
  }
</script>

{#snippet marcaMotor()}
  <svg class="rombo" class:en-linea={datos.motor} viewBox="0 0 12 12" aria-hidden="true"><path d="M6 1l5 5-5 5-5-5z" /></svg>
  {#if datos.motor}<span class="solo-lector">{motor}</span>{:else}<span class="texto">{motor}</span>{/if}
{/snippet}

<footer class="estado" aria-label="Estado de Quimera">
  {#if detalleMotor === undefined}
    <span class="motor" title={motor}>{@render marcaMotor()}</span>
  {:else}
    <button class="motor" class:mal={datos.motor === false} title={motor} aria-expanded={detalleMotor} onclick={alternarMotor}>{@render marcaMotor()}</button>
  {/if}
  <button class="ahora" class:trabaja={!!activos?.length} data-recorrido="trabajando" title={frase} aria-label={`${frase}. Ver agentes`} onclick={abrirAgentes}
    oncontextmenu={e => contexto(e, 'Ver agentes', abrirAgentes)}>
    {#if activos?.length && lados}<FiguraProyecto {lados} tamano={24} gruesa viva />{/if}
    <span class="texto">{frase}</span>
  </button>
  <span class="aire"></span>
  <button class="verificadas" aria-label={verificadas === undefined ? 'Ver verificaciones' : textoVerificadas(verificadas)} onclick={abrirVerificadas}>
    {#if verificadas !== undefined}<b use:contar={{ valor: verificadas, entrada: false, cambios: true }}></b><span aria-hidden="true">{verificadas === 1 ? 'verificada hoy' : 'verificadas hoy'}</span>
    {:else}<span>Verificaciones sin dato</span>{/if}
  </button>
  <button class="consumo" aria-label={`Ver consumo de hoy · ${consumo}`} title={`Consumo de hoy · ${consumo}`} onclick={abrirConsumo} oncontextmenu={e => contexto(e, 'Ver consumo', abrirConsumo)}>
    {#if datos.costoHoy}<b>{datos.costoHoy}</b><span>hoy</span>{:else}<span>Consumo sin dato</span>{/if}
  </button>
  <button class="cuotas" aria-label={`Ver cuotas por cuenta · ${lecturaCuotas}`} title={cuotas.map(c => c.detalle).join('\n') || 'Ver cuotas por cuenta'} onclick={abrirCuotas}
    oncontextmenu={e => contexto(e, 'Ver cuotas por cuenta', abrirCuotas)}>
    {#each cuotas as c (c.proveedor)}
      <span class="cuota" class:agotada={c.agotada}>
        <span>{c.proveedor}</span>
        <span class="medidores">{#each c.cuentas as queda}<i class:sin-dato={queda === null} style:--queda={(queda ?? 0) / 100}></i>{/each}</span>
        <b>{c.texto}</b>
      </span>
    {:else}<span>Cuotas sin dato</span>{/each}
  </button>
</footer>

<style>
  .estado { --raya:color-mix(in srgb,var(--txt3) 42%,transparent);
    position:relative; display:flex; align-items:stretch; flex:none; min-width:0; height:38px; padding:0 14px 0 18px; overflow:clip; white-space:nowrap;
    background:var(--menu-fondo); color:var(--txt2); font:500 13px/1 var(--sans); font-variant-numeric:tabular-nums; }
  /* Las marcas de regla del menú de Ajustes, acostadas. */
  .estado::before { content:''; position:absolute; inset:0 0 auto; height:5px; pointer-events:none; border-top:1px solid var(--raya);
    background:repeating-linear-gradient(90deg,var(--raya) 0 1px,transparent 1px 50px) 0 0/100% 5px no-repeat,repeating-linear-gradient(90deg,var(--raya) 0 1px,transparent 1px 10px) 0 0/100% 2px no-repeat; }
  button,.motor { display:flex; flex:none; min-width:0; align-items:center; gap:6px; padding:4px 11px 0; border-radius:0; color:inherit; }
  button:hover { color:var(--hoy-titulo); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-3px; }
  .motor { padding-inline:6px; gap:8px; }
  .rombo { width:12px; height:12px; flex:none; fill:none; stroke:currentColor; stroke-width:1.6; }
  .rombo.en-linea { fill:var(--figura-lista); stroke:var(--figura-lista); }
  .mal { color:var(--hoy-rojo-texto); font-weight:600; }
  .mal .rombo { fill:currentColor; }
  .ahora { flex:0 1 auto; gap:9px; font-size:14px; }
  .ahora.trabaja { color:var(--hoy-verde); font-weight:600; }
  .texto { min-width:0; padding-block:2px; overflow:hidden; text-overflow:ellipsis; }
  .aire { flex:1 0 12px; }
  b { font-weight:600; color:var(--txt); }
  .cuotas { gap:20px; padding-inline-end:4px; }
  .cuota { display:flex; align-items:center; gap:7px; }
  .medidores { display:flex; gap:3px; transform:skewX(-20deg); }
  .medidores i { width:26px; height:10px; background:linear-gradient(var(--figura-lista),var(--figura-lista)) 0 0/calc(var(--queda) * 100%) 100% no-repeat,var(--figura-pendiente); }
  .medidores i:not(:only-child) { width:15px; }
  .medidores i.sin-dato { background:none; box-shadow:inset 0 0 0 1px var(--figura-pendiente); }
  .agotada b { color:var(--hoy-rojo-texto); }
  .agotada i { background:var(--figura-atencion); }
  .solo-lector { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
  @media (max-width:1180px) { .cuotas { gap:14px; } .medidores { display:none; } }
  @media (max-width:980px) { .verificadas { display:none; } }
  @media (max-width:820px) { .consumo { display:none; } }
  @media (max-width:640px) { .cuotas { display:none; } }
</style>
