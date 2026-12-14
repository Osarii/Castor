<script lang="ts">
  import PastillaEstado from '$lib/ui/PastillaEstado.svelte';

  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import { getContext, tick } from 'svelte';
  import type { TareaObjetivo } from '../persistente/contrato';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { barridoCarga, desplegarAcordeon } from '$lib/ui/movimiento';
  import { entradaFasePortada, hoverFasePortada, pulsoFasePortada, avancePortada } from './movimientoPortada';
  import { duracionFase, estadosFase, motivoFasePortada, resumenFasePortada, tituloCortoFase } from './tableroModelo';

  let { fases, abierta, animar, abrir }: {
    fases: TareaObjetivo[]; abierta: boolean; animar: boolean;
    abrir: (fase: string, evento: MouseEvent | KeyboardEvent, evidencia?: boolean) => void;
  } = $props();
  const id = $props.id();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let expandida = $state<string | null>(null);
  let conPuntero = $state(false);
  let lista = $state<HTMLOListElement>(null!);
  const curso = $derived(fases.findIndex(f => f.estado === 'en_curso'));
  const avance = $derived(fases.length < 2 ? 0 : curso >= 0 ? curso / (fases.length - 1)
    : fases.every(f => ['verificada', 'descartada'].includes(f.estado)) ? 1
    : Math.max(0, fases.findIndex(f => !['verificada', 'descartada'].includes(f.estado)) - 1) / (fases.length - 1));
  $effect(() => { if (!abierta) expandida = null; });
  function alternar(fase: string, puntero: boolean) {
    conPuntero = puntero;
    expandida = expandida === fase ? null : fase;
  }
  function teclado(evento: KeyboardEvent, indice: number) {
    if (evento.altKey || evento.ctrlKey || evento.metaKey || evento.shiftKey) return;
    const direccion = evento.key === 'ArrowDown' ? 1 : evento.key === 'ArrowUp' ? -1 : 0;
    if (direccion) {
      evento.preventDefault();
      lista.querySelectorAll<HTMLButtonElement>('.resumen-fase')[Math.max(0, Math.min(fases.length - 1, indice + direccion))]?.focus();
    } else if (evento.key === ' ') {
      evento.preventDefault();
      abrir(fases[indice].id, evento);
    } else if (evento.key === 'Escape' && expandida) {
      evento.preventDefault();
      conPuntero = false;
      expandida = null;
      void tick().then(() => lista.querySelectorAll<HTMLButtonElement>('.resumen-fase')[indice]?.focus());
    }
  }
</script>

{#if fases.length}
  <ol class="fases-portada" role="list" bind:this={lista} aria-label="Fases de la tarea">
    {#each fases as fase, i (fase.id)}
      {@const [simbolo, etiqueta] = estadosFase[fase.estado]}
      {@const agentes = fase.agentes?.join(', ') || ''}
      {@const motivo = motivoFasePortada(fase)}
      {@const panel = `${id}-${fase.id}`}
      <li style:--fase={colorEstado(fase.estado)} data-fase={fase.estado} use:entradaFasePortada={{ abierta, animar, indice: i }}>
        {#if i < fases.length - 1}
          <span class="trayecto" aria-hidden="true"><span use:avancePortada={{ abierta, valor: Math.max(0, Math.min(1, avance * (fases.length - 1) - i)), animar }}></span></span>
        {/if}
        <div class="fila-fase" use:hoverFasePortada>
          <span class="superficie-fase" aria-hidden="true"></span>
          <button class="resumen-fase" aria-expanded={expandida === fase.id} aria-controls={panel}
            aria-label={`Fase ${i + 1}, ${etiqueta.toLowerCase()}${agentes ? `, ${agentes}` : ''}: ${fase.criterio || 'Sin consigna'}`}
            onkeydown={e => teclado(e, i)} onclick={e => alternar(fase.id, e.detail > 0)}>
            <span class="simbolo" aria-hidden="true" use:pulsoFasePortada={abierta && visible() && !movimientoReducido() && fase.estado === 'en_curso'}>{simbolo}</span>
            <span class="titulo" title={[fase.criterio, motivo].filter(Boolean).join(' · ')}>Fase {i + 1} · {tituloCortoFase(fase.criterio) || 'Sin consigna'}{#if motivo}<span class="motivo"> · {motivo}</span>{/if}</span>
            <PastillaEstado estado={fase.estado} texto={etiqueta} />
            <span class="agente" title={agentes}>{agentes}</span>
            <span class="duracion">{duracionFase(fase)}</span>
          </button>
          <button class="abrir-fase" title="Abrir en Fases" aria-label={`Abrir fase ${i + 1} en Fases`} onclick={e => abrir(fase.id, e)}>→</button>
        </div>
        {#if fase.estado === 'en_curso'}<span class="avance-fase" aria-hidden="true"><span use:barridoCarga={{ activo: abierta && visible() && !movimientoReducido(), segundos: 1.65, recorrido: 300 }}></span></span>{/if}
        <div id={panel} class="recorte-acordeon" inert={expandida !== fase.id}
          use:desplegarAcordeon={{ abierto: expandida === fase.id, animar: () => conPuntero, duracion: .2 }}>
          <div class="caja-acordeon"><div class="detalle-fase">
            <p>{resumenFasePortada(fase.criterio) || 'La consigna completa se consulta en Fases.'}{motivo ? ` ${motivo}` : ''}</p>
            {#if motivo}<button class="control-vista" onclick={e => abrir(fase.id, e, true)}>Ver evidencia</button>{/if}
          </div></div>
        </div>
      </li>
    {/each}
  </ol>
{:else}<p class="vacio-fases">Esta tarea todavía no tiene fases.</p>{/if}

<style>
  .fases-portada { margin:0; padding:0; list-style:none; display:grid; gap:4px; font-family:inherit; font-size:var(--f-sec); }
  li { position:relative; min-width:0; --fase:var(--txt3); }
  .fila-fase { position:relative; display:flex; align-items:center; border-radius:6px; min-height:32px; }
  .superficie-fase { position:absolute; inset:0; border-radius:6px; background:color-mix(in srgb,var(--linea) 30%,var(--fondo)); box-shadow:0 2px 5px color-mix(in srgb,var(--txt) 7%,transparent); opacity:0; pointer-events:none; }
  .resumen-fase { position:relative; display:grid; grid-template-columns:18px minmax(0,1fr) auto 90px 76px; align-items:center; gap:6px; text-align:left; flex:1; min-width:0; min-height:32px; padding:0 4px; border-radius:6px; }
  .resumen-fase:focus-visible, .abrir-fase:focus-visible { outline:2px solid var(--focus-line); outline-offset:1px; }
  .simbolo { color:var(--fase); text-align:center; background:var(--fondo); border-radius:50%; }
  .titulo, .agente, .motivo { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  [data-fase="en_curso"] .titulo { color:var(--fase); }
  .agente { color:var(--txt3); background:transparent; border:1px solid var(--linea2); border-radius:var(--r-capsula); padding-inline:5px; text-align:center; }
  .agente:empty { background:none; }
  .duracion { color:var(--txt3); text-align:right; font-variant-numeric:tabular-nums; }
  .abrir-fase { position:relative; width:26px; min-height:28px; border-radius:5px; opacity:0; color:var(--txt2); }
  .fila-fase:focus-within .abrir-fase { opacity:1 !important; }
  .trayecto { position:absolute; left:12px; top:20px; bottom:-16px; width:1px; background:var(--linea); pointer-events:none; }
  .trayecto > span, .avance-fase > span { display:block; width:100%; height:100%; background:var(--fase); transform-origin:top; }
  .avance-fase { display:block; margin-left:28px; height:2px; background:var(--linea); border-radius:2px; overflow:hidden; }
  .avance-fase > span { width:35%; transform-origin:center; opacity:.55; }
  .motivo { color:var(--txt3); }
  .detalle-fase { padding:5px 30px 8px 28px; color:var(--txt2); }
  .detalle-fase p { margin:0 0 5px; line-height:1.5; display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:3; line-clamp:3; overflow:hidden; }
  .detalle-fase button { min-height:26px; }
  .vacio-fases { color:var(--txt3); margin:6px 0; }
  @container proyecto (max-width:600px) { .resumen-fase { grid-template-columns:18px minmax(0,1fr) auto 64px 60px; gap:4px; } }
  @media (any-pointer:coarse) { .abrir-fase { opacity:1; } .resumen-fase,.abrir-fase { min-height:44px; } }
</style>
