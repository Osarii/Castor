<script lang="ts">
  import { chats, usarNavegacion, type TareaVisible } from '$lib/estado';
  import { fechaRelativa } from '$lib/modulos/asistente/conversarPaginaModelo';
  import type { ObjetivoResumido } from '$lib/servicios/planVivo';
  import { desde } from '$lib/ui/movimiento';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import AccionObjetivoHoy from './AccionObjetivoHoy.svelte';
  import BotonAccionHoy from './BotonAccionHoy.svelte';
  import FiguraProyecto from './FiguraProyecto.svelte';
  import type { TarjetaProyectoHoy } from './hoySimpleModelo';
  import { accionPendiente, cuentaFases, estadoFila, filasVisibles, ladosProyecto } from './portadaHoyModelo';

  let { proyectos, total, resumidos, ahora, necesitan, alVerFase, alAccion }: {
    proyectos: readonly TarjetaProyectoHoy<TareaVisible>[];
    /** Todos los proyectos, incluido el de la portada. */
    total: number;
    resumidos: ReadonlyMap<string, ObjetivoResumido>;
    ahora: number;
    necesitan: number;
    alVerFase: (objetivo: string, evento: MouseEvent) => void;
    alAccion: (proyecto: TarjetaProyectoHoy<TareaVisible>, evento: MouseEvent) => void;
  } = $props();

  const nav = usarNavegacion();
  const filas = $derived(filasVisibles(proyectos));

  function entrar(lista: HTMLElement) {
    const entrada = desde([...lista.children] as HTMLElement[], { y: 8, opacidad: 0 }, { dur: .32, curva: 'power3.out', escalonar: { cada: .035 } });
    return { destroy: () => entrada.matar() };
  }
</script>

<section class="lista-hoy" aria-labelledby="titulo-proyectos">
  <header>
    <h3 id="titulo-proyectos">Proyectos</h3>
    {#if necesitan}<span>{necesitan === 1 ? '1 necesita de vos' : `${necesitan} necesitan de vos`}</span>{/if}
  </header>
  {#if filas.length}
    <ul use:entrar>
      {#each filas as p (p.proyecto.id)}
        {@const resumen = p.tarea && resumidos.get(p.tarea.id)}
        {@const estado = estadoFila(resumen, p)}
        {@const cuenta = resumen && cuentaFases(resumen)}
        {@const pendiente = resumen?.estado === 'atencion' ? accionPendiente(resumen) : undefined}
        {@const importacion = chats.contextos[p.proyecto.id]?.importacion}
        <li class:urge={resumen?.estado === 'atencion' && p.necesitaDeVos}>
          <button type="button" class="abrir" data-fila title={resumen?.aviso?.detalle ?? p.razon}
            onclick={() => nav.irProyecto(p.proyecto.id)}
            oncontextmenu={e => void menuEntidad(e, {
              tipo: 'proyecto', abrir: () => nav.irProyecto(p.proyecto.id), ruta: p.proyecto.repo, urlGithub: importacion?.url,
            })}>
            <FiguraProyecto lados={ladosProyecto(resumen?.fases ?? [])} tamano={42} />
            <span class="identidad">
              <strong>{p.proyecto.nombre}</strong>
              <small data-tono={estado.tono}>{estado.texto}{#if p.fecha && !estado.tono}{` · ${fechaRelativa(p.fecha, ahora)}`}{/if}</small>
            </span>
          </button>
          <div class="accion">
            {#if resumen?.estado === 'trabajando' && p.tarea}
              <button type="button" class="boton-fila" onclick={e => alVerFase(p.tarea!.id, e)}>Ver la fase</button>
            {:else if pendiente && p.tarea}
              <BotonAccionHoy objetivo={p.tarea.id} accion={pendiente} clase="boton-fila" />
            {:else if p.accion === 'Reanudar' && p.tarea}
              <AccionObjetivoHoy tarea={p.tarea} accion="Reanudar" />
            {:else}
              <button type="button" class="boton-fila" onclick={e => alAccion(p, e)}>{p.accion === 'Volver a auditar' ? 'Ir a la fase' : p.accion}</button>
            {/if}
          </div>
          <span class="cuenta" title={cuenta?.lectura} aria-label={cuenta?.lectura}>{cuenta?.total ? cuenta.texto : ''}</span>
        </li>
      {/each}
    </ul>
  {:else}
    <p>{total ? 'No hay otros proyectos.' : 'Tus proyectos van a aparecer acá.'}</p>
  {/if}
  {#if proyectos.length > filas.length}
    <button type="button" class="todos" onclick={() => nav.irSeccion('fases-proyecto')}>Ver los {total} proyectos</button>
  {/if}
</section>

<style>
  .lista-hoy { min-width:0; }
  header { display:flex; align-items:baseline; justify-content:space-between; gap:12px; margin-bottom:8px; }
  h3 { margin:0; color:var(--hoy-titulo); font-size:21px; font-weight:700; letter-spacing:-.015em; }
  header span { color:var(--txt2); font-size:14px; }
  ul { margin:0 -12px; padding:0; list-style:none; }
  li { display:grid; grid-template-columns:minmax(0, 1fr) auto 48px; align-items:center; gap:14px; min-height:58px; padding:0 12px 0 0; border-radius:12px; }
  li:hover, li:focus-within { background:var(--hoy-fila); }
  .abrir { display:flex; align-items:center; gap:16px; min-width:0; padding:8px 0 8px 12px; border-radius:12px; }
  .abrir:focus-visible, .boton-fila:focus-visible, .todos:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .identidad { display:grid; min-width:0; }
  .identidad :is(strong, small) { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  strong { color:var(--txt); font-size:17px; font-weight:600; line-height:1.3; }
  small { color:var(--txt2); font-size:14px; }
  small[data-tono='curso'] { color:var(--hoy-verde); }
  small[data-tono='atencion'] { color:var(--hoy-rojo-texto); }
  .accion { display:flex; flex-wrap:wrap; justify-content:flex-end; align-items:center; gap:6px; max-width:240px; opacity:0; }
  li:hover .accion, li:focus-within .accion, .urge .accion { opacity:1; }
  @media (hover: none) { .accion { opacity:1; } }
  /* Las reglas generales de los controles tienen más peso; acá mandan las de la lista. */
  .accion :global(button) { height:34px; min-height:34px; padding:0 15px; border:0; border-radius:17px; background:var(--hoy-suave) !important; color:var(--txt); font-size:14px; font-weight:600; white-space:nowrap; }
  .accion :global(button:hover:not(:disabled)) { background:var(--hoy-suave-hover) !important; }
  .accion :global(button:disabled) { opacity:.6; }
  .urge .accion :global(button) { background:var(--alerta-fondo) !important; color:var(--alerta-titulo); }
  .urge .accion :global(button:hover:not(:disabled)) { background:var(--alerta-suave) !important; }
  .cuenta { color:var(--txt2); font-size:17px; font-weight:600; text-align:end; font-variant-numeric:tabular-nums; }
  .todos { margin-top:10px; padding:6px 0; color:var(--txt2); font-size:14px; font-weight:600; }
  .todos:hover { color:var(--hoy-titulo); }
  p { margin:0; color:var(--txt2); font-size:14px; }
  @container (max-width: 520px) {
    li { grid-template-columns:minmax(0, 1fr) auto; }
    .cuenta { display:none; }
    .accion { opacity:1; }
    li:not(.urge) .accion { display:none; }
  }
</style>
