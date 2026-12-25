<script lang="ts">
  import Ronda from './Ronda.svelte';
  import { rondas } from './tableroModelo';
  import BotonAccionHoy from '$lib/modulos/hoy/BotonAccionHoy.svelte';
  import { accionPendiente, notaCuota, textoTrabajo } from '$lib/modulos/hoy/portadaHoyModelo';
  import type { ObjetivoResumido } from '$lib/servicios/planVivo';
  import { cambio } from '$lib/ui/movimiento';
  import FocoFases from './FocoFases.svelte';
  import { estadoTareaTablero, etiquetaFase, faseEnJuego, resumenAlDia, tituloFase, type FilaTablero } from './fasesModelo';

  let { filas, fila, nombre, resumen: lectura, entra = false, alAbrirProyecto, alAbrirTarea, alAbrirFase }: {
    filas: FilaTablero[];
    fila: FilaTablero;
    nombre: string;
    resumen?: ObjetivoResumido;
    /** Arma la figura al aparecer; al pasar de un proyecto a otro ya no hace falta. */
    entra?: boolean;
    alAbrirProyecto: () => void;
    alAbrirTarea: (evento: MouseEvent) => void;
    alAbrirFase: (id: string, fase: string, evento: MouseEvent) => void;
  } = $props();

  const fases = $derived(fila.tarea.objetivo.tareas);
  const total = $derived(fases.length);
  const estado = $derived(estadoTareaTablero(fila, lectura));
  const resumen = $derived(resumenAlDia(estado, lectura));
  const alerta = $derived(estado === 'atencion');
  const trabajando = $derived(estado === 'trabajando');
  const enJuego = $derived(faseEnJuego(fila.fases));
  const fase = $derived(enJuego === undefined ? undefined : fases[enJuego]);
  const pendiente = $derived(resumen && !trabajando ? accionPendiente(resumen) : undefined);
  const pausar = $derived(trabajando ? resumen?.acciones.find(a => a.accion === 'pausar') : undefined);
  const nota = $derived(pendiente && notaCuota(pendiente));
  const avance = $derived(`${fila.verificadas} de ${total} fases verificadas`);
  const faseAviso = $derived(resumen?.aviso?.fase || fase?.id);
  const planes = $derived(new Map(filas.map(f => [f.tarea.id, f])));
  const orden = $derived(rondas(filas.map(f => f.tarea)));
  let seleccion = $derived<string>(fila.tarea.id);
  const activa = $derived(seleccion && !orden.some(t => t.id === seleccion) ? fila.tarea.id : seleccion);
</script>

<FocoFases {fila} {estado} {entra} titulo="titulo-fases">
  {#if alerta}
    <p class="proyecto">{nombre}</p>
    <h2 id="titulo-fases" tabindex="-1">{resumen?.aviso?.titulo ?? (fase?.revision_manual && fase.estado === 'pendiente' ? 'Falta tu aprobación' : 'La fase se detuvo')}</h2>
    <p class="detalle seleccionable">{resumen?.aviso?.detalle ?? 'Quimera necesita tu decisión para seguir.'}</p>
    {#if enJuego !== undefined}<p class="dato">Fase {enJuego + 1} de {total}</p>{/if}
    <div class="acciones-fases">
      {#if pendiente}
        <BotonAccionHoy objetivo={fila.tarea.id} accion={pendiente} clase="boton-fases lleno" describe={nota ? 'nota-fases' : undefined} />
        <button type="button" class="boton-fases suave" onclick={e => faseAviso ? alAbrirFase(fila.tarea.id, faseAviso, e) : alAbrirTarea(e)}>Ver qué hizo</button>
      {:else}
        <button type="button" class="boton-fases lleno" onclick={e => faseAviso ? alAbrirFase(fila.tarea.id, faseAviso, e) : alAbrirTarea(e)}>Revisar la fase</button>
      {/if}
    </div>
  {:else}
    <h2 id="titulo-fases" tabindex="-1">{nombre}</h2>
    {#if trabajando}
      <p class="agente">{textoTrabajo({ agente: resumen?.agente })}{#if enJuego !== undefined}{" · fase "}{enJuego + 1} de {total}{/if}</p>
      <p class="detalle">{fase ? tituloFase(fase) : resumen?.ahora ?? ''}</p>
    {:else}
      <p class="detalle">
        {#if estado === 'terminado'}Terminado. {total === 1 ? 'Su fase quedó verificada.' : `Las ${total} fases quedaron verificadas.`}
        {:else if estado === 'cancelado'}Cancelado. {avance}.
        {:else if !total}Esta tarea todavía no tiene fases.
        {:else if estado === 'pausado'}En pausa. {fase ? `Sigue «${tituloFase(fase)}».` : ''}
        {:else}{resumen?.ahora ?? 'En espera'}. {fase ? `Sigue «${tituloFase(fase)}».` : ''}{/if}
      </p>
    {/if}
    <div class="acciones-fases">
      {#if trabajando}
        <button type="button" class="boton-fases lleno" onclick={e => fase ? alAbrirFase(fila.tarea.id, fase.id, e) : alAbrirTarea(e)}>Ver la fase</button>
        {#if pausar}<BotonAccionHoy objetivo={fila.tarea.id} accion={pausar} clase="boton-fases suave" />{/if}
      {:else if pendiente}
        <BotonAccionHoy objetivo={fila.tarea.id} accion={pendiente} clase="boton-fases lleno" describe={nota ? 'nota-fases' : undefined} />
        <button type="button" class="boton-fases suave" onclick={alAbrirTarea}>Ver las fases</button>
      {:else}
        <button type="button" class="boton-fases lleno" onclick={alAbrirProyecto}>Abrir proyecto</button>
        <button type="button" class="boton-fases suave" onclick={alAbrirTarea}>Ver las fases</button>
      {/if}
    </div>
  {/if}
  {#if nota}<p id="nota-fases" class="nota">{nota}</p>{/if}
</FocoFases>

{#if total || filas.length > 1}
  <section class="plan-fases" aria-labelledby="titulo-plan">
    <header>
      <h3 id="titulo-plan">Fases</h3>
      {#if trabajando || pendiente || alerta}<button type="button" onclick={alAbrirProyecto}>Abrir proyecto</button>{/if}
    </header>
    {#each orden as ronda (ronda.id)}
      {@const plan = planes.get(ronda.id)!}
      <Ronda tarea={ronda} multiple={filas.length > 1} abierta={activa === ronda.id} cambiar={() => seleccion = activa === ronda.id ? '' : ronda.id}>
        <ol>
          {#each ronda.objetivo.tareas as f, i (JSON.stringify([ronda.id, f.id]))}
            {@const tono = plan.fases[i]}
            {@const etiqueta = etiquetaFase(f.estado, tono)}
            <li>
              <button type="button" class="fase-plan" class:actual={ronda.id === fila.tarea.id && i === enJuego && (alerta || trabajando)} data-fase={tono} title={f.criterio || 'Sin criterio definido'}
                aria-label={`Fase ${i + 1}: ${tituloFase(f)}. ${etiqueta}. Abrir fase.`} onclick={e => alAbrirFase(ronda.id, f.id, e)}>
                <span class="marca" aria-hidden="true" use:cambio={{ valor: tono }}><i></i></span>
                <span class="titulo-fase">{tituloFase(f)}</span>
                <small>{etiqueta}</small>
              </button>
            </li>
          {/each}
        </ol>
      </Ronda>
    {/each}
  </section>
{/if}

<style>
  .plan-fases { padding:14px clamp(20px, 5cqi, 56px) 32px clamp(20px, 4.6cqi, 44px); }
  .plan-fases header { display:flex; align-items:baseline; justify-content:space-between; gap:12px; margin-bottom:6px; }
  h3 { margin:0; color:var(--hoy-titulo); font-size:23px; font-weight:700; }
  header button { color:var(--txt2); font-size:14px; font-weight:600; }
  header button:hover { color:var(--hoy-titulo); }
  header button:focus-visible, .fase-plan:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  ol { margin:0 -12px; padding:0; list-style:none; }
  li { position:relative; --marca:var(--figura-pendiente); }
  .fase-plan { display:grid; grid-template-columns:22px minmax(0, 1fr) auto; align-items:start; gap:16px; inline-size:100%; padding:10px 12px; border-radius:12px; color:var(--txt); font-size:16px; line-height:1.4; text-align:start; }
  .fase-plan:hover { background:var(--hoy-fila); }
  .marca { display:grid; place-items:center; block-size:1.4em; }
  .marca i { inline-size:13px; block-size:13px; border-radius:2.5px; background:var(--figura-pendiente); transform:rotate(45deg); }
  [data-fase='verificada'] .marca i { background:var(--figura-lista); }
  [data-fase='en_curso'] .marca i { background:var(--figura-curso); }
  [data-fase='atencion'] .marca i { background:var(--figura-atencion); }
  /* La línea une cada rombo con el siguiente y se llena hasta donde llegó el trabajo. */
  li:not(:last-child)::after { content:''; position:absolute; inset:34px auto -9px 22px; inline-size:2px; background:var(--figura-pendiente); pointer-events:none; }
  li:has([data-fase='verificada'])::after { background:var(--figura-lista); }
  .titulo-fase { overflow-wrap:anywhere; }
  .actual { color:var(--hoy-titulo); font-weight:600; }
  .fase-plan:is([data-fase='pendiente'], [data-fase='descartada']) { color:var(--txt2); }
  .fase-plan small { color:var(--txt2); font-size:14px; font-weight:500; line-height:1.6; white-space:nowrap; }
  .fase-plan[data-fase='en_curso'] small { color:var(--hoy-verde); }
  .fase-plan[data-fase='atencion'] small { color:var(--hoy-rojo-texto); }
</style>
