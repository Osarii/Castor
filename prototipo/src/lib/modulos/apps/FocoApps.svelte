<script lang="ts">
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import CaminosHoy from '$lib/modulos/hoy/CaminosHoy.svelte';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import { ilusionTrabajo } from '$lib/modulos/hoy/ilusionesModelo';
  import { etiquetaAccionApp, estadoVisibleApp, tonoApp, type AccionPrincipalApp, type FilaApp } from './appsVistaModelo';

  let { app, accion, compacto, alEjecutar, alVerDetalle }: {
    app: FilaApp;
    accion: AccionPrincipalApp;
    compacto: boolean;
    alEjecutar: () => void;
    alVerDetalle: () => void;
  } = $props();

  let figuraNodo = $state<HTMLElement>();
  let texto = $state<HTMLElement>();
  const alerta = $derived(app.requiereDecision && !compacto);

  function ubicarTexto(nodo: HTMLElement) {
    texto = nodo.querySelector<HTMLElement>('.foco-pagina .texto') ?? undefined;
  }
</script>

<div class="foco-app" class:alerta data-tono={tonoApp[app.claveEstado]} use:ubicarTexto>
  {#if alerta}<CaminosHoy figura={figuraNodo} {texto} lados={app.lados.length} />{/if}
  <FocoPagina titulo={app.nombre}
    contexto={estadoVisibleApp(app)}
    detalle={app.faseVisibleTitulo}
    dato={app.faseVisibleDato}
    tamano={compacto ? 'compacto' : 'grande'}>
    {#snippet figura()}
      <div class="figura-app" bind:this={figuraNodo} role="img" aria-label={app.fasesResumen}>
        {#key app.id}<FiguraProyecto lados={app.lados} viva={!compacto && (app.claveEstado === 'trabajando' || alerta)}
          entra={!compacto} presenta={app.id} ilusion={!compacto && app.claveEstado === 'trabajando' ? ilusionTrabajo() : undefined} />{/key}
      </div>
    {/snippet}
    {#snippet acciones()}
      <BotonPagina tamano={compacto ? 'fila' : 'portada'} onclick={alEjecutar}>{etiquetaAccionApp(app, accion)}</BotonPagina>
      <BotonPagina tamano={compacto ? 'fila' : 'portada'} variante="discreto" onclick={alVerDetalle}>Detalles</BotonPagina>
    {/snippet}
  </FocoPagina>
</div>

<style>
  .foco-app { position:relative; }
  .foco-app :global(.foco-pagina:not(.compacto)) { min-height:min(430px,47vh); }
  .foco-app :global(.foco-pagina:not(.compacto) .figura) { inline-size:min(100%,400px,45vh); }
  .foco-app :global(.foco-pagina.compacto h1) { font-size:clamp(25px,3.6cqi,32px); }
  .foco-app :global(.contexto) { font-size:16px; }
  .foco-app[data-tono='trabaja'] :global(.contexto) { color:var(--hoy-verde); }
  .foco-app[data-tono='error'] :global(.contexto) { color:var(--hoy-rojo-texto); }
  .alerta { padding-block:24px; }
  .alerta :global(h1) { color:var(--hoy-rojo-texto); }
  .foco-app.alerta :global(.foco-pagina) { min-height:min(388px,44vh); }
  .foco-app.alerta :global(.foco-pagina .figura) { inline-size:min(100%,388px,40vh); }
  @container (min-width:640px) {
    .alerta :global(.foco-pagina .texto) { padding-inline-end:clamp(48px,8cqi,100px); }
  }
  @container (min-width:521px) and (max-width:680px) {
    .foco-app :global(.foco-pagina.con-figura:not(.compacto)) { grid-template-columns:minmax(0, 2fr) minmax(0, 3fr); }
    .foco-app :global(.foco-pagina.con-figura:not(.compacto) .figura) { inline-size:min(100%,240px); }
  }
  @container (max-width:520px) {
    .foco-app :global(.foco-pagina.con-figura:not(.compacto) .figura) { inline-size:min(65%,240px); }
    .alerta > :global(canvas) { display:none; }
  }
</style>
