<script lang="ts">
  import { onMount } from 'svelte';
  import BotonNuevo from '$lib/ui/botones/BotonNuevo.svelte';
  import { abrirTerminal } from '$lib/shell/escritorio.svelte';
  import { enTauri as esEntornoTauri } from '$lib/util/tauri';
  import {
    consultarEstadoDevtools, listarPullRequestsGitHub, listarRepositoriosGitHub, ejecutarColeccionPostman,
    type EstadoDevtools, type RepositorioGitHub, type PullRequestGitHub,
  } from './devtools';

  let { repo = '' }: { repo?: string } = $props();
  const enTauri = esEntornoTauri();
  let estado = $state<EstadoDevtools | null>(null);
  let repos = $state<RepositorioGitHub[]>([]);
  let pullRequests = $state<PullRequestGitHub[]>([]);
  let cargando = $state(false);
  let error = $state('');
  let aviso = $state('');
  let coleccion = $state('');

  onMount(() => { if (enTauri) void actualizar(); });

  async function actualizar() {
    cargando = true; error = '';
    try { estado = await consultarEstadoDevtools(); }
    catch (e) { error = mensaje(e, 'No se pudo consultar el estado de las herramientas.'); }
    finally { cargando = false; }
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
    if (!repo) { error = 'Abre un proyecto local antes de elegir una colección.'; return; }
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
    if (!confirm(`Postman ejecutará todas las solicitudes y scripts de «${nombre}». La colección puede enviar datos a los servicios configurados y modificar información remota. ¿Quieres continuar?`)) return;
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
      aviso = 'Se abrió la terminal del proyecto y se copió el comando de acceso. Pégalo allí para completar la autorización de GitHub.';
    } catch {
      abrirTerminal(repo ? { repo } : undefined);
      error = 'Se abrió la terminal. Ejecuta: gh auth login --web --git-protocol https';
    }
  }

  function mensaje(e: unknown, respaldo: string) {
    const texto = e instanceof Error ? e.message : String(e ?? '');
    return texto && texto.length < 240 && !/token|secret|api[_-]?key/i.test(texto) ? texto : respaldo;
  }
</script>

<section class="devtools" aria-label="Herramientas para desarrollar">
  <header>
    <div><p class="kicker">DESARROLLO</p><h2>Código y pruebas de API</h2>
      <p>Conecta tus repositorios y ejecuta pruebas de API desde el proyecto activo.</p>
    </div>
    <BotonNuevo onclick={actualizar} disabled={cargando}>Actualizar</BotonNuevo>
  </header>
  {#if !enTauri}<p class="nota">GitHub CLI y Postman CLI están disponibles en la aplicación de escritorio de Quimera.</p>{/if}

  <div class="grid">
    <article class="tool">
      <div class="identidad"><span class="marca github" aria-hidden="true">GH</span><div><h3>GitHub</h3><p>Repositorios y pull requests</p></div>
        <span class="estado" class:ok={estado?.github.conectado}>
          <i></i>{#if !estado}Consultando…{:else if !estado.github.disponible}Instala GitHub CLI{:else if estado.github.conectado}Conectado{:else}Inicia sesión{/if}
        </span>
      </div>
      {#if estado?.github.conectado}
        <BotonNuevo onclick={cargarGitHub} disabled={cargando}>Ver repositorios y pull requests</BotonNuevo>
        {#if repos.length}<ul>{#each repos as r (r.nameWithOwner)}<li><strong>{r.nameWithOwner}</strong>{#if r.isPrivate}<span>Privado</span>{/if}</li>{/each}</ul>{/if}
        {#if repo && !pullRequests.length && !cargando}<p class="nota">No hay pull requests abiertos para el proyecto activo.</p>{/if}
        {#if pullRequests.length}<ul aria-label="Pull requests del proyecto">{#each pullRequests as pr (pr.number)}<li><strong>#{pr.number} {pr.title}</strong><span>{pr.author.login}</span></li>{/each}</ul>{/if}
      {:else if estado?.github.disponible}
        <p class="nota">Quimera usa tu sesión segura de GitHub CLI; no copia ni guarda el token.</p>
        <div class="comando"><code>gh auth login --web --git-protocol https</code>
          <BotonNuevo variante="primario" onclick={conectarGitHub}>Conectar GitHub</BotonNuevo>
          <BotonNuevo onclick={actualizar} disabled={cargando}>Ya inicié sesión · actualizar</BotonNuevo>
        </div>
      {:else}<p class="nota">Instala GitHub CLI para consultar repositorios y pull requests desde aquí.</p>{/if}
    </article>

    <article class="tool">
      <div class="identidad"><span class="marca postman" aria-hidden="true">P</span><div><h3>Postman</h3><p>Pruebas de API locales</p></div>
        <span class="estado" class:ok={estado?.postman.disponible}><i></i>{!estado ? 'Consultando…' : estado.postman.disponible ? 'Disponible' : 'Instala Postman CLI'}</span>
      </div>
      <p class="nota">Selecciona una colección del proyecto. Quimera limita la lectura de archivos al repositorio y no publica el reporte de ejecución.</p>
      {#if coleccion}<p class="archivo" title={coleccion}>{coleccion.split(/[\\/]/).at(-1)}</p>{/if}
      <div class="acciones">
        <BotonNuevo onclick={elegirColeccion} disabled={!estado?.postman.disponible || cargando || !repo}>Elegir colección</BotonNuevo>
        <BotonNuevo variante="primario" onclick={ejecutar} disabled={!coleccion || cargando}>Ejecutar pruebas</BotonNuevo>
      </div>
    </article>
  </div>
  {#if cargando}<p role="status">Trabajando…</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if aviso}<p class="aviso" role="status">{aviso}</p>{/if}
</section>

<style>
  .devtools{display:grid;gap:12px;max-width:920px}.devtools header{display:flex;align-items:start;justify-content:space-between;gap:12px}.devtools header>div{display:grid;gap:5px}.kicker{margin:0;color:var(--pri-t);font-size:.7rem;font-weight:700;letter-spacing:.12em}.devtools h2,.devtools h3,.devtools p{margin:0}.devtools h2{font-size:1.15rem}.devtools header p:not(.kicker){color:var(--txt2);font-size:var(--f-sec)}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,330px),1fr));gap:10px}.tool{display:grid;align-content:start;gap:11px;min-width:0;padding:14px;border:1px solid var(--linea);border-radius:12px;background:var(--panel)}.identidad{display:grid;grid-template-columns:38px minmax(0,1fr) auto;align-items:center;gap:10px}.identidad h3{font-size:.95rem}.identidad p,.nota{color:var(--txt2);font-size:var(--f-sec);line-height:1.45}.marca{display:grid;place-items:center;width:38px;height:38px;border-radius:10px;font-weight:800}.github{background:var(--panel-2);color:var(--txt)}.postman{background:color-mix(in srgb,#f26b3a 17%,var(--panel));color:#e35b2c}.estado{display:flex;align-items:center;gap:6px;color:var(--txt3);font-size:.7rem;white-space:nowrap}.estado i{width:7px;height:7px;border-radius:50%;background:var(--txt3)}.estado.ok{color:var(--ok)}.estado.ok i{background:var(--ok)}.comando{display:grid;gap:9px}.comando code,.archivo{overflow:hidden;text-overflow:ellipsis;padding:8px;border-radius:8px;background:var(--panel-2);font-family:var(--font-mono,monospace);font-size:.75rem}.acciones{display:flex;flex-wrap:wrap;gap:8px}.tool ul{display:grid;gap:6px;margin:0;padding:0;list-style:none}.tool li{display:flex;justify-content:space-between;gap:10px;padding:7px 0;border-top:1px solid var(--linea);font-size:.78rem}.tool li strong{overflow:hidden;text-overflow:ellipsis}.tool li span{color:var(--txt2);white-space:nowrap}.error{color:var(--error,#b42318);font-size:var(--f-sec)}.aviso{color:var(--ok);font-size:var(--f-sec)}
  @media(max-width:520px){.devtools header{display:grid}.identidad{grid-template-columns:38px minmax(0,1fr)}.estado{grid-column:2}}
</style>
