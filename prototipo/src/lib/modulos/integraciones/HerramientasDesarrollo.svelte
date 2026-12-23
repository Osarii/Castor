<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import type { FilaComplemento, GrupoComplementos } from './IntegracionesPanel.svelte';
  import { abrirTerminal } from '$lib/shell/accionesSeccion';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import {
    consultarEstadoDevtools, listarPullRequestsGitHub, listarRepositoriosGitHub, ejecutarColeccionPostman,
    type EstadoDevtools, type RepositorioGitHub, type PullRequestGitHub,
  } from './devtools';

  let { repo = '', contenido }: { repo?: string; contenido: Snippet<[GrupoComplementos]> } = $props();
  const enTauri = esEntornoTauri();
  let estado = $state<EstadoDevtools | null>(null);
  let repos = $state<RepositorioGitHub[]>([]);
  let pullRequests = $state<PullRequestGitHub[]>([]);
  let cargando = $state(false);
  let error = $state(''), errorEstado = $state('');
  let consultandoEstado = $state(false);
  let aviso = $state('');
  let coleccion = $state('');

  const sinDato = $derived(consultandoEstado ? 'Consultando…' : enTauri ? 'Sin confirmar' : 'Disponible en escritorio');
  const filas = $derived<FilaComplemento[]>([
    { id: 'github', nombre: 'GitHub', icono: 'codigo', accion: estado?.github.disponible && !estado.github.conectado ? 'Conectar' : 'Abrir',
      estado: !estado ? sinDato : !estado.github.disponible ? 'Falta instalar GitHub CLI' : estado.github.conectado ? 'Conectado' : 'Falta iniciar sesión',
      atencion: !!estado && !estado.github.disponible },
    { id: 'postman', nombre: 'Postman', icono: 'herramienta', accion: 'Abrir',
      estado: !estado ? sinDato : estado.postman.disponible ? 'Disponible' : 'Falta instalar Postman CLI',
      atencion: !!estado && !estado.postman.disponible },
  ]);
  onMount(() => { if (enTauri) void actualizar(); });

  async function actualizar() {
    consultandoEstado = true; errorEstado = '';
    try { estado = await consultarEstadoDevtools(); }
    catch (e) { errorEstado = mensaje(e, 'No se pudo consultar el estado de las herramientas.'); }
    finally { consultandoEstado = false; }
  }

  async function cargarGitHub() {
    cargando = true; error = '';
    try {
      repos = await listarRepositoriosGitHub();
      if (repo) pullRequests = await listarPullRequestsGitHub(repo);
    } catch (e) { error = mensaje(e, 'No se pudo leer GitHub.'); }
    finally { cargando = false; }
  }

  async function elegirColeccion() {
    if (!repo) { error = 'Abrí un proyecto local antes de elegir una colección.'; return; }
    error = ''; aviso = '';
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const seleccion = await open({
        directory: false,
        multiple: false,
        defaultPath: repo,
        filters: [{ name: 'Colección Postman', extensions: ['json', 'yaml', 'yml'] }],
      });
      if (typeof seleccion === 'string') coleccion = seleccion;
    } catch (e) { error = mensaje(e, 'No se pudo abrir el selector de colecciones.'); }
  }

  async function ejecutar() {
    if (!repo || !coleccion || cargando) return;
    const nombre = coleccion.split(/[\\/]/).at(-1) ?? 'colección';
    if (!confirm(`Postman ejecutará todas las solicitudes y scripts de «${nombre}». La colección puede enviar datos a los servicios configurados y modificar información remota. ¿Querés continuar?`)) return;
    cargando = true; error = ''; aviso = '';
    try { aviso = await ejecutarColeccionPostman(repo, coleccion); }
    catch (e) { error = mensaje(e, 'La colección de Postman no pudo completarse.'); }
    finally { cargando = false; }
  }

  async function conectarGitHub() {
    error = '';
    try {
      await navigator.clipboard.writeText('gh auth login --web --git-protocol https');
      abrirTerminal(repo ? { repo } : undefined);
      aviso = 'Se abrió la terminal del proyecto y se copió el comando de acceso. Pegalo ahí para completar la autorización de GitHub.';
    } catch {
      abrirTerminal(repo ? { repo } : undefined);
      error = 'Se abrió la terminal. Ejecutá: gh auth login --web --git-protocol https';
    }
  }

  function mensaje(e: unknown, respaldo: string) {
    const texto = e instanceof Error ? e.message : String(e ?? '');
    return texto && texto.length < 240 && !/token|secret|api[_-]?key/i.test(texto) ? texto : respaldo;
  }
</script>

{#snippet detalle(id: string)}
  {#if id === 'github'}
    {#if estado?.github.conectado}
      <BotonPagina tamano="fila" variante="suave" onclick={cargarGitHub} disabled={cargando}>Ver repositorios y pull requests</BotonPagina>
      {#if repos.length}
        <ul aria-label="Repositorios">{#each repos as r (r.nameWithOwner)}
          <li><strong>{r.nameWithOwner}</strong>{#if r.isPrivate}<span>Privado</span>{/if}</li>
        {/each}</ul>
      {/if}
      {#if repo && !pullRequests.length && !cargando}<p>No hay pull requests abiertos para el proyecto activo.</p>{/if}
      {#if pullRequests.length}
        <ul aria-label="Pull requests del proyecto">{#each pullRequests as pr (pr.number)}
          <li><strong>#{pr.number} {pr.title}</strong><span>{pr.author.login}</span></li>
        {/each}</ul>
      {/if}
    {:else if estado?.github.disponible}
      <p>Quimera usa tu sesión de GitHub CLI. La credencial queda en GitHub CLI.</p>
      <code>gh auth login --web --git-protocol https</code>
      <div class="acciones">
        <BotonPagina tamano="fila" onclick={conectarGitHub}>Conectar GitHub</BotonPagina>
        <BotonPagina tamano="fila" variante="discreto" onclick={actualizar} disabled={consultandoEstado || cargando}>Ya inicié sesión · actualizar</BotonPagina>
      </div>
    {:else if estado}
      <p>Instalá GitHub CLI para ver repositorios y pull requests. Después actualizá el estado.</p>
    {:else}
      <p>{enTauri ? 'Actualizá el estado de GitHub.' : 'Abrí Quimera de escritorio para usar GitHub CLI.'}</p>
    {/if}
  {:else}
    {#if estado && !estado.postman.disponible}<p>Instalá Postman CLI y después actualizá el estado.</p>{/if}
    {#if !enTauri}<p>Abrí Quimera de escritorio para usar Postman CLI.</p>{/if}
    {#if !repo}<p>Abrí un proyecto local para elegir una colección.</p>{/if}
    <p>Elegí una colección del proyecto. Quimera lee archivos del repositorio y mantiene el reporte en este equipo.</p>
    {#if coleccion}<p title={coleccion}>{coleccion.split(/[\\/]/).at(-1)}</p>{/if}
    <div class="acciones">
      <BotonPagina tamano="fila" variante="suave" onclick={elegirColeccion} disabled={!estado?.postman.disponible || cargando || !repo}>Elegir colección</BotonPagina>
      <BotonPagina tamano="fila" onclick={ejecutar} disabled={!coleccion || cargando}>Ejecutar pruebas</BotonPagina>
    </div>
  {/if}
  {#if cargando}<p role="status">Trabajando…</p>{/if}
  {#if error}<p role="alert">{error} Si el problema sigue, actualizá el estado de la herramienta.</p>{/if}
  {#if aviso}<p role="status">{aviso}</p>{/if}
{/snippet}

{#snippet avisos()}
  {#if consultandoEstado}<p role="status">Consultando GitHub y Postman…</p>{/if}
  {#if errorEstado}<p role="alert">{errorEstado} Probá «Actualizar estado» de nuevo.</p>{/if}
{/snippet}

{@render contenido({ filas, detalle, actualizar, actualizando: consultandoEstado, avisos })}

<style>
  p, span, code { color:var(--txt2); margin:0; overflow-wrap:anywhere; }
  code { font-size:13px; user-select:text; }
  [role='alert'] { color:var(--hoy-rojo-texto); }
  .acciones { display:flex; flex-wrap:wrap; gap:6px; }
  ul { display:grid; gap:12px; margin:0; padding:0; list-style:none; }
  li { overflow-wrap:anywhere; }
  li span { margin-inline-start:8px; }
</style>
