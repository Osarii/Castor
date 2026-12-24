<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import CaminosHoy from '$lib/modulos/hoy/CaminosHoy.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ilusionTrabajo } from '$lib/modulos/hoy/ilusionesModelo';
  import type { EstadoProyectoHoy } from '$lib/servicios/planVivo';
  import { desde, revelarTexto } from '$lib/ui/movimiento';
  import { faseEnJuego, ladosTarea, type FilaTablero } from './fasesModelo';

  let { fila, estado, entra = false, presenta, titulo, children }: {
    fila: Pick<FilaTablero, 'fases' | 'total' | 'verificadas'>;
    estado: EstadoProyectoHoy;
    /** Arma la figura al aparecer; al pasar de un proyecto a otro ya no hace falta. */
    entra?: boolean;
    /** Lo que se está abriendo: la primera vez, la figura llega desde otro ángulo. */
    presenta?: string;
    /** Id del título que escribe el contenido. */
    titulo: string;
    children: Snippet;
  } = $props();

  // Se lee una sola vez: un cambio de estado no vuelve a armar la figura.
  const armar = untrack(() => entra);
  let figura = $state<HTMLElement>();
  let texto = $state<HTMLElement>();
  const total = $derived(fila.total);
  const alerta = $derived(estado === 'atencion');
  const trabajando = $derived(estado === 'trabajando');
  const lados = $derived(ladosTarea(fila.fases));
  const enJuego = $derived(faseEnJuego(fila.fases));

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

<section class="foco-fases" aria-labelledby={titulo} data-estado={estado}>
  <CaminosHoy {figura} {texto} lados={lados.length} activo={alerta} />
  <div class="figura" bind:this={figura} role="img" aria-label={trabajando && enJuego !== undefined ? `Fase ${enJuego + 1} de ${total}` : `${fila.verificadas} de ${total} fases verificadas`}>
    <FiguraProyecto {lados} viva={trabajando || alerta} todas={alerta && !lados.includes('atencion')} entra={armar} {presenta} cambia ilusion={trabajando ? ilusionTrabajo() : undefined} />
    {#if total && !alerta && !trabajando}
      {#key estado}
        <p class="numero" aria-hidden="true" use:entrar>
          <b>{fila.verificadas}</b><small>{fila.verificadas === total ? fila.verificadas === 1 ? 'lista' : 'listas' : `de ${total}`}</small>
        </p>
      {/key}
    {/if}
  </div>
  <div class="texto" bind:this={texto}>
    {#key estado}<div use:entrar>{@render children()}</div>{/key}
  </div>
</section>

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
  .texto :global(.proyecto) { margin:0 0 6px; color:var(--hoy-rojo-texto); font-size:18px; font-weight:600; }
  .texto :global(h2) { margin:0; color:var(--hoy-titulo); font-size:clamp(34px, 6.6cqi, 66px); font-weight:700; line-height:1.04; letter-spacing:-.015em; text-wrap:balance; overflow-wrap:anywhere; outline:none; }
  .texto :global(.agente) { margin:10px 0 0; color:var(--hoy-verde); font-size:18px; font-weight:600; }
  .texto :global(.detalle) { max-width:34em; margin:10px 0 0; color:var(--txt2); font-size:clamp(15px, 2cqi, 18px); line-height:1.42; overflow-wrap:anywhere; }
  .texto :global(.dato) { margin:14px 0 0; color:var(--hoy-titulo); font-size:16px; font-weight:600; }
  .texto :global(.acciones-fases) { display:flex; flex-wrap:wrap; align-items:center; gap:10px; margin-top:clamp(16px, 2.8cqi, 26px); }
  .texto :global(.acciones-fases .boton-fases) { height:46px; padding:0 24px; border-radius:23px; font-size:16px; font-weight:650; white-space:nowrap; }
  .texto :global(.acciones-fases .boton-fases:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .texto :global(.acciones-fases .boton-fases:disabled) { opacity:.6; }
  .texto :global(.acciones-fases .lleno) { background:var(--hoy-lleno); color:var(--hoy-sobre-lleno); }
  .texto :global(.acciones-fases .lleno:hover:not(:disabled)) { background:var(--hoy-lleno-hover); }
  .texto :global(.acciones-fases .suave) { background:var(--hoy-suave); color:var(--txt); }
  .texto :global(.acciones-fases .suave:hover:not(:disabled)) { background:var(--hoy-suave-hover); }
  .texto :global(.nota) { margin:12px 0 0; color:var(--txt2); font-size:14px; }
  @container detalle (max-width: 639px) { .texto :global(.acciones-fases .boton-fases) { height:42px; padding:0 18px; font-size:15px; } }
  @container detalle (max-width: 460px) {
    .foco-fases { grid-template-columns:minmax(0, 1fr); padding-block:24px; }
    .figura { inline-size:150px; justify-self:start; }
    .foco-fases > :global(canvas) { display:none; }
  }
</style>
