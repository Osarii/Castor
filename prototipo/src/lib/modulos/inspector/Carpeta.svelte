<script lang="ts">
  import { onMount } from 'svelte';
  import Carpeta from './Carpeta.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import { arbol, type Entrada } from './servicio';
  let { repo, ruta = '', elegir, nivel = 0, rutaActiva, integrada = true }: {
    repo: string;
    ruta?: string;
    elegir: (ruta: string, aviso: string | null, puntero?: boolean) => void;
    nivel?: number;
    rutaActiva?: string; integrada?: boolean;
  } = $props();
  let entradas = $state<Entrada[]>([]);
  let abiertas = $state<string[]>([]);
  let cargando = $state(true), limitado = $state(false), error = $state('');
  async function cargar() {
    cargando = true; error = '';
    try { const lista = await arbol(repo, ruta); entradas = lista.entradas; limitado = lista.limitado; }
    catch (e) { error = String(e); }
    finally { cargando = false; }
  }
  onMount(() => { void cargar(); });
</script>

<ul class:integrada aria-label={ruta || 'Archivos del proyecto'}>
  {#if cargando}<li><CargaEscritorio mensaje="Leyendo carpeta…" /></li>{/if}
  {#if error}<li><p role="alert">{error}</p><button class={integrada ? 'control-vista' : 'reintentar'} onclick={cargar}>Reintentar</button></li>{/if}
  {#each entradas as entrada (entrada.ruta)}
    <li>
      {#if entrada.carpeta && !entrada.aviso && nivel < 16}
        {@const abierta = abiertas.includes(entrada.ruta)}
        <button class="archivo carpeta-btn" data-fila aria-expanded={abierta}
          onclick={() => abiertas = abierta ? abiertas.filter(r => r !== entrada.ruta) : [...abiertas, entrada.ruta]}>
          {#if integrada}<span aria-hidden="true">{abierta ? '▾' : '▸'}</span> {:else}<IndicadorDespliegue abierto={abierta} />{/if}
          <span class="nombre">{entrada.nombre}</span>
        </button>
        {#if abierta}<Carpeta {repo} ruta={entrada.ruta} {elegir} nivel={nivel + 1} {rutaActiva} {integrada} />{/if}
      {:else}
        <button class="archivo" data-fila aria-current={entrada.ruta === rutaActiva ? 'true' : undefined}
          title={entrada.aviso ?? entrada.ruta}
          onclick={e => elegir(entrada.ruta, entrada.aviso ?? (entrada.carpeta ? 'Límite de profundidad: 16 carpetas.' : null), e.detail > 0)}>
          <span class="nombre">{entrada.nombre}{entrada.carpeta ? '/' : ''}</span>
          {#if entrada.aviso}<small>Protegido</small>{/if}
        </button>
      {/if}
    </li>
  {/each}
  {#if limitado}<li class:aviso-limite={!integrada} role="status">Se muestran hasta 300 entradas por carpeta.</li>{/if}
  {#if !cargando && !entradas.length && !error}<li class:aviso-limite={!integrada}>Carpeta vacía</li>{/if}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; }
  ul :global(ul) { padding-left: 14px; border-left: 1px solid var(--linea); }
  li { min-width: 0; font-size: var(--f-sec); }
  .archivo {
    display: block;
    text-align: left;
    width: 100%;
    padding: 6px;
    min-height: 32px;
    color: var(--txt);
    overflow-wrap: anywhere;
    border-radius: var(--r-control);
  }
  .archivo:hover { background: var(--hover); }
  .archivo:focus-visible { outline: 2px solid var(--focus-line); outline-offset: -2px; }
  .archivo[aria-current='true'] { background: var(--sel); color: var(--pri-t); font-weight: 600; }
  p { overflow-wrap: anywhere; }
  small { margin-left: 8px; color: var(--txt2); }
  ul:not(.integrada) :global(ul) { margin-left: 9px; }
  ul:not(.integrada) > li { font-size: 13px; }
  ul:not(.integrada) > li > .archivo {
    display: flex;
    align-items: center;
    gap: 4px;
    text-align: left;
    width: 100%;
    padding: 5px 8px;
    min-height: 30px;
    border: 0;
    background: transparent;
    color: var(--txt2);
    overflow-wrap: anywhere;
    border-radius: 8px;
    font: 13px/1.35 var(--sans);
  }
  ul:not(.integrada) > li > .carpeta-btn { color: var(--txt); font-weight: 500; padding-left: 2px; }
  ul:not(.integrada) > li > .archivo:hover { background: var(--hoy-fila); color: var(--txt); }
  ul:not(.integrada) > li > .archivo:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  ul:not(.integrada) > li > .archivo[aria-current='true'] { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  ul:not(.integrada) > li > p { margin: 4px 8px; color: var(--hoy-rojo-texto); overflow-wrap: anywhere; font-size: 13px; }
  .reintentar { margin: 4px 8px; padding: 4px 10px; border: 0; border-radius: 12px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); }
  .aviso-limite { padding: 5px 8px; color: var(--txt3); font-size: 13px; }
  ul:not(.integrada) > li > .archivo > small { margin-left: auto; color: var(--txt3); font-size: 13px; }

  @media (pointer: coarse) {
    ul > li > .archivo { min-height: 44px; }
  }
</style>
