<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irPestana, nav } = usarNavegacion();

  import { onMount } from 'svelte';
  import { chats, recordarPestana } from '$lib/estado';
  import type { ObjetivoPersistente, DiffArchivoFase } from '$lib/servicios/objetivos';
  import { indexarComentarios, borradorComentarios, type ComentarioDiff } from './diffModelo';
  import { crearLectorDiff, leerCambiosCorrida } from './diffServicio';
  import ArchivoDiff from './ArchivoDiff.svelte';
  import { claveBorrador } from '$lib/estado/chats.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  const lector = crearLectorDiff();
  let mostrarEntrega = $state(false);
  const ids = $derived([...new Set(objetivo.tareas.flatMap((t) => [...(t.historial_misiones ?? []), t.mision].filter((x): x is string => !!x)))]);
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
  const totalArchivos = $derived(diffs.reduce((n, d) => n + d.archivos.length, 0));

  function guardar() { try { localStorage.setItem(clave, JSON.stringify($state.snapshot(comentarios))); } catch { error = 'No se pudieron guardar los comentarios en este dispositivo.'; } }
  let vigente = true;
  async function cargarSiguiente() {
    if (cargando || !idsPendientes.length) return;
    cargando = true; error = '';
    const corrida = idsPendientes[0];
    try {
      const resultado = await leerCambiosCorrida(corrida, nav.proyecto ?? '');
      if (!vigente) return;
      diffs = [...diffs, { corrida, archivos: resultado.archivos }];
      sinEvidencia ||= resultado.sinEvidencia;
    } catch (e) { if (vigente) error = e instanceof Error ? e.message : String(e); }
    finally { if (vigente) cargando = false; }
  }
  onMount(() => {
    try { comentarios = JSON.parse(localStorage.getItem(clave) ?? '[]'); } catch { comentarios = []; }
    void cargarSiguiente();
    return () => { vigente = false; lector.cerrar(); };
  });
  function comentar(archivo: string, ancla: string) {
    if (!texto.trim()) return;
    comentarios = [...comentarios, { id: crypto.randomUUID(), archivo, ancla, texto: texto.trim(), resuelto: false }];
    abierto = ''; texto = ''; guardar();
  }
  function resolver(id: string) { comentarios = comentarios.map((c) => c.id === id ? { ...c, resuelto: !c.resuelto } : c); guardar(); }
  function enviar() {
    if (!nav.proyecto || !pendientes.length) return;
    chats.borradores[claveBorrador(nav.proyecto, nav.tarea)] = borradorComentarios(objetivo.titulo, comentarios);
    irPestana('chat');
    recordarPestana(objetivo.id, 'chat');
  }
</script>

<section class="diff" aria-label="Cambios de la tarea">
  <BarraAcciones etiqueta="Acciones de cambios">
    <p class="ayuda">{totalArchivos ? `${totalArchivos} ${totalArchivos === 1 ? 'archivo cargado' : 'archivos cargados'} · ` : ''}Pulsa + en una línea para comentarla.</p>
    {#snippet acciones()}
      <button class="b primario" disabled={!pendientes.length} title={pendientes.length ? 'Abre un borrador en Chat. No se envía ni gasta cuota hasta que pulses Continuar allí.' : 'Primero comenta al menos una línea'} onclick={enviar}>
        Pasar {pendientes.length || ''} {pendientes.length === 1 ? 'comentario' : 'comentarios'} al chat
      </button>
      <button class="b fantasma" aria-expanded={mostrarEntrega} onclick={() => mostrarEntrega = !mostrarEntrega}>Subir rama y abrir PR</button>
    {/snippet}
  </BarraAcciones>
    {#if mostrarEntrega}
      <div transition:suave>
      {#await import('./EntregaPR.svelte')}<p role="status">Abriendo entrega…</p>
      {:then modulo}<modulo.default {objetivo} />
      {:catch}<p transition:suave|global role="alert">No se pudo abrir la entrega. Cierra y vuelve a desplegarla.</p>{/await}
      </div>
    {/if}
  {#if error}
    <EstadoVacio tipo="error" titulo="No se pudieron leer los cambios" detalle="El motor no respondió. Revisa que la app de escritorio esté abierta.">
      <details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details>
    </EstadoVacio>
  {/if}
  {#if sinEvidencia && !error}<p class="nota" role="status">Una o más corridas todavía no tienen evidencia disponible.</p>{/if}
  {#if cargando}<EstadoVacio tipo="cargando" titulo="Cargando cambios…" />{/if}
  {#each diffs as corrida (corrida.corrida)}
    {#each corrida.archivos as archivo (`${corrida.corrida}:${archivo.path}`)}
      {@const ruta = `${corrida.corrida}:${archivo.path}`}
      <ArchivoDiff {archivo} {ruta} comentarios={indiceComentarios.get(ruta)} leer={lector.leer}
        bind:abierto bind:texto comentar={(ancla) => comentar(ruta, ancla)} {resolver} />
    {/each}
  {/each}
  {#if idsPendientes.length}<button class="b fantasma" disabled={cargando} onclick={cargarSiguiente}>{error ? 'Reintentar corrida' : `Cargar siguiente corrida (${idsPendientes.length} pendientes)`}</button>{/if}
  {#if !cargando && !error && !totalArchivos && !idsPendientes.length}<EstadoVacio icono="check" titulo="Todavía no hay cambios de código" detalle="Aparecen aquí cuando una fase termina y Fiber guarda su diff." />{/if}
</section>

<style>
  .nota { margin: 0; padding: 10px 12px; border-radius: 8px; color: var(--txt2); background: var(--panel-2); font-size: 0.8125rem; }
  .diff{display:grid;gap:12px;max-width:1120px;min-width:0}
  .ayuda { margin:0; }
  pre { max-width:100%; white-space:pre-wrap; overflow-wrap:anywhere; }
</style>
