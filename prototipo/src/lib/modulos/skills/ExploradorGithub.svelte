<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { categorias, type Vista, type Repositorio } from './modelo';
  import { servicioSkills, abrirRepositorio, type Resultado } from './servicio';

  const vistas: { id: Vista; nombre: string }[] = [
    { id: 'recientes', nombre: 'Recientes destacados' },
    { id: 'estrellas', nombre: 'Más estrellas' },
    { id: 'categoria', nombre: 'Por categoría' },
    { id: 'busqueda', nombre: 'Búsqueda' },
  ];

  let vista = $state<Vista>('recientes');
  let categoria = $state<string>(categorias[0].id);
  let texto = $state('');
  let resultado = $state<Resultado | null>(null);
  let error = $state('');
  let cargando = $state(false);
  let sinConexion = $state(false);
  let control: AbortController | undefined;
  let turno = 0;

  const fecha = (valor: string) => new Date(valor).toLocaleDateString('es', { dateStyle: 'medium' });

  async function consultar() {
    const actual = ++turno;
    control?.abort();
    control = new AbortController();
    cargando = true;
    error = '';
    try {
      const datos = await servicioSkills().consultar({ vista, categoria, texto }, control.signal);
      if (actual === turno) resultado = datos;
    } catch (e) {
      if (actual === turno) error = e instanceof Error ? e.message : 'No se pudo consultar GitHub.';
    } finally {
      if (actual === turno) cargando = false;
    }
  }

  function cambiar(id: Vista) {
    ++turno;
    control?.abort();
    vista = id;
    resultado = null;
    error = '';
    cargando = false;
    if (id !== 'busqueda') void consultar();
  }

  async function abrir(repo: Repositorio) {
    try {
      await abrirRepositorio(repo);
    } catch {
      error = 'No se pudo abrir el navegador del sistema. Revisa el navegador predeterminado e intenta de nuevo.';
    }
  }

  onMount(() => {
    const red = () => { sinConexion = !navigator.onLine; };
    red();
    window.addEventListener('online', red);
    window.addEventListener('offline', red);
    void consultar();
    return () => {
      ++turno;
      control?.abort();
      window.removeEventListener('online', red);
      window.removeEventListener('offline', red);
    };
  });
</script>

<section class="github" aria-label="Explorador de GitHub">
  <p>Explora repositorios públicos de GitHub. Código de terceros sin revisar; las estrellas no garantizan su seguridad.</p>
  <nav aria-label="Vistas de repositorios">
    {#each vistas as opcion (opcion.id)}
      <button class="b" disabled={cargando} aria-pressed={vista === opcion.id} onclick={() => cambiar(opcion.id)}>
        {opcion.nombre}
      </button>
    {/each}
  </nav>
  {#if vista === 'recientes'}
    <p>Actualizados en los últimos 7 días, ordenados por estrellas totales. GitHub no informa estrellas ganadas hoy.</p>
  {:else if vista === 'estrellas'}
    <p>Más estrellas totales entre los temas de skills, plugins de Claude, agentes, Codex y MCP.</p>
  {:else if vista === 'categoria'}
    <label>
      Categoría
      <select class="inp" disabled={cargando} bind:value={categoria} onchange={() => { resultado = null; void consultar(); }}>
        {#each categorias as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}
      </select>
    </label>
  {:else}
    <form onsubmit={e => { e.preventDefault(); resultado = null; void consultar(); }}>
      <label>
        Buscar repositorios públicos
        <input class="inp" bind:value={texto} maxlength="80" required placeholder="Nombre o descripción" aria-describedby="privacidad-skills" />
      </label>
      <button class="b" disabled={cargando || !texto.trim()}>Buscar</button>
    </form>
    <p id="privacidad-skills">Al pulsar Buscar, solo estas palabras se envían a GitHub. No incluyas información privada. La búsqueda abarca todos los repositorios públicos.</p>
  {/if}
  <p class="limite">Solo exploración: hasta 30 resultados por consulta. Sin instalaciones ni ejecución.</p>
  <div class="estado" aria-live="polite" aria-atomic="true">
    {#if sinConexion}<p>Sin conexión. Puedes explorar los resultados guardados.</p>{/if}
    {#if cargando}<p role="status">Consultando GitHub…</p>{/if}
    {#if resultado}
      <p>{resultado.cache ? 'Caché local' : 'Datos de GitHub'} · Consulta del {fecha(new Date(resultado.fecha).toISOString())} a las {new Date(resultado.fecha).toLocaleTimeString('es')}. Caducidad: 1 hora.</p>
      {#if resultado.aviso}<p>{resultado.aviso}</p>{/if}
    {/if}
  </div>
  {#if error}<p transition:suave|global role="alert">{error}</p>{/if}
  {#if vista !== 'busqueda' || resultado || error}
    <button class="b actualizar" disabled={cargando} onclick={consultar}>Volver a consultar</button>
  {/if}
  {#if resultado}
    {#if !resultado.repos.length}<p>No se encontraron repositorios para esta consulta.</p>{/if}
    <div class="repositorios" aria-busy={cargando}>
      {#each resultado.repos as repo (`${repo.autor}/${repo.nombre}`)}
        <article>
          <h3>{repo.nombre}</h3>
          <p class="autor">{repo.autor}</p>
          <p>{repo.descripcion || 'Sin descripción.'}</p>
          <dl>
            <div><dt>Estrellas</dt><dd>{repo.estrellas.toLocaleString('es')}</dd></div>
            <div><dt>Licencia</dt><dd>{repo.licencia}</dd></div>
            <div><dt>Creado</dt><dd>{fecha(repo.creado)}</dd></div>
            <div><dt>Último cambio</dt><dd>{fecha(repo.actualizado)}</dd></div>
          </dl>
          <button class="b" onclick={() => abrir(repo)} aria-label={`Abrir ${repo.autor}/${repo.nombre} en el navegador`}>
            Abrir repositorio
          </button>
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .github { display: grid; gap: 1rem; min-width: 0; color: var(--txt); }
  h3, p, dl, dd { margin: 0; }
  h3 { font-size: 1.0625rem; overflow-wrap: anywhere; }
  p { color: var(--txt2); line-height: 1.55; overflow-wrap: anywhere; max-width: 75ch; }
  nav, form { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: end; }
  nav .b { white-space: normal; }
  nav [aria-pressed='true'] { background: var(--sel); color: var(--pri-t); border-color: var(--pri); }
  label { display: grid; gap: 0.375rem; font-size: var(--f-base); min-width: 0; }
  input, select { width: 100%; min-width: 0; }
  form label { flex: 1 1 15rem; }
  .limite, .estado, .autor { font-size: var(--f-sec); }
  .estado:empty { display: none; }
  .actualizar { justify-self: start; }
  .repositorios { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); gap: 0.75rem; }
  article { display: flex; flex-direction: column; gap: 0.75rem; padding: 1rem; background: var(--panel); border: 1px solid var(--linea); border-radius: var(--r-md); min-width: 0; }
  article .b { align-self: start; margin-top: auto; white-space: normal; }
  .autor { margin-top: -0.5rem; }
  dl { display: flex; flex-wrap: wrap; gap: 0.75rem 1rem; font-size: var(--f-sec); }
  dt { color: var(--txt2); }
  dd { overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
</style>
