<script lang="ts">
  import { falloTrazaLegible } from '$lib/modulos/persistente/textoHumanoModelo';
  import { estadoDelParche, misionesDeFases, misionesAntesDeAprobar, type Alcance } from './alcanceCambiosModelo';
  import { decisionTarea } from './tareaInterior';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import VistaArchivoBinario from '../inspector/VistaArchivoBinario.svelte';
  import './codigo.css';
  import { duraciones, entrada, relleno } from '$lib/ui/movimiento';
  import Icono from '$lib/ui/Icono.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irPestana, nav } = usarNavegacion();

  import { onMount, untrack, type Snippet } from 'svelte';
  import { chats, recordarPestana } from '$lib/estado';
  import type { ObjetivoPersistente, DiffArchivoFase } from '$lib/servicios/objetivos';
  import { agruparArchivos, esBinario, esImagen, indexarComentarios, miniaturaSvg, borradorComentarios, type ComentarioDiff } from './diffModelo';
  import { crearLectorDiff, leerCambiosCorrida } from './diffServicio';
  import ArchivoDiff from './ArchivoDiff.svelte';
  import { claveBorrador } from '$lib/estado/chats.svelte';

  let { objetivo, repo = '', faseInicial, selector, alPasarComentarios }: { objetivo: ObjetivoPersistente; repo?: string; faseInicial?: string | null; selector?: Snippet; alPasarComentarios: () => void } = $props();
  const lector = crearLectorDiff();
  const terminado = $derived(objetivo.tareas.length > 0 && objetivo.tareas.every(f => f.estado === 'verificada'));
  let mostrarEntrega = $state(false);
  let alcance = $state<Alcance>('fase');
  let anteriores = $state.raw<Set<string>>();
  let leyendoAprobacion = $state(false);
  let errorAprobacion = $state(false);
  const faseActual = $derived(objetivo.tareas.find(f => f.id === faseInicial)
    ?? objetivo.tareas.find(f => f.id === decisionTarea(objetivo)?.id || f.estado === 'en_curso')
    ?? [...objetivo.tareas].reverse().find(f => f.mision || f.historial_misiones?.length));
  const ids = $derived(alcance === 'fase' ? misionesDeFases(faseActual ? [faseActual] : [])
    : misionesDeFases(objetivo.tareas).filter(id => alcance === 'todo' || anteriores && !anteriores.has(id)));

  async function cambiarAlcance(valor: Alcance) {
    alcance = valor;
    seleccion = '';
    if (valor !== 'aprobacion') return;
    leyendoAprobacion = true; errorAprobacion = false; anteriores = undefined;
    try { anteriores = misionesAntesDeAprobar(await servicioObjetivos.eventos(objetivo.id)); }
    catch { errorAprobacion = true; }
    finally { leyendoAprobacion = false; }
  }

  let diffs = $state<{ corrida: string; archivos: DiffArchivoFase[] }[]>([]);
  const idsPendientes = $derived(ids.filter((id) => !diffs.some((d) => d.corrida === id)));
  let comentarios = $state<ComentarioDiff[]>([]);
  let abierto = $state('');
  let texto = $state('');
  let cargando = $state(false);
  let error = $state('');
  let sinEvidencia = $state(false);
  const clave = $derived(`castor:diff-comentarios:${objetivo.id}`);
  const pendientes = $derived(comentarios.filter((c) => !c.resuelto));
  const indiceComentarios = $derived(indexarComentarios(comentarios));
  const archivos = $derived(diffs.filter(d => ids.includes(d.corrida)).flatMap(({ corrida, archivos }) => archivos.map(archivo => ({
    ...archivo, id: `${corrida}:${archivo.path}`, corrida,
  }))));
  type Archivo = (typeof archivos)[number];
  const grupos = $derived(agruparArchivos(archivos));
  const miniaturas = $derived(new Map(grupos.imagenes.map(archivo => [archivo.id, miniaturaSvg(archivo)])));
  let verGenerados = $state(false);
  let seleccion = $state('');
  let fundir = $state(false);
  const visibles = $derived([
    ...grupos.carpetas.flatMap(([, grupo]) => grupo), ...grupos.imagenes, ...(verGenerados ? grupos.generados : []),
  ]);
  const archivoActivo = $derived(archivos.find(archivo => archivo.id === seleccion) ?? visibles[0]);
  const totales = $derived(archivos.reduce((total, archivo) => ({
    mas: total.mas + archivo.added_lines, menos: total.menos + archivo.removed_lines,
  }), { mas: 0, menos: 0 }));
  const frecuencia = $derived(archivos.reduce((cuenta, archivo) =>
    cuenta.set(archivo.path, (cuenta.get(archivo.path) ?? 0) + 1), new Map<string, number>()));

  function elegir(archivo: Archivo, animar: boolean) {
    fundir = animar && !!archivoActivo;
    seleccion = archivo.id;
  }

  function mover(evento: KeyboardEvent) {
    if (evento.altKey || evento.metaKey || evento.ctrlKey || !(evento.currentTarget instanceof HTMLButtonElement)) return;
    const direccion = ['j', 'ArrowDown'].includes(evento.key) ? 1 : ['k', 'ArrowUp'].includes(evento.key) ? -1 : 0;
    if (!direccion) return;
    evento.preventDefault();
    const actual = evento.currentTarget;
    const lista = Array.from(actual.closest('nav')?.querySelectorAll<HTMLButtonElement>('button[data-archivo]') ?? []);
    const siguiente = Math.max(0, Math.min(lista.length - 1, lista.indexOf(actual) + direccion));
    const boton = lista[siguiente];
    if (!boton || boton === actual) return;
    elegir(visibles[siguiente], false);
    boton.focus();
  }

  function guardar(lista = comentarios) {
    try { localStorage.setItem(clave, JSON.stringify($state.snapshot(lista))); return true; }
    catch { error = 'No se pudieron guardar los comentarios en este dispositivo.'; return false; }
  }
  let vigente = true;
  async function cargarCambios() {
    if (cargando || !idsPendientes.length) return;
    cargando = true;
    error = '';
    try {
      while (vigente && idsPendientes.length) {
        const corrida = idsPendientes[0];
        const resultado = await leerCambiosCorrida(corrida, nav.proyecto ?? '');
        if (!vigente) return;
        diffs = [...diffs, { corrida, archivos: resultado.archivos }];
        sinEvidencia ||= resultado.sinEvidencia;
      }
    } catch (e) { if (vigente) error = e instanceof Error ? e.message : String(e); }
    finally { if (vigente) cargando = false; }
  }

  const corridas = $derived(ids.join('|'));
  $effect(() => { void corridas; untrack(() => void cargarCambios()); });

  onMount(() => {
    try { comentarios = JSON.parse(localStorage.getItem(clave) ?? '[]'); } catch { comentarios = []; }
    return () => { vigente = false; lector.cerrar(); };
  });
  function comentar(archivo: string, ancla: string) {
    if (!texto.trim()) return;
    const id = crypto.randomUUID();
    const nuevos = [...comentarios, { id, archivo, ancla, texto: texto.trim(), resuelto: false }];
    if (!guardar(nuevos)) return;
    comentarios = nuevos;
    abierto = ''; texto = '';
    return id;
  }
  function resolver(id: string) { comentarios = comentarios.map((c) => c.id === id ? { ...c, resuelto: !c.resuelto } : c); guardar(); }
  function enviar() {
    if (!nav.proyecto || !pendientes.length) return;
    chats.borradores[claveBorrador(nav.proyecto, nav.tarea)] = borradorComentarios(objetivo.titulo, comentarios);
    alPasarComentarios();
    irPestana('chat');
    recordarPestana(objetivo.id, 'chat');
  }
</script>

{#snippet fila(archivo: Archivo, rutaCompleta: boolean)}
  {@const estado = estadoDelParche(archivo.patch)}
  <li>
    <button type="button" data-archivo class="archivo" aria-current={archivoActivo?.id === archivo.id ? 'true' : undefined}
      title={`${archivo.path} · Corrida ${archivo.corrida}`} onkeydown={mover} onclick={(evento) => { evento.currentTarget.focus(); elegir(archivo, evento.detail > 0); }}>
      {#if miniaturas.get(archivo.id)}<img class="miniatura" src={miniaturas.get(archivo.id)} alt="" loading="lazy" />{/if}
      <span class="nombre">{rutaCompleta ? archivo.path : archivo.path.split('/').at(-1)}</span>
      {#if (frecuencia.get(archivo.path) ?? 0) > 1}<small>Corrida {archivo.corrida}</small>{/if}
      <small>{estado === 'Modificado' ? '' : `${estado} `}{#if archivo.added_lines || archivo.removed_lines}+{archivo.added_lines} −{archivo.removed_lines}{/if}</small>
    </button>
  </li>
{/snippet}

<section class="codigo-proyecto" aria-label="Cambios de la tarea">
  <aside class="arbol-codigo">
    <div class="alto-codigo">{@render selector?.()}</div>
    <span class="elige">
      <select aria-label="Alcance de los cambios" value={alcance} onchange={(e) => cambiarAlcance(e.currentTarget.value as Alcance)}>
        <option value="fase">Esta fase</option><option value="aprobacion">Desde la última aprobación</option><option value="todo">Todo</option>
      </select><Icono nombre="abajo" />
    </span>
    {#if archivos.length}
      <p class="total-codigo">{archivos.length} {archivos.length === 1 ? 'archivo' : 'archivos'} · +{totales.mas} −{totales.menos}</p>
      <nav aria-label="Archivos modificados">
        {#each grupos.carpetas as [carpeta, grupo] (carpeta)}
          <h4>{carpeta || 'Raíz'}</h4>
          <ul>{#each grupo as archivo (archivo.id)}{@render fila(archivo, false)}{/each}</ul>
        {/each}
        {#if grupos.imagenes.length}
          <h4>Imágenes</h4>
          <ul>{#each grupos.imagenes as archivo (archivo.id)}{@render fila(archivo, true)}{/each}</ul>
        {/if}
        {#if grupos.generados.length}
          <button class="archivo generados" type="button" aria-expanded={verGenerados} onclick={() => verGenerados = !verGenerados}>
            <span class="nombre">Generados</span><small>{grupos.generados.length}</small><Icono nombre={verGenerados ? 'menos' : 'mas'} />
          </button>
          {#if verGenerados}<ul>{#each grupos.generados as archivo (archivo.id)}{@render fila(archivo, true)}{/each}</ul>{/if}
        {/if}
      </nav>
    {/if}
  </aside>
  <section class="lee-codigo" aria-label="Contenido">
    <header class="cabecera-codigo">
      <h2>{archivoActivo?.path ?? ''}</h2>
      {#if pendientes.length}
        <button type="button" class="control-vista fantasma" title="Abre un borrador en Chat." onclick={enviar}>Pasar comentarios al chat ({pendientes.length})</button>
      {/if}
      {#if terminado && !mostrarEntrega}
        <button type="button" class="control-vista primaria-vista" use:relleno title="Subir rama y abrir PR" aria-expanded="false" onclick={() => mostrarEntrega = true}>Abrir PR</button>
      {:else}
        <button type="button" class="control-vista" title="Subir rama y abrir PR" aria-expanded={mostrarEntrega} onclick={() => mostrarEntrega = !mostrarEntrega}>{mostrarEntrega ? 'Cerrar PR' : 'Abrir PR'}</button>
      {/if}
    </header>
    {#if mostrarEntrega}
      {#await import('./EntregaPR.svelte')}<p role="status">Abriendo entrega…</p>
      {:then modulo}<modulo.default {objetivo} />
      {:catch}<p role="alert">No se pudo abrir la entrega. Cerrala y volvé a abrirla.</p>{/await}
    {/if}
    {#if alcance === 'aprobacion'}
      {#if leyendoAprobacion}<p role="status">Buscando la última aprobación…</p>
      {:else if errorAprobacion}<p role="alert">No se pudo consultar la última aprobación. <button type="button" class="control-vista" onclick={() => cambiarAlcance('aprobacion')}>Reintentar</button></p>
      {:else if !anteriores}<p>No hay una aprobación registrada con la que comparar.</p>{/if}
    {/if}
    {#if error}
      <div class="nota-codigo error" role="alert">
        No se pudieron leer todos los cambios. {falloTrazaLegible(error)}
        {#if idsPendientes.length}<button type="button" class="control-vista" onclick={cargarCambios}>Reintentar</button>{/if}
      </div>
    {:else if sinEvidencia}<p role="status">Una o más corridas todavía no tienen sus cambios guardados.</p>{/if}
    {#if cargando}<p role="status">Cargando cambios…</p>{/if}
    {#if archivos.length}
      {#key archivoActivo?.id}
        <div class="detalle-archivo" in:entrada={{ vars: { opacidad: 0 }, dur: duraciones.rapido, habilitado: () => fundir }}>
          {#if archivoActivo}
            {@const archivo = archivoActivo}
            {@const fase = objetivo.tareas.find(f => misionesDeFases([f]).includes(archivo.corrida))}
            {@const base = fase?.mision === archivo.corrida ? fase.variantes?.[0]?.manifiesto.project : undefined}
            {@const antes = estadoDelParche(archivo.patch) !== 'Nuevo' && base && typeof base === 'object' && 'base_commit' in base && typeof base.base_commit === 'string' ? base.base_commit : undefined}
            {@const despues = estadoDelParche(archivo.patch) !== 'Borrado' && fase?.mision === archivo.corrida ? fase?.commit_fase ?? undefined : undefined}
            {#if repo && (antes || despues) && (esImagen(archivo.path) || esBinario(archivo))}
              <VistaArchivoBinario {repo} ruta={archivo.path} {antes} {despues} />
            {:else if miniaturas.get(archivo.id)}
              <img class="vista-imagen" src={miniaturas.get(archivo.id)} alt={archivo.path} />
            {/if}
            {#if esBinario(archivo)}
              {#if !antes && !despues}<p class="nota-codigo">Las versiones de este archivo no están registradas en Git.</p>{/if}
            {:else}
              <ArchivoDiff {archivo} ruta={archivo.id} comentarios={indiceComentarios.get(archivo.id)} leer={lector.leer}
                bind:abierto bind:texto comentar={(ancla) => comentar(archivo.id, ancla)} {resolver} />
            {/if}
          {:else}<p class="nota-codigo">Abrí Generados y elegí un archivo.</p>{/if}
        </div>
      {/key}
    {:else if !cargando && !error && !idsPendientes.length && !(alcance === 'aprobacion' && !anteriores)}
      <div class="centro-codigo"><h2>Todavía no hay cambios</h2><p>Aparecen acá cuando una fase termina y Quimera guarda lo que cambió.</p></div>
    {/if}
  </section>
</section>

<style>
  .detalle-archivo { min-width:0; }
  .miniatura { flex:none; width:24px; height:24px; object-fit:contain; }
  .generados :global(.ic) { flex:none; color:var(--txt2); }
  .vista-imagen { display:block; max-width:min(100%, 20rem); max-height:12rem; margin:0 0 12px; object-fit:contain; }
</style>
