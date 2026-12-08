<script lang="ts">
  import { estadoDelParche, misionesDeFases, misionesAntesDeAprobar, type Alcance } from './alcanceCambiosModelo';
  import { decisionTarea } from './tareaInterior';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import VistaArchivoBinario from '../inspector/VistaArchivoBinario.svelte';
  import { duraciones, entrada, relleno, segmentado } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { plegable } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irPestana, nav } = usarNavegacion();

  import { onMount, untrack } from 'svelte';
  import { chats, recordarPestana } from '$lib/estado';
  import type { ObjetivoPersistente, DiffArchivoFase } from '$lib/servicios/objetivos';
  import { agruparArchivos, esBinario, esImagen, indexarComentarios, miniaturaSvg, borradorComentarios, type ComentarioDiff } from './diffModelo';
  import { crearLectorDiff, leerCambiosCorrida } from './diffServicio';
  import ArchivoDiff from './ArchivoDiff.svelte';
  import { claveBorrador } from '$lib/estado/chats.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';

  let { objetivo, repo = '', faseInicial, alPasarComentarios }: { objetivo: ObjetivoPersistente; repo?: string; faseInicial?: string | null; alPasarComentarios: () => void } = $props();
  const lector = crearLectorDiff();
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
  {@const binario = esBinario(archivo)}
  <li>
    <button type="button" data-archivo class="fila-vista archivo" aria-current={archivoActivo?.id === archivo.id ? 'true' : undefined}
      title={`${archivo.path} · Corrida ${archivo.corrida}`} onkeydown={mover} onclick={(evento) => { evento.currentTarget.focus(); elegir(archivo, evento.detail > 0); }}>
      {#if miniaturas.get(archivo.id)}
        <img class="miniatura" src={miniaturas.get(archivo.id)} alt="" loading="lazy" />
      {:else}
        <Icono nombre={esImagen(archivo.path) ? 'imagen' : binario ? 'adjunto' : 'codigo'} />
      {/if}
      <span class="nombre">
        <span>{rutaCompleta ? archivo.path : archivo.path.split('/').at(-1)}</span>
        <small>{estadoDelParche(archivo.patch)}</small>
        {#if (frecuencia.get(archivo.path) ?? 0) > 1}<small>Corrida {archivo.corrida}</small>{/if}
      </span>
      {#if !binario && (!esImagen(archivo.path) || archivo.added_lines || archivo.removed_lines)}
        <span class="sumas">+{archivo.added_lines}</span>
      {/if}
    </button>
  </li>
{/snippet}

<section class="diff" aria-label="Cambios de la tarea">
  <header class="barra-cambios">
    <div class="segmentado-vista" role="group" aria-label="Alcance de cambios" use:segmentado={{ valor: alcance, rapido: true }}>
      <button aria-pressed={alcance === 'fase'} onclick={() => cambiarAlcance('fase')}>Esta fase</button>
      <button aria-pressed={alcance === 'aprobacion'} onclick={() => cambiarAlcance('aprobacion')}>Desde la última aprobación</button>
      <button aria-pressed={alcance === 'todo'} onclick={() => cambiarAlcance('todo')}>Todo</button>
    </div>
    <h3>{archivos.length} {archivos.length === 1 ? 'archivo' : 'archivos'} <span>· <b class="sumas">+{totales.mas}</b> <b class="restas">−{totales.menos}</b></span></h3>
    <button class="control-vista" disabled={!pendientes.length}
      title={pendientes.length ? 'Abre un borrador en Chat.' : 'Comenta una línea para habilitar esta acción.'} onclick={enviar}>
      Pasar comentarios al chat{pendientes.length ? ` (${pendientes.length})` : ''}
    </button>
    <button class="control-vista primaria-vista" use:relleno title="Subir rama y abrir PR" aria-expanded={mostrarEntrega}
      onclick={() => mostrarEntrega = !mostrarEntrega}><EtiquetaRodante>Abrir PR</EtiquetaRodante></button>
  </header>
  {#if mostrarEntrega}
    <div class="entrega">
      {#await import('./EntregaPR.svelte')}<p role="status">Abriendo entrega…</p>
      {:then modulo}<modulo.default {objetivo} />
      {:catch}<p role="alert">No se pudo abrir la entrega. Cierra y vuelve a abrirla.</p>{/await}
    </div>
  {/if}
  {#if alcance === 'aprobacion'}
    {#if leyendoAprobacion}<p role="status">Consultando la bitácora de aprobaciones…</p>
    {:else if errorAprobacion}<p role="alert">No se pudo consultar la última aprobación. <button class="control-vista" onclick={() => cambiarAlcance('aprobacion')}>Reintentar</button></p>
    {:else if !anteriores}<p>No hay una aprobación registrada con la que comparar.</p>{/if}
  {/if}
  {#if error}
    <div class="nota" role="alert">
      No se pudieron leer todos los cambios.
      {#if idsPendientes.length}<button class="control-vista" onclick={cargarCambios}>Reintentar</button>{/if}
      <details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details>
    </div>
  {:else if sinEvidencia}<p class="nota" role="status">Una o más corridas todavía no tienen evidencia disponible.</p>{/if}
  {#if cargando}<p class="nota" role="status">Cargando cambios…</p>{/if}
  {#if archivos.length}
    <div class="columnas">
      <nav class="lista-archivos desplazable-vista" aria-label="Archivos modificados">
        {#each grupos.carpetas as [carpeta, grupo] (carpeta)}
          <div class="grupo"><h4>{carpeta || 'Raíz'}</h4>
            <ul>{#each grupo as archivo (archivo.id)}{@render fila(archivo, false)}{/each}</ul>
          </div>
        {/each}
        {#if grupos.imagenes.length}
          <div class="grupo"><h4>Imágenes</h4>
            <ul>{#each grupos.imagenes as archivo (archivo.id)}{@render fila(archivo, true)}{/each}</ul>
          </div>
        {/if}
        {#if grupos.generados.length}
          <div class="grupo">
            <button class="generados control-vista" type="button" aria-expanded={verGenerados} onclick={() => verGenerados = !verGenerados}>
              <Icono nombre={verGenerados ? 'menos' : 'mas'} /> Generados <span>{grupos.generados.length}</span>
            </button>
            {#if verGenerados}
              <ul>{#each grupos.generados as archivo (archivo.id)}{@render fila(archivo, true)}{/each}</ul>
            {/if}
          </div>
        {/if}
      </nav>
      {#key archivoActivo?.id}
        <div class="detalle-archivo desplazable-vista" in:entrada={{ vars: { opacidad: 0 }, dur: duraciones.rapido, habilitado: () => fundir }}>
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
              <div class="vista-binaria">
                <h3><Icono nombre={esImagen(archivo.path) ? 'imagen' : 'adjunto'} /> <code>{archivo.path}</code></h3>
                {#if !antes && !despues}<p>Las versiones del archivo no están registradas en Git.</p>{/if}
              </div>
            {:else}
              <ArchivoDiff {archivo} ruta={archivo.id} comentarios={indiceComentarios.get(archivo.id)} leer={lector.leer}
                bind:abierto bind:texto comentar={(ancla) => comentar(archivo.id, ancla)} {resolver} />
            {/if}
          {:else}<p class="nota">Abre Generados y elige un archivo.</p>{/if}
        </div>
      {/key}
    </div>
  {:else if !cargando && !error && !idsPendientes.length}
    <EstadoVacio icono="check" titulo="Todavía no hay cambios de código" detalle="Aparecen aquí cuando una fase termina y Fiber guarda su diff." />
  {/if}
</section>

<style>
  .diff { display:flex; flex-direction:column; height:100%; min-height:0; min-width:0; }
  .barra-cambios { display:flex; align-items:center; flex-wrap:wrap; gap:5px 8px; padding:8px 12px; border-bottom:1px solid var(--borde-vista); }
  h3 { margin:0; font-size:var(--f-base); }
  .barra-cambios h3 { flex:1 1 auto; }
  .barra-cambios h3 span { color:var(--txt2); font-size:var(--f-sec); }
  .columnas { flex:1; min-height:0; display:grid; grid-template-columns:min(240px, 42%) minmax(0,1fr); }
  .lista-archivos { padding-inline:6px; background:var(--lateral-vista); border-inline-end:1px solid var(--borde-vista); }
  .grupo { margin:0; padding-block:6px; border-bottom:1px solid var(--borde-vista); }
  h4, summary, .generados { margin:0; padding:5px 7px; overflow-wrap:anywhere; color:var(--txt2); font-size:var(--f-etiqueta); font-weight:650; }
  summary { cursor:default; }
  .generados { width:100%; justify-content:flex-start; }
  .generados span { margin-inline-start:auto; color:var(--txt3); }
  ul { list-style:none; margin:0; padding:0; }
  .archivo { display:flex; align-items:center; gap:7px; min-height:32px; width:100%; min-width:0; padding:4px 7px; text-align:start; border-radius:var(--r-sm); }
  .archivo :global(.ic) { flex:none; color:var(--txt2); }
  .miniatura { flex:none; width:24px; height:24px; object-fit:contain; }
  .nombre { flex:1; min-width:0; font-size:var(--f-sec); }
  .nombre > span, small { display:block; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  small { color:var(--txt2); }
  .sumas, .restas { flex:none; font-size:var(--f-etiqueta); font-weight:600; font-variant-numeric:tabular-nums; }
  .sumas { color:var(--ok); }
  .restas { color:var(--rojo); }
  .detalle-archivo { padding-inline:12px; padding-block-start:10px; }
  .vista-imagen { display:block; max-width:min(100%, 20rem); max-height:12rem; margin:0 auto 12px; object-fit:contain; }
  .vista-binaria h3 { display:flex; gap:6px; align-items:center; overflow-wrap:anywhere; }
  .vista-binaria p, .nota { color:var(--txt2); font-size:var(--f-sec); }
  .nota { margin:0; padding:6px 12px; }
  .entrega { max-height:min(45%, 20rem); overflow:auto; padding:8px 12px; }
  pre { white-space:pre-wrap; overflow-wrap:anywhere; }
  @media (any-pointer:coarse) { .archivo { min-height:44px; } }
</style>
