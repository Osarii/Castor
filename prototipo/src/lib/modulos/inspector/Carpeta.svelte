<script lang="ts">
  import { onMount } from 'svelte';
  import Carpeta from './Carpeta.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { arbol, type Entrada } from './servicio';
  let { repo, ruta = '', elegir, nivel = 0, rutaActiva }: {
    repo: string;
    ruta?: string;
    elegir: (ruta: string, aviso: string | null, puntero?: boolean) => void;
    nivel?: number;
    rutaActiva?: string;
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
<ul aria-label={ruta || 'Archivos del proyecto'}>
  {#if cargando}<li><CargaEscritorio mensaje="Leyendo carpeta…" /></li>{/if}
  {#if error}<li><p role="alert">{error}</p><button class="control-vista" onclick={cargar}>Reintentar</button></li>{/if}
  {#each entradas as entrada (entrada.ruta)}
    <li>
      {#if entrada.carpeta && !entrada.aviso && nivel < 16}
        <button class="archivo" data-fila aria-expanded={abiertas.includes(entrada.ruta)} onclick={() => abiertas = abiertas.includes(entrada.ruta) ? abiertas.filter(r => r !== entrada.ruta) : [...abiertas, entrada.ruta]}><span aria-hidden="true">{abiertas.includes(entrada.ruta) ? '▾' : '▸'}</span> <span class="nombre">{entrada.nombre}</span></button>
        {#if abiertas.includes(entrada.ruta)}<Carpeta {repo} ruta={entrada.ruta} {elegir} nivel={nivel + 1} {rutaActiva} />{/if}
      {:else}
        <button class="archivo" data-fila aria-current={entrada.ruta === rutaActiva ? 'true' : undefined} title={entrada.aviso ?? entrada.ruta} onclick={e => elegir(entrada.ruta, entrada.aviso ?? (entrada.carpeta ? 'Límite de profundidad: 16 carpetas.' : null), e.detail > 0)}><span class="nombre">{entrada.nombre}{entrada.carpeta ? '/' : ''}</span>{#if entrada.aviso}<small>Protegido</small>{/if}</button>
      {/if}
    </li>
  {/each}
  {#if limitado}<li role="status">Se muestran hasta 300 entradas por carpeta.</li>{/if}
  {#if !cargando && !entradas.length && !error}<li>Carpeta vacía</li>{/if}
</ul>
<style>
  ul{list-style:none;margin:0;padding:0}ul :global(ul){padding-left:14px;border-left:1px solid var(--linea)}li{min-width:0;font-size:var(--f-sec)}.archivo{display:block;text-align:left;width:100%;padding:6px;min-height:32px;color:var(--txt);overflow-wrap:anywhere;border-radius:var(--r-control)}.archivo:hover{background:var(--hover)}.archivo:focus-visible{outline:2px solid var(--focus-line);outline-offset:-2px}p{overflow-wrap:anywhere}small{margin-left:8px;color:var(--txt2)}
  .archivo[aria-current="true"]{background:var(--sel);color:var(--pri-t);font-weight:600}
  @media(pointer:coarse){.archivo{min-height:44px}}
</style>
