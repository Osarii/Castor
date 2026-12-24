<script lang="ts">
  import {
    abrirTrabajo, avisos, conteoAvisosPendientes, irVistaTrabajos, resumenTrabajos, trabajoReciente, trabajos,
  } from '$lib/estado';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import type { TelefonoVinculado } from '$lib/servicios/iphone';
  import { etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import FiguraCamino from '$lib/modulos/ajustes/dibujo/FiguraCamino.svelte';
  import { seisLados } from '$lib/modulos/ajustes/dibujo/piezas';
  import { ultimaVez } from './iphoneModelo';

  let { enLinea, cargando, cargandoEquipos, errorMoviles, iphones, reintentar }: {
    enLinea: boolean; cargando: boolean; cargandoEquipos: boolean; errorMoviles: string; iphones: TelefonoVinculado[];
    reintentar: () => Promise<void>;
  } = $props();

  const cifras = $derived(resumenTrabajos());
  const pendientes = $derived(conteoAvisosPendientes());
  const reciente = $derived(trabajoReciente());
  const telefonos = $derived([
    ...iphones.map(t => ({ nombre: t.nombre, dice: ultimaVez(t.visto_en) })),
    ...authFde.dispositivosReales.map(t => ({ nombre: t.nombre, dice: 'Vinculado' })),
  ]);
  const buscando = $derived(!telefonos.length && cargandoEquipos);
  const falla = $derived(!enLinea || !!trabajos.error || !!errorMoviles);
  const titulo = $derived(pendientes ? pendientes === 1 ? 'Un aviso espera tu respuesta' : `${pendientes} avisos esperan tu respuesta`
    : buscando ? 'Buscando tu teléfono' : telefonos.length === 1 ? 'Tu teléfono está vinculado' : telefonos.length ? `${telefonos.length} teléfonos vinculados`
    : errorMoviles ? 'No se pudo leer tu teléfono' : 'Llevá Quimera en el teléfono');
</script>

{#snippet telefono(x: number, cy: number)}
  <g class="fono" class:vacio={!telefonos.length} transform="translate({x} {cy - 108})">
    <path class="canto" d="M22 0h106l18 12v192l-18 12H22z" /><path class="cara" d="M0 11L11 0h106l11 11v194l-11 11H11L0 205z" />
    <path class="raya" d="M46 14h36" />
    {#if telefonos.length}<polygon class="figura" class:rojo={pendientes > 0} points="96,92 80,64.3 48,64.3 32,92 48,119.7 80,119.7" /><path class="barra" d="M24 156h80" /><path class="barra corta" d="M24 176h48" />{/if}
  </g>
{/snippet}

{#snippet dibujo(ancho: number)}
  <FiguraCamino {ancho} lados={seisLados(telefonos.length ? 'lista' : 'pendiente', pendientes ? { 0: 'atencion', 1: 'atencion' } : {})} final={telefono}
    filas={telefonos.length ? telefonos.slice(0, 3).map(t => ({ titulo: t.nombre, dice: pendientes ? 'Aviso sin responder' : t.dice, tono: pendientes ? 'corte' as const : 'luz' as const })) : [{ titulo: 'Sin teléfono', dice: 'Todavía no hay vínculo', tono: 'quieto' }]} />
{/snippet}

<PantallaAjuste {titulo} {dibujo} encabezado="Teléfono" mal={pendientes > 0 || !enLinea} ocupado={cargando || cargandoEquipos}
  detalle={pendientes ? 'Podés responder acá o en el teléfono.' : telefonos.length ? 'Seguí tus trabajos y decidí desde cualquier lado.' : 'Escaneás un código y ves tus proyectos ahí.'}
  estado={!enLinea ? 'Sin conexión' : pendientes ? 'Te necesita' : telefonos.length ? 'Vinculado' : 'Sin vincular'}
  datos={trabajos.cargado ? [['Trabajos activos', String(cifras.activos)], ['Esperando', String(cifras.esperando)], ['Terminados', String(cifras.terminados)]] : []}>
  {#snippet acciones()}
    {#if pendientes}<button type="button" class="aj-b grande lleno" onclick={() => irVistaTrabajos('avisos')}>Responder</button>
    {:else if !telefonos.length && !buscando}<button type="button" class="aj-b grande lleno" onclick={() => irVistaTrabajos('vincular')}>Vincular teléfono</button>{/if}
  {/snippet}
  {#if falla}
    <LineaAjuste mal titulo={enLinea ? 'Hay datos sin actualizar' : 'Sin conexión con los trabajos'} detalle={trabajos.error || (enLinea ? errorMoviles : 'Podés ver lo que ya se cargó, pero no hacer cambios.')}>
      {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" disabled={cargando || cargandoEquipos} onclick={reintentar}>Reintentar</button>{/snippet}
    </LineaAjuste>
  {/if}
  <LineaAjuste titulo="Trabajo reciente" detalle={reciente ? [reciente.titulo, etiquetaEstadoTrabajo(reciente.estadoDb ?? reciente.estado), reciente.empresario.nombre].filter(Boolean).join(' · ') : cargando && !trabajos.cargado ? 'Leyendo tus trabajos…' : !trabajos.cargado ? 'Sin dato.' : 'Todavía no hay ninguno.'}>
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => reciente ? abrirTrabajo(reciente.id) : irVistaTrabajos('tablero')}>{reciente ? 'Abrir trabajo' : 'Ver trabajos'}</button>{/snippet}
    {#if reciente?.ultimoEvento}<p class="aj-aviso">{reciente.ultimoEvento}</p>{/if}
  </LineaAjuste>
  <LineaAjuste titulo="Últimos avisos" mal={!!avisos.error} detalle={avisos.error ? `No se pudieron actualizar. ${avisos.error}` : avisos.lista.length ? undefined : cargando && !avisos.cargado ? 'Leyendo tus avisos…' : 'Todavía no hay ninguno.'}>
    {#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={() => irVistaTrabajos('avisos')}>Ver avisos</button>{/snippet}
    {#if avisos.lista.length}
      <ul>{#each avisos.lista.slice(0, 5) as a (a.id)}<li><span><b>{a.titulo}</b>{a.detalle}</span><small class:rojo={!a.resuelto}>{a.resuelto ? 'Resuelto' : 'Pendiente'} · {a.cuando}</small></li>{/each}</ul>
    {/if}
  </LineaAjuste>
</PantallaAjuste>

<style>
  .canto { fill:var(--aj-pieza-costado); } .cara { fill:var(--aj-pieza); }
  .raya { stroke:var(--aj-hilo); stroke-width:4; }
  .vacio .cara, .vacio .canto { fill:none; stroke:var(--aj-hilo); stroke-width:1.2; }
  .figura { fill:none; stroke:var(--figura-lista); stroke-width:11; } .figura.rojo { stroke:var(--figura-atencion); }
  .barra { stroke:var(--figura-lista); stroke-width:8; } .corta { stroke:var(--aj-hilo); }
  ul { display:grid; gap:8px; margin:8px 0 4px; padding:0; list-style:none; }
  li { display:flex; flex-wrap:wrap; justify-content:space-between; gap:2px 20px; font-size:14px; color:var(--txt2); }
  li span { flex:1 1 260px; min-width:0; overflow-wrap:anywhere; } li b { margin-inline-end:8px; font-weight:600; color:var(--txt); }
  small { font-size:14px; } .rojo { color:var(--hoy-rojo-texto); }
</style>
