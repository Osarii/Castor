<script lang="ts">
  import type { PortadaHoy } from '$lib/servicios/planVivo';
  import { esMac } from '$lib/shell/escritorio.svelte';
  import { desde, revelarTexto } from '$lib/ui/movimiento';
  import CaminosHoy from './CaminosHoy.svelte';
  import BotonAccionHoy from './BotonAccionHoy.svelte';
  import FiguraProyecto from './FiguraProyecto.svelte';
  import { ilusionTrabajo } from './ilusionesModelo';
  import { accionPendiente, clavePortada, cuentaFases, ladosProyecto, ladosReposo, notaCuota, textoTrabajo } from './portadaHoyModelo';

  let { portada, nombre, alVerFase, alRevisar, alNuevo, alConversar, alMenu }: {
    portada: PortadaHoy;
    nombre: string;
    alVerFase: () => void;
    alRevisar: (evento: MouseEvent) => void;
    alNuevo: (evento: MouseEvent) => void;
    alConversar: () => void;
    alMenu: (evento: MouseEvent) => void;
  } = $props();

  const foco = $derived(portada.foco);
  const alerta = $derived(portada.estado === 'te_necesita');
  const trabajando = $derived(portada.estado === 'trabajando');
  const lados = $derived(foco ? ladosProyecto(foco.fases) : ladosReposo(portada.listos, portada.proyectos.length));
  const cuenta = $derived(foco && cuentaFases(foco));
  const fase = $derived(foco?.fase_actual === undefined ? undefined : foco.fases[foco.fase_actual]);
  const principal = $derived(foco && alerta ? accionPendiente(foco) : undefined);
  const pausar = $derived(trabajando ? foco?.acciones.find(a => a.accion === 'pausar') : undefined);
  // Sin «Pausar» pero con la fase todavía viva, el plan ya quedó en pausa.
  const pausado = $derived(trabajando && !pausar && !!foco?.acciones.length);
  const nota = $derived(principal && notaCuota(principal));
  const archivos = $derived(foco?.archivos_cambiados);

  let figura = $state<HTMLElement>(), texto = $state<HTMLElement>();

  function entrar(nodo: HTMLElement) {
    // El título sube por palabras y lo demás lo sigue. Los avances de la misma fase no repiten la entrada.
    const partes = [...nodo.children].filter((el): el is HTMLElement => el instanceof HTMLElement);
    const titulo = partes.find(el => el.id === 'titulo-portada');
    const texto = titulo && revelarTexto(titulo, { dur: .5, cada: .04 });
    const resto = desde(partes.filter(el => el !== titulo), { y: 14, opacidad: 0 }, { dur: .42, curva: 'power4.out', escalonar: { cada: .05 } });
    return { destroy() { texto?.revertir(); resto.matar(); } };
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (El menú contextual tiene sus acciones también como botones.) -->
<section id="hoy" class="portada" class:alerta aria-labelledby="titulo-portada" data-estado={portada.estado}
  oncontextmenu={foco ? alMenu : undefined}>
  {#key clavePortada(portada)}
    {#if alerta}<CaminosHoy {figura} {texto} lados={lados.length} />{/if}
    <div class="figura" bind:this={figura} role="img" aria-label={cuenta?.lectura ?? `${portada.listos} de ${portada.proyectos.length} proyectos terminados`}>
      <FiguraProyecto {lados} viva={trabajando || alerta} todas={alerta && !lados.includes('atencion')} entra presenta="hoy" ilusion={trabajando ? ilusionTrabajo() : undefined} />
      {#if !foco && portada.listos}
        <p class="numero" aria-hidden="true"><b>{portada.listos}</b><small>{portada.listos === 1 ? 'listo' : 'listos'}</small></p>
      {/if}
    </div>
    <div class="texto" bind:this={texto} use:entrar>
      {#if foco && alerta}
        <p class="proyecto">{nombre}</p>
        <h2 id="titulo-portada" tabindex="-1">{foco.aviso?.titulo ?? 'La fase se detuvo'}</h2>
        {#if foco.aviso}<p class="detalle seleccionable">{foco.aviso.detalle}</p>{/if}
        <p class="dato">
          {[cuenta?.lectura, archivos ? `${archivos} ${archivos === 1 ? 'archivo cambiado' : 'archivos cambiados'}` : ''].filter(Boolean).join(' · ')}
        </p>
        <div class="acciones">
          {#if principal}
            <BotonAccionHoy objetivo={foco.id} accion={principal} clase="boton-portada lleno" describe={nota ? 'nota-portada' : undefined} />
            <button type="button" class="boton-portada suave" onclick={alRevisar}>Ver qué hizo</button>
          {:else}
            <button type="button" class="boton-portada lleno" onclick={alRevisar}>Revisar la fase</button>
          {/if}
        </div>
        {#if nota}<p id="nota-portada" class="nota">{nota}</p>{/if}
      {:else if foco}
        <h2 id="titulo-portada" tabindex="-1">{nombre}</h2>
        <p class="agente">{textoTrabajo(foco)}{#if cuenta}{" · "}{cuenta.lectura.toLowerCase()}{/if}</p>
        <p class="detalle" title={foco.ahora}>
          {#if fase}<strong>{fase.titulo}</strong>{/if}
          {#if foco.ahora && foco.ahora !== fase?.titulo}<span>{foco.ahora}</span>{/if}
        </p>
        <div class="acciones">
          <button type="button" class="boton-portada lleno" onclick={alVerFase}>Ver la fase</button>
          {#if pausar}<BotonAccionHoy objetivo={foco.id} accion={pausar} clase="boton-portada suave" />{/if}
        </div>
        {#if pausado}<p class="nota">En pausa: esta fase termina y no empieza la siguiente.</p>{/if}
      {:else}
        <h2 id="titulo-portada" tabindex="-1">Nada te necesita</h2>
        <p class="detalle">{portada.reposo}</p>
        <div class="acciones">
          <button type="button" class="boton-portada lleno" title={esMac ? '⇧⌘N' : 'Ctrl+Mayús+N'}
            aria-keyshortcuts={esMac ? 'Meta+Shift+N' : 'Control+Shift+N'} onclick={alNuevo}>Nuevo proyecto</button>
          <button type="button" class="boton-portada suave" onclick={alConversar}>Conversar</button>
        </div>
      {/if}
    </div>
  {/key}
</section>

<style>
  .portada {
    position:relative;
    --lleno:var(--hoy-lleno); --lleno-hover:var(--hoy-lleno-hover); --sobre-lleno:var(--hoy-sobre-lleno);
    --suave:var(--hoy-suave); --suave-hover:var(--hoy-suave-hover); --sobre-suave:var(--txt);
    --titulo-portada:var(--hoy-titulo); --texto-portada:var(--txt2);
    display:grid; grid-template-columns:minmax(0, 480fr) minmax(0, 688fr); align-items:center; gap:clamp(20px, 3cqi, 40px);
    min-height:min(492px, 56vh); padding:20px clamp(24px, 5cqi, 64px) 20px clamp(20px, 3cqi, 40px);
    background:var(--hoy-fondo); color:var(--txt);
  }
  /* Los caminos necesitan lugar arriba, abajo y en el borde derecho, donde se arma la otra figura. */
  .alerta { padding-block:44px; }
  .alerta .proyecto { color:var(--hoy-rojo-texto); }
  @container (min-width: 640px) { .alerta .texto { padding-inline-end:clamp(48px, 8cqi, 100px); } }
  .figura { position:relative; justify-self:center; inline-size:min(100%, 440px, 50vh); }
  .numero { position:absolute; inset:0; margin:0; display:grid; place-content:center; text-align:center; pointer-events:none; color:var(--titulo-portada); }
  .numero b { font-size:clamp(44px, 10cqi, 118px); font-weight:700; line-height:.92; letter-spacing:-.04em; }
  .numero small { margin-top:8px; color:var(--txt3); font-size:clamp(14px, 1.8cqi, 21px); font-weight:500; }
  .texto { position:relative; min-width:0; }
  .proyecto { margin:0 0 8px; font-size:18px; font-weight:600; }
  h2 { margin:0; color:var(--titulo-portada); font-size:clamp(30px, 5.3cqi, 62px); font-weight:700; line-height:1.04; letter-spacing:-.035em; text-wrap:balance; overflow-wrap:anywhere; outline:none; }
  .agente { margin:14px 0 0; color:var(--hoy-verde); font-size:19px; font-weight:600; }
  .detalle { max-width:34em; margin:12px 0 0; color:var(--texto-portada); font-size:clamp(15px, 1.65cqi, 19px); line-height:1.42; overflow-wrap:anywhere; }
  .detalle strong { display:block; color:var(--titulo-portada); font-weight:600; }
  .detalle span { display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:3; line-clamp:3; overflow:hidden; }
  .dato { margin:16px 0 0; color:var(--titulo-portada); font-size:16px; font-weight:600; }
  .acciones { display:flex; flex-wrap:wrap; align-items:center; gap:10px; margin-top:clamp(18px, 2.6cqi, 30px); }
  .acciones :global(.boton-portada) { height:50px; padding:0 26px; border-radius:25px; font-size:17px; font-weight:650; white-space:nowrap; }
  .acciones :global(.boton-portada:focus-visible) { outline:2px solid var(--titulo-portada); outline-offset:3px; }
  .acciones :global(.boton-portada:disabled) { opacity:.6; }
  .acciones :global(.lleno) { background:var(--lleno); color:var(--sobre-lleno); }
  .acciones :global(.suave) { background:var(--suave); color:var(--sobre-suave); }
  .acciones :global(.lleno:hover:not(:disabled)) { background:var(--lleno-hover); }
  .acciones :global(.suave:hover:not(:disabled)) { background:var(--suave-hover); }
  .nota { margin:14px 0 0; color:var(--texto-portada); font-size:14px; }
</style>
