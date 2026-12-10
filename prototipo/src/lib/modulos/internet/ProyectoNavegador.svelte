<script lang="ts">
  import { command, type Capture } from '$lib/modulos/design/service';
  import { servidoresVista } from '$lib/modulos/design/servidoresVista.svelte';
  import { leerFase } from '$lib/servicios/objetivos';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import { superficieTarjeta } from '$lib/ui/movimiento';
  import { activarDesdeTexto } from '$lib/ui/tarjetaAccion';
  import AccionAbrirWeb from '../proyecto/cierre/AccionAbrirWeb.svelte';
  import { leerCaptura, leerCierre } from '../proyecto/cierre/servicio';
  import type { CierreProyecto } from '../proyecto/cierre/recorridoModelo';
  import { capturaMasReciente, direccionLocal, estadoServidor, textoServidor } from './proyectosNavegadorModelo';

  let { id, nombre, carpeta, objetivo, mision, prueba, visible, abrirDiseno, abrirNavegador, abrirWeb }: {
    id: string; nombre: string; carpeta?: string; objetivo?: string; mision?: string; prueba?: string; visible: boolean;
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

<article class="proyecto tarjeta-accion" bind:this={tarjeta} data-entrada-tarjeta use:superficieTarjeta use:activarDesdeTexto>
  <div class="miniatura">
    {#if imagen && !falloImagen}
      <img src={`data:image/png;base64,${imagen}`} alt={`Última captura de ${nombre}`} decoding="async" loading="lazy" onerror={() => falloImagen = true} />
    {:else}
      <Icono nombre="imagen" tamano={22} /><span>Sin captura disponible</span>
    {/if}
  </div>
  <div class="ficha">
    <h3>{nombre}</h3>
    {#if carpeta || prueba}
      <div class="servidor" data-estado={estado} aria-live="polite">
        <PuntoAgente estado={estado === 'levantando' ? 'Trabajando' : estado === 'caido' ? 'Requiere atención' : undefined} animar={visible} />
        {prueba && responde === undefined ? 'Prueba local registrada' : textoServidor[estado]}
      </div>
      {#if url}<small class="seleccionable" title={url}>{url}</small>{/if}
    {/if}
    <div class="acciones">
      {#if puedeAbrir}
        <button class="control-vista" class:abrir-tarjeta={!carpeta} data-fila={!carpeta ? '' : undefined} onclick={abrir} disabled={abriendo}>
          {abriendo ? 'Abriendo…' : 'Abrir en el navegador'}
          {#if !carpeta}<span class="flecha-tarjeta" aria-hidden="true">↗</span>{/if}
        </button>
      {/if}
      {#if carpeta}<button class="control-vista abrir-tarjeta" data-fila onclick={abrirDiseno}>Abrir en Diseño<span class="flecha-tarjeta" aria-hidden="true">↗</span></button>{/if}
      {#if objetivo && cierre?.estado === 'terminado' && cierre.web}
        <AccionAbrirWeb {objetivo} proyecto={id} cierreVerificado={cierre} />
      {:else if carpeta && url && (estado === 'activo' || (prueba && responde === undefined))}
        <button class="control-vista" onclick={() => url && abrirWeb(url)}>Abrir la web</button>
      {/if}
    </div>
    {#if error}<small class="error seleccionable" role="alert">{error}</small>{/if}
  </div>
</article>

<style>
  .proyecto { display:grid; grid-template-columns:minmax(110px, 36%) minmax(0,1fr); min-width:0; overflow:hidden; border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:var(--r-md); }
  .miniatura { display:grid; place-content:center; place-items:center; gap:5px; position:relative; min-height:86px; background:var(--campo); color:var(--txt2); font-size:var(--f-sec); text-align:center; }
  img { display:block; position:absolute; width:100%; height:100%; object-fit:cover; object-position:top; }
  .ficha { min-width:0; padding:10px; display:grid; align-content:start; gap:5px; }
  h3 { margin:0; color:var(--txt); font-size:var(--f-base); overflow-wrap:anywhere; }
  .servidor,.ficha small { color:var(--txt2); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .servidor { display:flex; align-items:center; }
  .servidor[data-estado='activo'] { color:var(--traza-en-curso); }
  .servidor[data-estado='activo'] :global(span) { background:var(--traza-en-curso); }
  .servidor[data-estado='caido'],.ficha .error { color:var(--rojo); }
  .acciones { display:flex; gap:5px; flex-wrap:wrap; }
  @container aplicacion (max-width:450px) { .proyecto { grid-template-columns:1fr; } }
</style>
