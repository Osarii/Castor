<script lang="ts">
  import { command, type Capture } from '$lib/modulos/design/service';
  import { servidoresVista } from '$lib/modulos/design/servidoresVista.svelte';
  import { leerFase } from '$lib/servicios/objetivos';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FiguraProyecto from '../hoy/FiguraProyecto.svelte';
  import type { TonoLado } from '../hoy/portadaHoyModelo';
  import { activarDesdeTexto } from '$lib/ui/tarjetaAccion';
  import Icono from '$lib/ui/Icono.svelte';
  import AccionAbrirWeb from '../proyecto/cierre/AccionAbrirWeb.svelte';
  import { leerCaptura, leerCierre } from '../proyecto/cierre/servicio';
  import type { CierreProyecto } from '../proyecto/cierre/recorridoModelo';
  import { capturaMasReciente, direccionLocal, estadoServidor, textoServidor } from './proyectosNavegadorModelo';

  let { id, nombre, carpeta, objetivo, mision, prueba, visible, lados, abrirDiseno, abrirNavegador, abrirWeb }: {
    id: string; nombre: string; carpeta?: string; objetivo?: string; mision?: string; prueba?: string; visible: boolean; lados?: TonoLado[];
    abrirDiseno: () => void; abrirNavegador: (url: string) => Promise<void>; abrirWeb: (url: string) => void;
  } = $props();
  let tarjeta = $state<HTMLElement>();
  let aLaVista = $state(false);
  let captura = $state.raw<Capture>();
  let capturaCierre = $state<string>();
  let falloImagen = $state(false);
  let cierre = $state.raw<CierreProyecto | null>(null);
  let proceso = $state<boolean>();
  let responde = $state<boolean>();
  let estuvoActivo = $state(false);
  let esperando = $state(false);
  let inicioProceso: number | undefined;
  let urlObservada: string | undefined;
  let abriendo = $state(false), error = $state('');
  const url = $derived(direccionLocal(prueba) ?? direccionLocal(servidoresVista[id]) ?? direccionLocal(captura?.original.url));
  const estado = $derived(estadoServidor({ proceso, responde, estuvoActivo, esperando }));
  const puedeAbrir = $derived(!!url && (estado === 'activo' || (!!prueba && responde === undefined)));
  const imagen = $derived(captura?.original.screenshot || capturaCierre);

  $effect(() => {
    if (!tarjeta || !visible) return;
    if (typeof IntersectionObserver === 'undefined') { aLaVista = true; return; }
    const observar = new IntersectionObserver(([entrada]) => { aLaVista = entrada.isIntersecting; }, { rootMargin: '160px' });
    observar.observe(tarjeta);
    return () => { observar.disconnect(); aLaVista = false; };
  });

  $effect(() => {
    const proyecto = id, corrida = mision;
    if (!visible || !aLaVista || !enEscritorio) return;
    let vigente = true;
    const cancelar = despuesDePintar(() => {
      const buscar = async () => {
        const guardadas = await command<Capture[]>(proyecto, 'captures').catch(() => undefined)
          ?? (corrida ? await leerFase(corrida, proyecto, true).then(v => v.captures).catch(() => []) : []);
        if (!vigente) return;
        const encontrada = capturaMasReciente(guardadas.filter(c => c.project_id === proyecto));
        if (encontrada?.id !== captura?.id) { captura = encontrada; falloImagen = false; }
      };
      void buscar();
    });
    return () => { vigente = false; cancelar(); };
  });

  sondearVisible(async () => {
    if (!objetivo) return;
    const actual = objetivo;
    try {
      const dato = await leerCierre(actual);
      if (objetivo !== actual || !visible) return;
      const indice = dato?.pasos.reduce((ultimo, paso, i) => paso.captura ? i : ultimo, -1) ?? -1;
      if (indice >= 0 && !captura) {
        const datos = await leerCaptura(actual, indice);
        if (objetivo === actual && visible) { capturaCierre = datos.replace(/^data:image\/png;base64,/, ''); falloImagen = false; }
      }
      if (objetivo === actual && visible) cierre = dato;
    } catch { /* La lectura se reintenta mientras el cierre siga pendiente. */ }
  }, 6000, () => enEscritorio && visible && aLaVista && !!objetivo && cierre?.estado !== 'terminado' && cierre?.estado !== 'fallido');

  sondearVisible(async () => {
    const destino = url, proyecto = id;
    const dato = await command<{ running: boolean }>(proyecto, 'server_status').catch(() => undefined);
    const conocida = !!(dato || servidoresVista[proyecto]);
    const abierta = destino && conocida
      ? await command<boolean>(proyecto, 'preview_probe', { url: destino }).catch(() => undefined)
      : undefined;
    if (!visible || id !== proyecto || url !== destino) return;
    if (urlObservada !== destino || (dato?.running && proceso === false)) {
      urlObservada = destino;
      estuvoActivo = false;
      inicioProceso = undefined;
    }
    if (!dato?.running) inicioProceso = undefined;
    else inicioProceso ??= Date.now();
    esperando = !!inicioProceso && Date.now() - inicioProceso < 15000 && !abierta;
    proceso = dato?.running;
    responde = abierta;
    estuvoActivo ||= abierta === true;
  }, 4000, () => enEscritorio && visible && aLaVista && !!carpeta);

  async function abrir() {
    if (!url || abriendo) return;
    abriendo = true; error = '';
    try { await abrirNavegador(url); }
    catch (e) { error = String(e); }
    finally { abriendo = false; }
  }
</script>

<article class="proyecto" bind:this={tarjeta} use:activarDesdeTexto>
  <div class="miniatura">
    {#if imagen && !falloImagen}
      <img src={`data:image/png;base64,${imagen}`} alt={`Última captura de ${nombre}`} decoding="async" loading="lazy" onerror={() => falloImagen = true} />
    {:else}
      <Icono nombre="imagen" tamano={22} /><span>Sin captura disponible</span>
    {/if}
  </div>
  <div class="ficha">
    <h3>{#if lados}<span role="img" aria-label={`Avance del proyecto · ${lados.filter(lado => lado === "lista").length} de ${lados.length} lados listos`}><FiguraProyecto {lados} tamano={42} /></span>{/if}{nombre}</h3>
    {#if carpeta || prueba}
      <div class="servidor" data-estado={estado} aria-live="polite">
        {prueba && responde === undefined ? 'Prueba local registrada' : textoServidor[estado]}
      </div>
      {#if url}<small class="seleccionable" title={url}>{url}</small>{/if}
    {/if}
    <div class="acciones">
      {#if puedeAbrir}
        <BotonPagina tamano="fila" variante="discreto" class={!carpeta ? "abrir-tarjeta" : ""} data-fila={!carpeta ? '' : undefined} onclick={abrir} disabled={abriendo}>
          {abriendo ? 'Abriendo…' : 'Abrir en el navegador'}
          {#if !carpeta}<span class="flecha-tarjeta" aria-hidden="true">↗</span>{/if}
        </BotonPagina>
      {/if}
      {#if carpeta}<BotonPagina tamano="fila" variante="suave" class="abrir-tarjeta" data-fila onclick={abrirDiseno}>Abrir en Diseño</BotonPagina>{/if}
      {#if objetivo && cierre?.estado === 'terminado' && cierre.web}
        <AccionAbrirWeb {objetivo} proyecto={id} cierreVerificado={cierre} />
      {:else if carpeta && url && (estado === 'activo' || (prueba && responde === undefined))}
        <BotonPagina tamano="fila" variante="discreto" onclick={() => url && abrirWeb(url)}>Abrir la web</BotonPagina>
      {/if}
    </div>
    {#if error}<small class="error seleccionable" role="alert">{error}</small>{/if}
  </div>
</article>

<style>
  .proyecto { position:relative; display:grid; grid-template-columns:140px minmax(0,1fr); min-width:0; align-items:center; gap:16px; padding:8px 0; }
  .proyecto :global(.abrir-tarjeta:not(:disabled)::after) { content:""; position:absolute; inset:0; border-radius:12px; cursor:pointer; }
  .proyecto :global(:is(button:not(.abrir-tarjeta), a, .seleccionable)) { position:relative; z-index:1; }
  .proyecto:hover, .proyecto:focus-within { background:var(--hoy-fila); border-radius:12px; }
  .miniatura { display:grid; place-content:center; place-items:center; gap:5px; position:relative; min-height:72px; background:var(--hoy-suave); color:var(--txt2); font-size:14px; text-align:center; }
  img { display:block; position:absolute; width:100%; height:100%; object-fit:contain; object-position:top; }
  .ficha { min-width:0; padding:0; display:grid; align-content:start; gap:4px; }
  h3 { display:flex; align-items:center; gap:8px; margin:0; color:var(--txt); font:600 17px/1.3 var(--sans); overflow-wrap:anywhere; }
  .servidor,.ficha small { color:var(--txt2); font-size:14px; overflow-wrap:anywhere; }
  .servidor { display:flex; align-items:center; }
  .servidor[data-estado='activo'] { color:var(--hoy-verde); }
  .servidor[data-estado='caido'],.ficha .error { color:var(--hoy-rojo-texto); }
  .acciones { display:flex; gap:5px; flex-wrap:wrap; }
  @container (min-width:700px) { .ficha { grid-template-columns:minmax(0,1fr) minmax(0,1fr); align-items:center; } .acciones { grid-column:2; grid-row:1 / span 3; justify-content:flex-end; } }
  @container (max-width:450px) { .proyecto { grid-template-columns:1fr; } }
</style>
