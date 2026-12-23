<script lang="ts">
  import { onMount, tick } from 'svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import EditorNota from './EditorNota.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento } from '$lib/ui/movimiento';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import { cargarColeccion, guardarColeccion, copiarNotas, exportarNotas } from './servicio';
  import { estadoNotas, insertarDictadoNota, presentarNotas, type Nota } from './coleccionNotasModelo';
  import { leerVersiones } from './notasVersiones';
  import type { HistorialNotas } from './modelo';
  import VersionesLocales from './VersionesLocales.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  let notas = $state.raw<Nota[]>([]);
  let seleccion = $state(''), consulta = $state(''), borrador = $state('');
  let notaRapida = $state<EditorNota>();
  let capturaAbierta = $state(false);
  let buscar = $state<HTMLInputElement>();
  let cargando = $state(true), errorLectura = $state(false), errorGuardado = $state(false);
  let aviso = $state(''), errorAccion = $state(''), copiando = $state(false);
  let conPuntero = $state(false);
  let editor = $state<EditorNota>();
  let controlesDictado = $state<HTMLDivElement>();
  let ocupadoDictado = $state(false), estadoDictado = $state(''), sesionDictado = $state(0);
  const visibles = $derived(presentarNotas(notas, consulta));
  let historial = $state.raw<HistorialNotas>();
  const actual = $derived(notas.find(nota => nota.id === seleccion) ?? visibles[0]);
  const estado = $derived(estadoNotas({ cargando, error: errorLectura, seleccionada: !!actual, consulta }));
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
  const fundido = { vars: { opacidad: 0 }, dur: .128, durReducida: 0, habilitado: () => conPuntero };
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
  async function crear(texto = '') {
    if (cargando || errorLectura) return;
    const nota = { id: crypto.randomUUID(), fecha: new Date().toISOString(), texto };
    notas = [nota, ...notas];
    borrador = '';
    consulta = '';
    seleccionar(nota.id, false);
    pendiente = true;
    guardarPendiente();
    await tick();
    editor?.enfocar();
  }
  async function comenzar() {
    if (estado !== 'nota-rapida') { void crear(); return; }
    capturaAbierta = true;
    await tick();
    notaRapida?.enfocar();
  }
  function teclaRapida(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key === 'Enter' && !e.isComposing) guardarRapida(e);
  }
  function limpiarBusqueda() {
    cambiarBusqueda();
    consulta = '';
    buscar?.focus();
  }
  function filaActual(nodo: HTMLElement, activa: boolean) {
    const fila = nodo.querySelector('button[data-fila]');
    nodo.querySelector('.dato')?.setAttribute('aria-hidden', 'true');
    function actualizar(valor: boolean) {
      if (valor) fila?.setAttribute('aria-current', 'true');
      else fila?.removeAttribute('aria-current');
    }
    actualizar(activa);
    return { update: actualizar };
  }
  function guardarRapida(e: SubmitEvent | KeyboardEvent) {
    e.preventDefault();
    if (estado === 'nota-rapida' && !ocupadoDictado && borrador.trim()) void crear(borrador);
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
  async function insertar(transcripcion: string, id?: string) {
    if (!visible || (id ? estado !== 'editor' || actual?.id !== id : estado !== 'nota-rapida')) return;
    const campo = id ? editor : notaRapida;
    if (!campo) return;
    const resultado = insertarDictadoNota(campo.textoParaInsertar(), transcripcion, campo.cursor());
    if (!resultado) return;
    if (id) actualizar(id, resultado.texto);
    else borrador = resultado.texto;
    await tick();
    if ((id ? editor : notaRapida) === campo) campo.ubicar(resultado.cursor);
  }
  function cambiarBusqueda() { conPuntero = false; seleccion = ''; }
  async function abrirYDictar() {
    capturaAbierta = true;
    await tick();
    if (!visible || estado !== 'nota-rapida') return;
    notaRapida?.enfocar();
    controlesDictado?.querySelector<HTMLButtonElement>('button[aria-pressed]')?.click();
  }
  function tecla(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || e.repeat) return;
    if (!e.isComposing && e.key === 'Escape' && ocupadoDictado && controlesDictado) {
      e.preventDefault();
      sesionDictado++;
      estadoDictado = 'Dictado detenido';
      (notaRapida ?? editor)?.enfocar();
      return;
    }
    if (!e.isComposing && e.metaKey !== e.ctrlKey && e.shiftKey && !e.altKey && e.key.toLowerCase() === 'd') {
      if (controlesDictado) {
        e.preventDefault();
        controlesDictado.querySelector<HTMLButtonElement>('button[aria-pressed]')?.click();
        return;
      }
      if (estado === 'nota-rapida' && !capturaAbierta) {
        e.preventDefault();
        void abrirYDictar();
        return;
      }
    }
    if (e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      comenzar();
    }
  }
  async function copiar(texto: string) {
    copiando = true;
    aviso = ''; errorAccion = '';
    try { await copiarNotas(texto); aviso = 'Nota copiada al portapapeles.'; }
    catch { errorAccion = 'No se pudo copiar la nota. Podés seleccionar y copiar el texto del editor.'; }
    finally { copiando = false; }
  }
  function exportar(texto: string) {
    aviso = ''; errorAccion = '';
    try { exportarNotas(texto); aviso = 'Descarga de Markdown solicitada.'; }
    catch { errorAccion = 'No se pudo descargar la nota. Usá Copiar para conservar el texto.'; }
  }
</script>

{#snippet dictado(id?: string)}
  {#if visible}
    <div class="dictado-notas" bind:this={controlesDictado}>
      {#key sesionDictado}
        <ControlDictado alTexto={texto => { void insertar(texto, id); }}
          alEscuchar={activo => { estadoDictado = activo ? 'Escuchando' : 'Dictado detenido'; }}
          alOcupar={activo => { ocupadoDictado = activo; }} />
      {/key}
    </div>
  {/if}
{/snippet}

<svelte:window onkeydown={tecla} onpagehide={guardarPendiente} />

{#snippet nueva()}
  <BotonPagina tamano="fila" variante="suave" aria-keyshortcuts="Meta+N" title="Nueva nota (⌘N)"
    disabled={cargando || errorLectura} onclick={comenzar}><Icono nombre="mas" tamano={16} />Nueva nota</BotonPagina>
{/snippet}

{#snippet versiones()}
  {#if historial && !errorLectura}
    <VersionesLocales contenido={actual?.texto ?? ''} bind:historial />
  {/if}
{/snippet}

<div class="cuaderno" aria-busy={cargando}>
  <span role="status" class="solo-lectores">{estadoDictado}</span>
  <PaginaQuimera etiqueta="Notas">
    <div class="distribucion" class:sin-notas={estado === 'nota-rapida'}>
      <aside class="indice" aria-label="Notas guardadas" hidden={estado === 'nota-rapida'}>
        <div class="buscar">
          <Icono nombre="buscar" tamano={17} />
          <input type="search" aria-label="Buscar notas" placeholder="Buscar notas" bind:this={buscar} bind:value={consulta}
            oninput={cambiarBusqueda} onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); limpiarBusqueda(); } }} />
        </div>
        {#if estado !== 'nota-rapida'}{@render nueva()}{/if}
        {#if visibles.length}
          <SeccionPagina titulo="Notas guardadas">
            <nav aria-label="Lista de notas" use:navegarFilas>
              {#each visibles as nota (nota.id)}
                {@const fechaVisible = nota.fecha ? fecha.format(new Date(nota.fecha)) : 'Sin fecha registrada'}
                {@const primeraLinea = nota.texto.trim().split(/\r?\n/u).filter(linea => linea.trim())[1]?.trim()}
                <div class="fila-nota" class:elegida={actual?.id === nota.id} use:filaActual={actual?.id === nota.id}>
                  <FilaPagina nombre={nota.titulo} estado={fechaVisible} dato={primeraLinea}
                    lectura={[nota.titulo, fechaVisible, primeraLinea].filter(Boolean).join(' · ')}
                    onclick={e => seleccionar(nota.id, e.detail > 0)} />
                </div>
              {/each}
            </nav>
          </SeccionPagina>
        {/if}
      </aside>

      <div class="papel">
        {#if errorGuardado}
          <div class="aviso-notas" role="alert">
            <p>Hay cambios sin guardar. El texto sigue en el editor.</p>
            <BotonPagina tamano="fila" variante="suave" onclick={guardarPendiente}>Reintentar</BotonPagina>
          </div>
        {/if}
        {#if estado === 'nota-rapida' && capturaAbierta}
          <form class="documento" aria-label="Nota rápida" onsubmit={guardarRapida}>
            <div class="mandos-nota">
              <span>Nota rápida</span>
              <BotonPagina type="submit" tamano="fila" disabled={!borrador.trim() || ocupadoDictado}
                aria-keyshortcuts="Meta+Enter Control+Enter" title="Guardar nota (⌘↵)">Guardar nota</BotonPagina>
              {@render dictado()}
            </div>
            <EditorNota texto={borrador} bind:this={notaRapida} alEditar={texto => borrador = texto} onkeydown={teclaRapida} />
            <p class="pie-nota">Se guarda en este dispositivo.</p>
          </form>
        {:else if estado === 'editor' && actual}
          {#key actual.id}
            <div class="documento" in:alternarMovimiento={fundido}>
              <div class="mandos-nota">
                {#if actual.fecha}<time datetime={actual.fecha}>{fecha.format(new Date(actual.fecha))}</time>{:else}<span>Sin fecha registrada</span>{/if}
                <BotonPagina tamano="fila" variante="discreto" disabled={!actual.texto || copiando}
                  onclick={() => actual && copiar(actual.texto)}>Copiar</BotonPagina>
                <BotonPagina tamano="fila" variante="discreto" disabled={!actual.texto}
                  onclick={() => actual && exportar(actual.texto)}>Exportar Markdown</BotonPagina>
                {@render dictado(actual.id)}
              </div>
              <EditorNota texto={actual.texto} bind:this={editor} alEditar={texto => { if (actual) actualizar(actual.id, texto); }} alSalir={guardarPendiente} />
              {#if aviso}<p role="status" class="pie-nota">{aviso}</p>{/if}
              {#if errorAccion}<p role="alert" class="aviso-notas">{errorAccion}</p>{/if}
            </div>
          {/key}
        {:else}
          <div class="espera-notas">
            {#if cargando}
              <CargaEscritorio mensaje="Cargando notas…" />
            {:else if errorLectura}
              <div role="alert">
                <VacioPagina frase="No se pudieron leer las notas de este dispositivo">
                  {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={cargar}>Reintentar</BotonPagina>{/snippet}
                </VacioPagina>
              </div>
            {:else if consulta.trim()}
              <VacioPagina frase="No hay notas que coincidan">
                {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={limpiarBusqueda}>Limpiar búsqueda</BotonPagina>{/snippet}
              </VacioPagina>
            {:else}
              <VacioPagina frase="Todavía no tenés notas">
                {#snippet accion()}{@render nueva()}{/snippet}
              </VacioPagina>
            {/if}
          </div>
        {/if}
        {#if estado !== 'nota-rapida' || capturaAbierta || historial?.versiones.length || historial?.error}
          <footer class="pie-nota">
            {@render versiones()}
            <ComoFunciona discreta>
              <p>Las notas se guardan automáticamente en este dispositivo. Podés guardar hasta 10 versiones manuales, de 64 KiB cada una y 256 KiB en total.</p>
              <p>Usá ⌘⇧D (Ctrl+Mayús+D) para empezar o detener el dictado local. Presioná Esc para cancelarlo.</p>
            </ComoFunciona>
          </footer>
        {/if}
      </div>
    </div>
  </PaginaQuimera>
</div>

<style>
  .cuaderno { display:flex; min-height:0; min-width:0; height:100%; font:14px/1.45 var(--sans); }
  .cuaderno :global(.pagina-quimera > .ancho),
  .cuaderno :global(.pagina-quimera > .ancho > .contenido) { height:100%; box-sizing:border-box; }
  .cuaderno :global(.pagina-quimera > .ancho > .contenido) { grid-template-rows:minmax(0,1fr); }
  .cuaderno :global(.pagina-quimera) { scrollbar-gutter:stable; }
  .distribucion { display:grid; grid-template-columns:minmax(180px, 25%) minmax(0, 1fr); gap:clamp(22px,4.3cqi,58px); min-height:0; }
  .indice, .papel, .documento { display:grid; align-content:start; min-width:0; }
  .indice { grid-template-rows:auto auto minmax(0,1fr); gap:16px; justify-items:start; min-height:0; }
  .indice[hidden] { display:none; }
  .indice > :global(section) { display:flex; flex-direction:column; width:100%; min-height:0; }
  .indice > :global(section > div) { overflow:auto; scrollbar-width:thin; scrollbar-color:var(--hoy-suave-hover) transparent; padding-inline:8px; margin-inline:-8px; }
  .papel { gap:24px; width:min(100%, 47rem); min-height:0; overflow:auto; scrollbar-width:thin; scrollbar-color:var(--hoy-suave-hover) transparent; padding:8px; margin:-8px; box-sizing:content-box; }
  .sin-notas { grid-template-columns:minmax(0,1fr); }
  .sin-notas .papel { margin-inline:auto; }
  .documento { gap:24px; }
  .buscar { display:flex; gap:8px; align-items:center; box-sizing:border-box; width:100%; padding-inline:12px; border-radius:17px; background:var(--hoy-suave); color:var(--txt2); }
  .buscar input { flex:1; min-width:0; min-height:34px; padding:0; border:0; background:transparent; font:inherit; color:var(--txt); }
  .buscar:focus-within { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  .buscar input:focus { outline:none; }
  nav { display:grid; gap:5px; }
  .fila-nota :global(.fila-pagina) { position:relative; display:grid; gap:0; padding:0; margin-inline:-8px; }
  .fila-nota :global(.abrir) { padding:9px 8px 10px; }
  .fila-nota:has(:global(.dato)) :global(.abrir) { padding-bottom:0; }
  .fila-nota :global(.abrir)::after { content:""; position:absolute; inset:0; border-radius:12px; }
  .fila-nota :global(.dato) { padding:3px 8px 9px; pointer-events:none; text-align:start; font:13px/1.4 var(--sans); }
  .fila-nota.elegida :global(.fila-pagina) { background:var(--hoy-fila); }
  .mandos-nota { display:flex; align-items:center; flex-wrap:wrap; gap:4px; min-height:34px; color:var(--txt2); }
  .mandos-nota > :is(span,time) { margin-inline-end:auto; }
  .dictado-notas { display:flex; }
  .dictado-notas:has(:global(.placa)) { flex-basis:100%; justify-content:end; }
  .dictado-notas :global(.dictado:has(.placa)) { display:flex; flex-direction:row-reverse; align-items:start; gap:8px; }
  .dictado-notas :global(.placa) {
    position:static; background:var(--hoy-fila); border:0; box-shadow:none; width:min(21rem, 56cqi);
  }
  .dictado-notas :global(.placa p), .dictado-notas :global(.placa button) { font-size:14px; }
  .dictado-notas :global(.texto-reducido) { white-space:normal; overflow-wrap:anywhere; }
  .dictado-notas :global(.mic) { background:transparent; }
  .dictado-notas :global(.mic:hover) { background:var(--hoy-suave); }
  .espera-notas { padding-block-start:clamp(24px,7vh,72px); }
  .sin-notas .espera-notas { display:grid; justify-content:center; padding-block-start:clamp(40px,18vh,170px); }
  .sin-notas .espera-notas :global(.vacio-pagina) { justify-items:center; }
  .sin-notas .espera-notas :global(.vacio-pagina p) { font:700 clamp(26px,4cqi,38px)/1.15 var(--titulo); color:var(--hoy-titulo); }
  .aviso-notas { color:var(--hoy-rojo-texto); overflow-wrap:anywhere; }
  .pie-nota { color:var(--txt2); overflow-wrap:anywhere; font-size:14px; }
  .pie-nota :global(summary), .pie-nota :global(p) { font-size:14px; }
  p { margin:0; }
  @container (max-width:560px) {
    .cuaderno :global(.pagina-quimera > .ancho),
    .cuaderno :global(.pagina-quimera > .ancho > .contenido) { height:auto; }
    .distribucion { grid-template-columns:minmax(0,1fr); }
    .indice > :global(section > div) { max-block-size:24vh; }
    .papel { width:auto; overflow:visible; box-sizing:border-box; }
    .sin-notas .papel { width:100%; }
    .espera-notas { padding-block-start:4px; }
  }
</style>
