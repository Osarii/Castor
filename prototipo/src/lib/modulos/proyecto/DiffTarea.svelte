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
  import Icono from '$lib/ui/Icono.svelte';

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
  <div class="publicacion">
    <button class="b fantasma" aria-expanded={mostrarEntrega} onclick={() => mostrarEntrega = !mostrarEntrega}>Subir rama y abrir PR</button>
    {#if mostrarEntrega}
      <div transition:suave>
      {#await import('./EntregaPR.svelte')}<p role="status">Abriendo entrega…</p>
      {:then modulo}<modulo.default {objetivo} />
      {:catch}<p transition:suave|global role="alert">No se pudo abrir la entrega. Cierra y vuelve a desplegarla.</p>{/await}
      </div>
    {/if}
  </div>
  <header class="cab">
    <div class="tx"><strong>Cambios</strong><span>{totalArchivos ? `${totalArchivos} ${totalArchivos === 1 ? 'archivo cargado' : 'archivos cargados'} · ` : ''}Pulsa + en una línea para comentarla.</span></div>
    <button class="b primario" disabled={!pendientes.length} title={pendientes.length ? 'Abre un borrador en Chat. No se envía ni gasta cuota hasta que pulses Continuar allí.' : 'Primero comenta al menos una línea'} onclick={enviar}>
      Pasar {pendientes.length || ''} {pendientes.length === 1 ? 'comentario' : 'comentarios'} al chat
    </button>
  </header>
  {#if error}
    <div transition:suave|global class="banda" role="alert"><Icono nombre="alerta" /><div class="tx"><strong>No se pudieron leer los cambios</strong><span>El motor no respondió. Revisa que la app de escritorio esté abierta.</span><details use:plegable><summary>Ver detalle</summary><pre>{error}</pre></details></div></div>
  {/if}
  {#if sinEvidencia && !error}<p class="nota" role="status">Una o más corridas todavía no tienen evidencia disponible.</p>{/if}
  {#if cargando}<div class="esqueleto" role="status" aria-label="Cargando cambios"><i></i><i></i><i></i></div>{/if}
  {#each diffs as corrida (corrida.corrida)}
    {#each corrida.archivos as archivo (`${corrida.corrida}:${archivo.path}`)}
      {@const ruta = `${corrida.corrida}:${archivo.path}`}
      <ArchivoDiff {archivo} {ruta} comentarios={indiceComentarios.get(ruta)} leer={lector.leer}
        bind:abierto bind:texto comentar={(ancla) => comentar(ruta, ancla)} {resolver} />
    {/each}
  {/each}
  {#if idsPendientes.length}<button class="b fantasma" disabled={cargando} onclick={cargarSiguiente}>{error ? 'Reintentar corrida' : `Cargar siguiente corrida (${idsPendientes.length} pendientes)`}</button>{/if}
  {#if !cargando && !error && !totalArchivos && !idsPendientes.length}<div class="vacio"><span class="circ"><Icono nombre="check" /></span><strong>Todavía no hay cambios de código</strong><p>Aparecen aquí cuando una fase termina y Fiber guarda su diff.</p></div>{/if}
</section>

<style>
  .nota { margin: 0; padding: 10px 12px; border-radius: 8px; color: var(--texto-2, inherit); background: var(--superficie-2, transparent); font-size: 0.8125rem; }
  .diff{display:grid;gap:12px;max-width:1120px;min-width:0}
  .cab{display:flex;align-items:center;justify-content:space-between;gap:12px}
  .cab .tx{display:grid;gap:1px;min-width:0}.cab .tx span{font-size: var(--f-sec);color:var(--txt3)}
  .publicacion{display:grid;gap:10px}.publicacion > button{justify-self:start}
  @container ventana (max-width:720px){.cab{flex-wrap:wrap}}
</style>
