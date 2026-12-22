<script lang="ts">
  import { untrack } from 'svelte';
  import BotonAccionHoy from '$lib/modulos/hoy/BotonAccionHoy.svelte';
  import CaminosHoy from '$lib/modulos/hoy/CaminosHoy.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { accionPendiente, notaCuota, textoTrabajo } from '$lib/modulos/hoy/portadaHoyModelo';
    import type { ObjetivoResumido } from '$lib/servicios/planVivo';
  import { cambio, desde, revelarTexto } from '$lib/ui/movimiento';
  import { estadoTareaTablero, etiquetaFase, faseEnJuego, ladosTarea, resumenAlDia, tituloFase, type FilaTablero } from './fasesModelo';

  let { fila, nombre, resumen: lectura, entra = false, alAbrirProyecto, alAbrirTarea, alAbrirFase }: {
    fila: FilaTablero;
    nombre: string;
    resumen?: ObjetivoResumido;
    /** Arma la figura al aparecer; al pasar de un proyecto a otro ya no hace falta. */
    entra?: boolean;
    alAbrirProyecto: () => void;
    alAbrirTarea: (evento: MouseEvent) => void;
    alAbrirFase: (fase: string, evento: MouseEvent) => void;
  } = $props();

  // Se lee una sola vez: un cambio de estado no vuelve a armar la figura.
  const armar = untrack(() => entra);
  let figura = $state<HTMLElement>();
  let texto = $state<HTMLElement>();
  const fases = $derived(fila.tarea.objetivo.tareas);
  const total = $derived(fases.length);
  const estado = $derived(estadoTareaTablero(fila, lectura));
  const resumen = $derived(resumenAlDia(estado, lectura));
  const alerta = $derived(estado === 'atencion');
  const trabajando = $derived(estado === 'trabajando');
  const lados = $derived(ladosTarea(fila.fases));
  const enJuego = $derived(faseEnJuego(fila.fases));
  const fase = $derived(enJuego === undefined ? undefined : fases[enJuego]);
  const pendiente = $derived(resumen && !trabajando ? accionPendiente(resumen) : undefined);
  const pausar = $derived(trabajando ? resumen?.acciones.find(a => a.accion === 'pausar') : undefined);
  const nota = $derived(pendiente && notaCuota(pendiente));
  const avance = $derived(`${fila.verificadas} de ${total} fases verificadas`);
  const faseAviso = $derived(resumen?.aviso?.fase || fase?.id);

  // Si la acción que se pulsó desaparece con el cambio de estado, el foco pasa al título nuevo.
  let dentro = false;
  $effect.pre(() => { void estado; dentro = !!texto?.contains(document.activeElement); });
  $effect(() => { void estado; if (dentro) texto?.querySelector<HTMLElement>('h2')?.focus({ preventScroll: true }); });

  let montado = false;
  $effect(() => { montado = true; });
  function entrar(nodo: HTMLElement) {
    // Al cambiar de estado, el texto espera a que los caminos empiecen a recogerse.
    const retraso = montado ? .22 : 0;
    const partes = [...nodo.children].filter((el): el is HTMLElement => el instanceof HTMLElement);
    const titulo = partes.find(el => el.tagName === 'H2');
    const frase = titulo && revelarTexto(titulo, { dur: .5, cada: .04, retraso });
    const resto = desde(partes.filter(el => el !== titulo), { y: 14, opacidad: 0 }, { dur: .42, curva: 'power4.out', retraso, escalonar: { cada: .05 } });
    return { destroy() { frase?.revertir(); resto.matar(); } };
  }
</script>

<section class="foco-fases" aria-labelledby="titulo-fases" data-estado={estado}>
  <CaminosHoy {figura} {texto} lados={lados.length} activo={alerta} />
  <div class="figura" bind:this={figura} role="img" aria-label={trabajando && enJuego !== undefined ? `Fase ${enJuego + 1} de ${total}` : avance}>
    <FiguraProyecto {lados} viva={trabajando || alerta} todas={alerta && !lados.includes('atencion')} entra={armar} cambia />
    {#if total && !alerta}
      {#key estado}
        <p class="numero" aria-hidden="true" use:entrar>
          {#if trabajando && enJuego !== undefined}<b>{enJuego + 1}</b><small>de {total}</small>
          {:else}<b>{fila.verificadas}</b><small>{fila.verificadas === total ? fila.verificadas === 1 ? 'lista' : 'listas' : `de ${total}`}</small>{/if}
        </p>
      {/key}
    {/if}
  </div>
  <div class="texto" bind:this={texto}>
    {#key estado}
      <div use:entrar>
        {#if alerta}
          <p class="proyecto">{nombre}</p>
          <h2 id="titulo-fases" tabindex="-1">{resumen?.aviso?.titulo ?? (fase?.revision_manual && fase.estado === 'pendiente' ? 'Falta tu aprobación' : 'La fase se detuvo')}</h2>
          <p class="detalle seleccionable">{resumen?.aviso?.detalle ?? 'Quimera necesita tu decisión para seguir.'}</p>
          {#if enJuego !== undefined}<p class="dato">Fase {enJuego + 1} de {total}</p>{/if}
          <div class="acciones-fases">
            {#if pendiente}
              <BotonAccionHoy objetivo={fila.tarea.id} accion={pendiente} clase="boton-fases lleno" describe={nota ? 'nota-fases' : undefined} />
              <button type="button" class="boton-fases suave" onclick={e => faseAviso ? alAbrirFase(faseAviso, e) : alAbrirTarea(e)}>Ver qué hizo</button>
            {:else}
              <button type="button" class="boton-fases lleno" onclick={e => faseAviso ? alAbrirFase(faseAviso, e) : alAbrirTarea(e)}>Revisar la fase</button>
            {/if}
          </div>
        {:else}
          <h2 id="titulo-fases" tabindex="-1">{nombre}</h2>
          {#if trabajando}
            <p class="agente">{textoTrabajo({ agente: resumen?.agente })}</p>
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
              <button type="button" class="boton-fases lleno" onclick={e => fase ? alAbrirFase(fase.id, e) : alAbrirTarea(e)}>Ver la fase</button>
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
      </div>
    {/key}
  </div>
</section>

{#if total}
  <section class="plan-fases" aria-labelledby="titulo-plan">
    <header>
      <h3 id="titulo-plan">Fases</h3>
      {#if trabajando || pendiente || alerta}<button type="button" onclick={alAbrirProyecto}>Abrir proyecto</button>{/if}
    </header>
    <ol>
      {#each fases as f, i (f.id)}
        {@const tono = fila.fases[i]}
        {@const etiqueta = etiquetaFase(f.estado, tono)}
        <li>
          <button type="button" class="fase-plan" class:actual={i === enJuego && (alerta || trabajando)} data-fase={tono} title={f.criterio || 'Sin criterio definido'}
            aria-label={`Fase ${i + 1}: ${tituloFase(f)}. ${etiqueta}. Abrir fase.`} onclick={e => alAbrirFase(f.id, e)}>
            <span class="marca" aria-hidden="true" use:cambio={{ valor: tono }}><i></i></span>
            <span class="titulo-fase">{tituloFase(f)}</span>
            <small>{etiqueta}</small>
          </button>
        </li>
      {/each}
    </ol>
  </section>
{/if}

<style>
  .foco-fases {
    position:relative; display:grid; grid-template-columns:minmax(0, 270fr) minmax(0, 440fr); align-items:center; gap:clamp(22px, 4.4cqi, 48px);
    min-height:clamp(260px, 47vh, 400px); padding:44px clamp(20px, 5cqi, 56px) 44px clamp(20px, 4.6cqi, 44px); color:var(--txt);
  }
  .figura { position:relative; justify-self:center; inline-size:min(100%, 340px, 38vh); }
  .numero { position:absolute; inset:0; margin:0; display:grid; place-content:center; text-align:center; pointer-events:none; color:var(--hoy-titulo); font-family:var(--titulo); }
  .numero b { font-size:clamp(50px, 11cqi, 104px); font-weight:700; line-height:.92; letter-spacing:-.02em; }
  .numero small { margin-top:4px; color:var(--txt2); font-size:clamp(14px, 2.2cqi, 20px); font-weight:600; }
  .texto { position:relative; min-width:0; }
  @container detalle (min-width: 640px) { .texto { padding-inline-end:clamp(40px, 7cqi, 90px); } }
  .proyecto { margin:0 0 6px; color:var(--hoy-rojo-texto); font-size:18px; font-weight:600; }
  h2 { margin:0; color:var(--hoy-titulo); font-size:clamp(34px, 6.6cqi, 66px); font-weight:700; line-height:1.04; letter-spacing:-.015em; text-wrap:balance; overflow-wrap:anywhere; outline:none; }
  .agente { margin:10px 0 0; color:var(--hoy-verde); font-size:18px; font-weight:600; }
  .detalle { max-width:34em; margin:10px 0 0; color:var(--txt2); font-size:clamp(15px, 2cqi, 18px); line-height:1.42; overflow-wrap:anywhere; }
  .dato { margin:14px 0 0; color:var(--hoy-titulo); font-size:16px; font-weight:600; }
  .acciones-fases { display:flex; flex-wrap:wrap; align-items:center; gap:10px; margin-top:clamp(16px, 2.8cqi, 26px); }
  .acciones-fases :global(.boton-fases) { height:46px; padding:0 24px; border-radius:23px; font-size:16px; font-weight:650; white-space:nowrap; }
  .acciones-fases :global(.boton-fases:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .acciones-fases :global(.boton-fases:disabled) { opacity:.6; }
  .acciones-fases :global(.lleno) { background:var(--hoy-lleno); color:var(--hoy-sobre-lleno); }
  .acciones-fases :global(.lleno:hover:not(:disabled)) { background:var(--hoy-lleno-hover); }
  .acciones-fases :global(.suave) { background:var(--hoy-suave); color:var(--txt); }
  .acciones-fases :global(.suave:hover:not(:disabled)) { background:var(--hoy-suave-hover); }
  .nota { margin:12px 0 0; color:var(--txt2); font-size:14px; }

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
  @container detalle (max-width: 639px) { .acciones-fases :global(.boton-fases) { height:42px; padding:0 18px; font-size:15px; } }
  @container detalle (max-width: 460px) {
    .foco-fases { grid-template-columns:minmax(0, 1fr); padding-block:24px; }
    .figura { inline-size:150px; justify-self:start; }
    .foco-fases > :global(canvas) { display:none; }
  }
</style>
