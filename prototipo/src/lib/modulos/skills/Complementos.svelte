<script lang="ts">
  import { tick } from 'svelte';
  import { nav, proyectos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import HerramientasDesarrollo from '$lib/modulos/integraciones/HerramientasDesarrollo.svelte';
  import ServiciosIngenieria from '$lib/modulos/integraciones/ServiciosIngenieria.svelte';
  import IntegracionesPanel, { type FilaComplemento } from '$lib/modulos/integraciones/IntegracionesPanel.svelte';

  const repoActivo = $derived(proyectos.lista.find(p => p.id === nav.proyecto)?.repo ?? '');
  const idPanel = $props.id();
  let elegido = $state('');
  let anterior = $state('');
  let panel = $state<HTMLElement>();
  let tituloPanel = $state<HTMLHeadingElement>();
  let lista = $state<HTMLElement>();

  async function abrir(fila: FilaComplemento) {
    if (elegido === fila.id) { cerrar(); return; }
    elegido = fila.id;
    anterior = fila.id;
    await tick();
    if (elegido !== fila.id) return;
    tituloPanel?.focus({ preventScroll: true });
    if (panel) panel.scrollTop = 0;
    fila.alAbrir?.();
  }

  function cerrar() {
    const fila = lista?.querySelector<HTMLButtonElement>(`[data-complemento="${elegido}"] button[data-fila]`);
    elegido = '';
    fila?.focus({ preventScroll: true });
  }

  function tecla(evento: KeyboardEvent) {
    if (evento.key === 'Escape' && !evento.defaultPrevented && elegido) {
      evento.preventDefault();
      cerrar();
    }
  }

  function atajos(nodo: HTMLElement) {
    nodo.addEventListener('keydown', tecla);
    return { destroy: () => nodo.removeEventListener('keydown', tecla) };
  }

  // FilaPagina ofrece un solo botón. El texto de la acción va dentro de ese mismo control.
  function indicarFila(nodo: HTMLElement, activa: boolean) {
    const boton = nodo.querySelector('button[data-fila]');
    function actualizar(abierta: boolean) {
      boton?.setAttribute('aria-expanded', String(abierta));
      boton?.setAttribute('aria-controls', idPanel);
    }
    actualizar(activa);
    return { update: actualizar };
  }
</script>

{#snippet filas(items: FilaComplemento[])}
  <ul>
    {#each items as fila (fila.id)}
      {@const abierta = elegido === fila.id}
      <li data-complemento={fila.id} class:abierta use:indicarFila={abierta}>
        <FilaPagina nombre={fila.nombre} estado={fila.estado} tono={fila.atencion ? 'atencion' : fila.conectado ? 'listo' : 'pendiente'}
          lectura={`${fila.nombre} · ${fila.estado} · ${abierta ? 'Cerrar' : fila.accion}`}
          disabled={fila.bloqueada} onclick={() => abrir(fila)}>
          {#snippet marca()}<Icono nombre={fila.icono} tamano={24} />{/snippet}
          {#snippet acciones()}
            <span aria-hidden="true" class="despliegue">{abierta ? 'Cerrar' : fila.accion}<IndicadorDespliegue abierto={abierta} /></span>
          {/snippet}
        </FilaPagina>
      </li>
    {/each}
  </ul>
{/snippet}

<div class="complementos">
  <HerramientasDesarrollo repo={repoActivo}>
    {#snippet contenido(herramientas)}
      <ServiciosIngenieria>
        {#snippet contenido(ingenieria)}
          <IntegracionesPanel>
            {#snippet contenido(integraciones)}
              {@const servicios = [...integraciones.filas, ...ingenieria.filas]}
              {@const conectados = servicios.filter(fila => fila.conectado)}
              {@const pendientes = servicios.filter(fila => !fila.conectado)}
              {@const grupos = [integraciones, ingenieria, herramientas]}
              {@const grupoDetalle = grupos.find(grupo => grupo.filas.some(fila => fila.id === anterior))}
              {@const detalle = grupoDetalle?.filas.find(fila => fila.id === anterior)}
              <div class="taller" class:con-detalle={!!elegido} use:atajos>
                <PaginaQuimera etiqueta="Servicios y herramientas">
                  <div class="cabecera">
                    <FocoPagina titulo="Complementos" tamano="compacto" />
                    <BotonPagina tamano="fila" variante="discreto" ocupado={grupos.some(grupo => grupo.actualizando)}
                      onclick={() => grupos.forEach(grupo => grupo.actualizar())}>Actualizar estado</BotonPagina>
                  </div>
                  <div class="avisos">{#each grupos as grupo}{@render grupo.avisos()}{/each}</div>
                  <nav class="lista-complementos" aria-label="Lista de complementos" bind:this={lista} use:navegarFilas>
                    <SeccionPagina titulo="Conectados">
                      {#if conectados.length}
                        {@render filas(conectados)}
                      {:else}
                        <p class="sin-conexiones">Todavía no hay conexiones confirmadas.</p>
                      {/if}
                    </SeccionPagina>
                    {#if pendientes.length}
                      <SeccionPagina titulo="Por conectar">{@render filas(pendientes)}</SeccionPagina>
                    {/if}
                    <SeccionPagina titulo="Herramientas del proyecto">{@render filas(herramientas.filas)}</SeccionPagina>
                  </nav>
                </PaginaQuimera>
                <div class="espacio-detalle" class:ocupado={!!elegido}>
                  <aside id={idPanel} class="detalle-complemento" hidden={!elegido} bind:this={panel} aria-label={detalle?.nombre}>
                    {#if grupoDetalle && detalle}
                      <header>
                        <h2 bind:this={tituloPanel} tabindex="-1">{detalle.nombre}</h2>
                        <BotonPagina tamano="fila" variante="discreto" aria-label={`Cerrar ${detalle.nombre}`} onclick={cerrar}>
                          <Icono nombre="cerrar" tamano={18} />
                        </BotonPagina>
                      </header>
                      <div class="contenido-detalle">{@render grupoDetalle.detalle(detalle.id)}</div>
                    {/if}
                  </aside>
                </div>
              </div>
            {/snippet}
          </IntegracionesPanel>
        {/snippet}
      </ServiciosIngenieria>
    {/snippet}
  </HerramientasDesarrollo>
</div>

<style>
  .complementos { height:100%; min-height:0; min-width:0; background:var(--hoy-fondo); color:var(--txt); font:14px/1.45 var(--sans); container:complementos / inline-size; }
  .taller { position:relative; display:grid; grid-template-columns:minmax(0,1fr); height:100%; }
  .taller.con-detalle { grid-template-columns:minmax(0,1fr) minmax(290px, 40%); }
  .taller > :global(.pagina-quimera) { scrollbar-gutter:stable; scrollbar-width:thin; scrollbar-color:var(--hoy-suave-hover) transparent; }
  .taller :global(.pagina-quimera > .ancho > .contenido) { gap:12px; }
  .cabecera { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:0 8px; }
  .cabecera :global(.foco-pagina) { padding-block:0; }
  .cabecera :global(.foco-pagina h1) { font-size:clamp(32px,3.6vw,46px); }
  .avisos { display:grid; gap:6px; }
  .avisos:empty { display:none; }
  .lista-complementos { display:grid; gap:18px; }
  ul { display:grid; gap:2px; list-style:none; padding:0; margin:0; }
  li { position:relative; }
  li.abierta :global(.fila-pagina) { background:var(--hoy-fila); }
  li :global(.fila-pagina) { display:grid; grid-template-columns:minmax(0,1fr) 84px; gap:6px; min-height:40px; margin-inline:-8px; padding-inline-end:8px; }
  li :global(.fila-pagina .abrir) { gap:8px; padding:6px 0 6px 8px; }
  li :global(.identidad) { flex:1; grid-template-columns:minmax(0,1fr) minmax(0,1.35fr); align-items:baseline; gap:6px 14px; }
  li :global(.fila-pagina .abrir)::after { content:""; position:absolute; inset:0 -8px; border-radius:12px; }
  li :global(.fila-pagina .marca) { width:32px; color:var(--txt2); }
  li :global(.fila-pagina .acciones) { opacity:1; pointer-events:none; }
  .despliegue { display:flex; gap:3px; align-items:center; color:var(--txt2); font-size:13px; }
  .sin-conexiones { margin:0; color:var(--txt2); }
  .espacio-detalle { display:none; min-width:0; min-height:0; }
  .espacio-detalle.ocupado { display:block; }
  .detalle-complemento { box-sizing:border-box; height:100%; overflow:auto; scrollbar-gutter:stable; scrollbar-width:thin; scrollbar-color:var(--hoy-suave-hover) transparent; padding:26px clamp(16px,2.5cqi,36px) 30px; background:var(--hoy-fila); }
  .detalle-complemento header { display:flex; justify-content:space-between; align-items:start; gap:8px; margin-bottom:16px; }
  .detalle-complemento h2 { margin:0; color:var(--hoy-titulo); font:700 30px/1.1 var(--titulo); overflow-wrap:anywhere; }
  .contenido-detalle { display:grid; justify-items:start; gap:14px; overflow-wrap:anywhere; }
  .contenido-detalle > :global(section) { width:100%; }
  @container complementos (max-width:720px) {
    li :global(.identidad) { grid-template-columns:minmax(0,1fr); gap:0; }
  }
  @container complementos (max-width:590px) {
    .taller.con-detalle { grid-template-columns:minmax(0,1fr); }
    .espacio-detalle { display:none; }
    .espacio-detalle.ocupado { position:absolute; display:block; z-index:2; inset:0 0 0 auto; width:min(100%,390px); }
  }
</style>
