<script lang="ts">
  import { onMount, tick } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import { cargarColeccion, guardarColeccion, copiarNotas, exportarNotas } from './servicio';
  import { presentarNotas, type Nota } from './coleccionNotasModelo';
  import { ultimaEdicion } from '$lib/ui/pagina/metricasHerramientasModelo';
  import { leerVersiones } from './notasVersiones';
  import type { HistorialNotas } from './modelo';
  import VersionesLocales from './VersionesLocales.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  let notas = $state.raw<Nota[]>([]);
  let seleccion = $state(''), consulta = $state('');
  let cargando = $state(true), errorLectura = $state(false), errorGuardado = $state(false);
  let aviso = $state(''), errorAccion = $state(''), copiando = $state(false);
  let conPuntero = $state(false);
  let editor = $state<HTMLTextAreaElement>();
  const visibles = $derived(presentarNotas(notas, consulta));
  let historial = $state.raw<HistorialNotas>();
  const ultima = $derived(ultimaEdicion(notas));
  const actual = $derived(notas.find(nota => nota.id === seleccion) ?? visibles[0]);
  const fechaEdicion = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium', timeStyle: 'short' });
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  let pendiente = false;

  function cargar() {
    cargando = true;
    try { notas = cargarColeccion(); errorLectura = false; }
    catch { errorLectura = true; }
    finally { cargando = false; }
  }
  onMount(() => {
    cargar();
    historial = leerVersiones();
    return guardarPendiente;
  });
  function guardarPendiente() {
    clearTimeout(temporizador);
    if (!pendiente) return;
    try { guardarColeccion(notas); errorGuardado = false; pendiente = false; }
    catch { errorGuardado = true; }
  }
  async function crear() {
    if (cargando || errorLectura) return;
    const nota = { id: crypto.randomUUID(), fecha: new Date().toISOString(), texto: '' };
    notas = [nota, ...notas];
    consulta = '';
    seleccionar(nota.id, false);
    pendiente = true;
    guardarPendiente();
    await tick();
    editor?.focus();
  }
  function seleccionar(id: string, puntero: boolean) {
    conPuntero = puntero;
    seleccion = id;
    aviso = ''; errorAccion = '';
  }
  function actualizar(id: string, texto: string) {
    const nota = { id, texto, fecha: new Date().toISOString() };
    seleccion = id;
    notas = notas.map(item => item.id === id ? nota : item);
    pendiente = true;
    clearTimeout(temporizador);
    temporizador = setTimeout(guardarPendiente, 300);
  }
  function cambiarBusqueda() { conPuntero = false; seleccion = ''; }
  function tecla(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || e.repeat) return;
    if (e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      void crear();
    }
  }
  async function copiar(texto: string) {
    copiando = true;
    aviso = ''; errorAccion = '';
    try { await copiarNotas(texto); aviso = 'Nota copiada al portapapeles.'; }
    catch { errorAccion = 'No se pudo copiar la nota. Puedes seleccionar y copiar el texto del editor.'; }
    finally { copiando = false; }
  }
  function exportar(texto: string) {
    aviso = ''; errorAccion = '';
    try { exportarNotas(texto); aviso = 'Descarga de Markdown solicitada.'; }
    catch { errorAccion = 'No se pudo descargar la nota. Usa Copiar para conservar el texto.'; }
  }
</script>

<svelte:window onkeydown={tecla} onpagehide={guardarPendiente} />

<section class="panel-aplicacion vista-escritorio" aria-label="Notas rápidas" aria-busy={cargando}>
  <PaginaHerramienta titulo="Notas rápidas" expandir>
    {#snippet controles()}
      <label class="buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar notas" placeholder="Buscar notas" bind:value={consulta}
        oninput={cambiarBusqueda} onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; } }} /></label>
    {/snippet}
    {#snippet principal()}
      <button class="control-vista primaria-vista" use:relleno aria-keyshortcuts="Meta+N" title="Nueva nota (⌘N)"
        disabled={cargando || errorLectura} onclick={crear}><Icono nombre="mas" /><EtiquetaRodante>Nueva nota</EtiquetaRodante></button>
    {/snippet}
    {#snippet secundarias()}
      <button class="control-vista" data-cierra-popover disabled={!actual?.texto || copiando} onclick={() => actual && copiar(actual.texto)}>Copiar</button>
      <button class="control-vista" data-cierra-popover disabled={!actual?.texto} onclick={() => actual && exportar(actual.texto)}>Exportar Markdown</button>
    {/snippet}
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Notas" valor={!cargando && !errorLectura ? notas.length : undefined} />
      <TarjetaMetrica etiqueta="Versiones locales" valor={historial && !historial.error ? historial.versiones.length : undefined} />
      <TarjetaMetrica etiqueta="Última edición" valor={ultima ? fechaEdicion.format(new Date(ultima)) : undefined} />
    {/snippet}
    {#if errorGuardado}
      <Tarjeta>
        <EstadoVacio tipo="error" titulo="Hay cambios sin guardar" detalle="El texto sigue disponible en el editor.">
          <button class="control-vista" onclick={guardarPendiente}>Reintentar</button>
        </EstadoVacio>
      </Tarjeta>
    {/if}
    {#if cargando || errorLectura || !actual}
      <Tarjeta>
        {#if cargando}
          <CargaEscritorio mensaje="Cargando notas…" />
        {:else if errorLectura}
          <EstadoVacio tipo="error" titulo="No se pudieron leer las notas locales">
            <button class="control-vista" onclick={cargar}>Reintentar</button>
          </EstadoVacio>
        {:else if consulta.trim()}
          <EstadoVacio icono="buscar" titulo="No hay notas que coincidan">
            <button class="control-vista" onclick={() => { conPuntero = false; consulta = ''; }}>Limpiar búsqueda</button>
          </EstadoVacio>
        {:else}
          <EstadoVacio icono="notas" titulo="Todavía no hay notas" detalle="También puedes crear una con ⌘N.">
            <button class="control-vista" onclick={crear}>Nueva nota</button>
          </EstadoVacio>
        {/if}
      </Tarjeta>
    {:else}
      <div class="columnas-herramienta">
        <Tarjeta titulo="Notas guardadas">
          <nav aria-label="Lista de notas" use:navegarFilas>
            {#each visibles as nota (nota.id)}
              <button class="fila-escritorio nota" data-fila aria-current={actual?.id === nota.id ? 'true' : undefined}
                onclick={e => seleccionar(nota.id, e.detail > 0)}>
                <span class="titulo-nota"><strong title={nota.titulo}>{nota.titulo}</strong><code title={nota.id}>{nota.id.slice(0, 8)}</code></span>
                <small>{#if nota.fecha}<time datetime={nota.fecha}>{fecha.format(new Date(nota.fecha))}</time>{:else}<span>Sin fecha registrada</span>{/if}</small>
                {#if nota.fragmento}<small class="fragmento">{nota.fragmento}</small>{/if}
              </button>
            {/each}
          </nav>
        </Tarjeta>
        <Tarjeta>
          {#key actual.id}
            <div class="documento" in:alternarMovimiento={fundido}>
              <textarea aria-label="Texto de la nota" placeholder="Escribe tu nota…" bind:this={editor} value={actual.texto}
                oninput={e => { if (actual) actualizar(actual.id, e.currentTarget.value); }}
                onblur={guardarPendiente}></textarea>
              {#if aviso}<p role="status" class="estado-escritorio">{aviso}</p>{/if}
              {#if errorAccion}<p role="alert" class="estado-escritorio">{errorAccion}</p>{/if}
            </div>
          {/key}
        </Tarjeta>
      </div>
    {/if}
    {#if historial && !errorLectura}
      <Tarjeta><VersionesLocales contenido={actual?.texto ?? ''} bind:historial /></Tarjeta>
    {/if}
    <ComoFunciona>
      <p>Las notas se guardan automáticamente en este dispositivo. Las versiones se guardan de forma manual, hasta 10 revisiones, 64 KiB por versión y 256 KiB en total.</p>
    </ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  .titulo-nota { display:flex; justify-content:space-between; gap:6px; min-width:0; }
  .buscar { display:flex; gap:6px; align-items:center; padding:0 6px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .buscar input { width:100%; min-width:0; min-height:30px; padding:0; border:0; background:transparent; color:var(--txt); font:inherit; }
  .nota { display:grid; gap:3px; padding:7px 8px; }
  .nota strong,.fragmento { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .nota time { font-variant-numeric:tabular-nums; }
  .documento { display:flex; flex-direction:column; gap:8px; }
  .documento { flex:1; }
  textarea { flex:1; min-height:9rem; width:100%; padding:12px; resize:none; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; line-height:1.55; user-select:text; }
</style>
