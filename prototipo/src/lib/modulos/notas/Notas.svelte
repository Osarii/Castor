<script lang="ts">
  import { onMount, tick } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, relleno } from '$lib/ui/movimiento';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import { cargarColeccion, guardarColeccion, copiarNotas, exportarNotas } from './servicio';
  import { estadoNotas, insertarDictadoNota, presentarNotas, type Nota } from './coleccionNotasModelo';
  import { leerVersiones } from './notasVersiones';
  import type { HistorialNotas } from './modelo';
  import VersionesLocales from './VersionesLocales.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  let notas = $state.raw<Nota[]>([]);
  let seleccion = $state(''), consulta = $state(''), borrador = $state('');
  let notaRapida = $state<HTMLTextAreaElement>();
  let cargando = $state(true), errorLectura = $state(false), errorGuardado = $state(false);
  let aviso = $state(''), errorAccion = $state(''), copiando = $state(false);
  let conPuntero = $state(false);
  let editor = $state<HTMLTextAreaElement>();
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
    editor?.focus();
  }
  function comenzar() {
    if (estado === 'nota-rapida') notaRapida?.focus();
    else void crear();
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
    const resultado = insertarDictadoNota(campo.value, transcripcion, campo.selectionEnd);
    if (!resultado) return;
    if (id) actualizar(id, resultado.texto);
    else borrador = resultado.texto;
    await tick();
    if (campo.isConnected && campo.value === resultado.texto) campo.setSelectionRange(resultado.cursor, resultado.cursor);
  }
  function cambiarBusqueda() { conPuntero = false; seleccion = ''; }
  function tecla(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || e.repeat) return;
    if (!e.isComposing && controlesDictado) {
      if (e.key === 'Escape' && ocupadoDictado) {
        e.preventDefault();
        sesionDictado++;
        estadoDictado = 'Dictado detenido';
        (notaRapida ?? editor)?.focus();
        return;
      }
      if (e.metaKey !== e.ctrlKey && e.shiftKey && !e.altKey && e.key.toLowerCase() === 'd') {
        e.preventDefault();
        controlesDictado.querySelector<HTMLButtonElement>('button[aria-pressed]')?.click();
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
    catch { errorAccion = 'No se pudo copiar la nota. Puedes seleccionar y copiar el texto del editor.'; }
    finally { copiando = false; }
  }
  function exportar(texto: string) {
    aviso = ''; errorAccion = '';
    try { exportarNotas(texto); aviso = 'Descarga de Markdown solicitada.'; }
    catch { errorAccion = 'No se pudo descargar la nota. Usa Copiar para conservar el texto.'; }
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

<section class="panel-aplicacion vista-escritorio" aria-label="Notas rápidas" aria-busy={cargando}>
  <span role="status" class="solo-lectores">{estadoDictado}</span>
  <PaginaHerramienta sinEntrada titulo="Notas rápidas" expandir>
    {#snippet controles()}
      <label class="buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar notas" placeholder="Buscar notas" bind:value={consulta}
        oninput={cambiarBusqueda} onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; } }} /></label>
    {/snippet}
    {#snippet principal()}
      {#if estado !== 'nota-rapida'}<button class="control-vista primaria-vista" use:relleno aria-keyshortcuts="Meta+N" title="Nueva nota (⌘N)"
        disabled={cargando || errorLectura} onclick={comenzar}><Icono nombre="mas" /><EtiquetaRodante>Nueva nota</EtiquetaRodante></button>{/if}
    {/snippet}
    {#snippet secundarias()}
      <button class="control-vista" data-cierra-popover disabled={!actual?.texto || copiando} onclick={() => actual && copiar(actual.texto)}>Copiar</button>
      <button class="control-vista" data-cierra-popover disabled={!actual?.texto} onclick={() => actual && exportar(actual.texto)}>Exportar Markdown</button>
    {/snippet}
    {#if errorGuardado}
      <Tarjeta>
        <EstadoVacio tipo="error" titulo="Hay cambios sin guardar" detalle="El texto sigue disponible en el editor.">
          <button class="control-vista" onclick={guardarPendiente}>Reintentar</button>
        </EstadoVacio>
      </Tarjeta>
    {/if}
    {#if estado === 'nota-rapida'}
      <form class="captura" onsubmit={guardarRapida}>
        <label for="nota-rapida">Nota rápida</label>
        <textarea id="nota-rapida" placeholder="Escribe lo que quieres recordar…" bind:this={notaRapida} bind:value={borrador}
          aria-keyshortcuts="Meta+Shift+D Control+Shift+D Escape"
          onkeydown={e => { if ((e.metaKey || e.ctrlKey) && e.key === 'Enter' && !e.isComposing) guardarRapida(e); }}></textarea>
        <div class="guardar">
          <small>Se guarda en este dispositivo.</small>
          {@render dictado()}
          <button class="control-vista primaria-vista" use:relleno disabled={!borrador.trim() || ocupadoDictado} aria-keyshortcuts="Meta+Enter Control+Enter" title="Guardar nota (⌘↵)">Guardar nota</button>
        </div>
      </form>
    {:else if !actual || estado !== 'editor'}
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
                aria-keyshortcuts="Meta+Shift+D Control+Shift+D Escape"
                oninput={e => { if (actual) actualizar(actual.id, e.currentTarget.value); }}
                onblur={guardarPendiente}></textarea>
              {@render dictado(actual.id)}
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
    <ComoFunciona discreta>
      <p>Las notas se guardan automáticamente en este dispositivo. Las versiones se guardan de forma manual, hasta 10 revisiones, 64 KiB por versión y 256 KiB en total.</p>
      <p>Usa ⌘⇧D (Ctrl+Mayús+D) para empezar o detener el dictado local. Presiona Escape para cancelarlo.</p>
    </ComoFunciona>
  </PaginaHerramienta>
</section>

<style>
  .captura { display:grid; gap:8px; max-width:44rem; padding:12px; border:1px solid var(--linea); border-radius:var(--r-md); background:var(--panel); }
  .captura label { font-size:var(--f-vista); font-weight:600; }
  .captura:focus-within { border-color:var(--linea2); }
  .guardar { display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap; }
  .guardar small { color:var(--txt2); }
  .dictado-notas { display:flex; align-self:end; margin-inline-start:auto; }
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
