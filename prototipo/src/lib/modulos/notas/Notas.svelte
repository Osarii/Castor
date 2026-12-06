<script lang="ts">
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import { onMount, tick } from 'svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import { cargarColeccion, guardarColeccion, copiarNotas, exportarNotas } from './servicio';
  import { presentarNotas, type Nota } from './coleccionNotasModelo';
  import VersionesLocales from './VersionesLocales.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  let notas = $state.raw<Nota[]>([]);
  let seleccion = $state(''), consulta = $state('');
  let cargando = $state(true), errorLectura = $state(false), errorGuardado = $state(false);
  let aviso = $state(''), errorAccion = $state(''), copiando = $state(false);
  let conPuntero = $state(false);
  let editor = $state<HTMLTextAreaElement>();
  const visibles = $derived(presentarNotas(notas, consulta));
  const recientes = $derived(presentarNotas(notas, ''));
  const actual = $derived(notas.find(nota => nota.id === seleccion) ?? visibles[0]);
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
  <BarraHerramientas titulo="Notas rápidas" subtitulo={!cargando && !errorLectura ? `${numeroCR.format(notas.length)} notas locales${recientes[0]?.fecha ? ` · Última edición ${fecha.format(new Date(recientes[0].fecha))}` : ''}` : undefined}>
    <button class="control-vista primaria-vista" use:relleno aria-keyshortcuts="Meta+N" title="Nueva nota (⌘N)"
      disabled={cargando || errorLectura} onclick={crear}><Icono nombre="mas" /><EtiquetaRodante>Nueva nota</EtiquetaRodante></button>
  </BarraHerramientas>


  <div class="division-escritorio" data-momento-contenido>
    <aside class="lateral-escritorio" aria-label="Notas guardadas">
      <label class="buscar"><Icono nombre="buscar" /><input type="search" aria-label="Buscar notas" placeholder="Buscar notas" bind:value={consulta}
        oninput={cambiarBusqueda} onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; } }} /></label>
      {#if cargando}<CargaEscritorio mensaje="Cargando notas…" />{/if}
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
      <p class="estado-escritorio">En este dispositivo</p>
    </aside>
    <div class="inspector-escritorio editor">
      {#if errorLectura}
        <EstadoVacio tipo="error" titulo="No se pudieron leer las notas locales">
          <button class="control-vista" onclick={cargar}>Reintentar</button>
        </EstadoVacio>
      {:else if !cargando}
        {#if errorGuardado}
          <EstadoVacio tipo="error" titulo="Hay cambios sin guardar" detalle="El texto sigue disponible en el editor.">
            <button class="control-vista" onclick={guardarPendiente}>Reintentar</button>
          </EstadoVacio>
        {/if}
        {#if actual}
          {#key actual.id}
            <div class="documento" in:alternarMovimiento={fundido}>
              <div class="acciones">
                <button class="control-vista" disabled={!actual.texto || copiando} onclick={() => actual && copiar(actual.texto)}>Copiar</button>
                <button class="control-vista" disabled={!actual.texto} onclick={() => actual && exportar(actual.texto)}>Exportar Markdown</button>
              </div>
              <textarea aria-label="Texto de la nota" placeholder="Escribe tu nota…" bind:this={editor} value={actual.texto}
                oninput={e => { if (actual) actualizar(actual.id, e.currentTarget.value); }}
                onblur={guardarPendiente}></textarea>
              {#if aviso}<p role="status" class="estado-escritorio">{aviso}</p>{/if}
              {#if errorAccion}<p role="alert" class="estado-escritorio">{errorAccion}</p>{/if}
            </div>
          {/key}
        {:else if consulta.trim()}
          <EstadoVacio icono="buscar" titulo="No hay notas que coincidan">
            <button class="control-vista" onclick={() => { conPuntero = false; consulta = ''; }}>Limpiar búsqueda</button>
          </EstadoVacio>
        {:else}
          <EstadoVacio icono="notas" titulo="Todavía no hay notas" detalle="Pulsa ⌘N o elige Nueva nota para escribir." />
        {/if}
        <VersionesLocales contenido={actual?.texto ?? ''} />
      {/if}
    </div>
  </div>
</section>

<style>
  .titulo-nota { display:flex; justify-content:space-between; gap:6px; min-width:0; }
  .buscar { display:flex; gap:6px; align-items:center; padding:0 6px; margin-bottom:8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .buscar input { width:100%; min-width:0; min-height:30px; padding:0; border:0; background:transparent; color:var(--txt); font:inherit; }
  .nota { display:grid; gap:3px; padding:7px 8px; }
  .nota strong,.fragmento { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .nota time { font-variant-numeric:tabular-nums; }
  .editor,.documento { display:flex; flex-direction:column; gap:8px; }
  .documento { flex:1; }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  textarea { flex:1; min-height:9rem; width:100%; padding:12px; resize:none; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; line-height:1.55; user-select:text; }
</style>
