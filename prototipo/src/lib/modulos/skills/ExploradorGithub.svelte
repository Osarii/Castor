<script lang="ts">
  import { contarValoresDistintos } from '$lib/ui/pagina/metricasHerramientasModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { categorias, type Vista, type Repositorio } from './modelo';
  import { servicioSkills, abrirRepositorio, type Resultado } from './servicio';
  import { limpiarErrorBiblioteca } from './catalogoServicio';

  const vistas: { id: Vista; nombre: string }[] = [
    { id: 'recientes', nombre: 'Recientes destacados' },
    { id: 'estrellas', nombre: 'Más estrellas' },
    { id: 'categoria', nombre: 'Por categoría' },
    { id: 'busqueda', nombre: 'Búsqueda' },
  ];

  let vista = $state<Vista>('recientes');
  let categoria = $state<string>(categorias[0].id);
  let texto = $state('');
  let buscador: HTMLInputElement;
  let resultado = $state<Resultado | null>(null);
  let error = $state('');
  let cargando = $state(false);
  let sinConexion = $state(false);
  let control: AbortController | undefined;
  let turno = 0;

  const fecha = (valor: string) => new Date(valor).toLocaleDateString('es-CR', { dateStyle: 'medium' });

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
      if (actual === turno) error = limpiarErrorBiblioteca(e, 'No se pudo consultar GitHub.');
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
    else buscador?.focus();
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

<PaginaHerramienta cabeceraLocal titulo="GitHub" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Repositorios" valor={resultado?.repos.length} />
      <TarjetaMetrica etiqueta="Autores" valor={resultado ? contarValoresDistintos(resultado.repos.map(repo => repo.autor)) : null} />
      <TarjetaMetrica etiqueta="Origen" valor={resultado ? (resultado.cache ? "Caché local" : "GitHub") : null} />
    {/snippet}
<section class="github" aria-label="Explorador de GitHub">
    <Tarjeta><form class="busqueda" onsubmit={e => { e.preventDefault(); vista = 'busqueda'; resultado = null; void consultar(); }}>
      <div class="campo">
        <label for="busqueda-github">Buscar repositorios públicos</label>
        <div class="entrada">
          <Icono nombre="buscar" />
          <input id="busqueda-github" type="search" bind:this={buscador} bind:value={texto} maxlength="80" required placeholder="Nombre o descripción" aria-describedby="privacidad-skills" />
          {#if texto}
            <button type="button" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda de GitHub">
              <Icono nombre="cerrar" />
            </button>
          {/if}
        </div>
      </div>
      <button type="submit" class="b primario" disabled={cargando || !texto.trim()}>
        <Icono nombre="buscar" />
        Buscar
      </button>
    </form></Tarjeta>
    <ComoFunciona>
      <p id="privacidad-skills">Las palabras de la búsqueda se envían a GitHub para consultar repositorios públicos.</p>
      <p>La consulta devuelve hasta 30 resultados. Los repositorios son de terceros y no tienen revisión de Quimera.</p>
    </ComoFunciona>
  <div class="resumen-fuente tarjeta">
    <div class="meta-fuente" aria-live="polite" aria-atomic="true">
      <p>
        <strong>Estado de la consulta</strong>
      </p>
      <p class="nota">
        {#if !resultado}{cargando ? "Consultando GitHub…" : "Sin resultados cargados"}{/if}
        {#if resultado}
          · {resultado.cache ? 'Caché local' : 'Datos de GitHub'} ({fecha(new Date(resultado.fecha).toISOString())} {new Date(resultado.fecha).toLocaleTimeString('es-CR')}, caducidad 1 h).
        {/if}
      </p>
    </div>
    {#if vista !== 'busqueda' || resultado || error}
      <button type="button" class="b chico" disabled={cargando} onclick={consultar}>
        <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
        Volver a consultar
      </button>
    {/if}
  </div>

  {#if sinConexion}
    <div class="banda aviso" role="status">
      <Icono nombre="wifi" />
      <div class="tx">
        <strong>Sin conexión</strong>
        <span>Puedes explorar los resultados guardados en la caché local.</span>
      </div>
    </div>
  {/if}

  {#if resultado?.aviso}
    <div class="banda aviso" role="status">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Aviso de GitHub</strong>
        <span>{resultado.aviso}</span>
      </div>
    </div>
  {/if}

  <nav class="vistas" aria-label="Vistas de repositorios">
    {#each vistas as opcion (opcion.id)}
      <button type="button" class="b chico" disabled={cargando} aria-pressed={vista === opcion.id} onclick={() => cambiar(opcion.id)}>
        {opcion.nombre}
      </button>
    {/each}
  </nav>

  {#if vista === 'recientes'}
    <p class="nota">Actualizados en los últimos 7 días, ordenados por estrellas totales. GitHub no informa estrellas ganadas hoy.</p>
  {:else if vista === 'estrellas'}
    <p class="nota">Más estrellas totales entre los temas de skills, plugins de Claude, agentes, Codex y MCP.</p>
  {:else if vista === 'categoria'}
    <div class="campo categoria-campo">
      <label for="categoria-github">Categoría</label>
      <select id="categoria-github" disabled={cargando} bind:value={categoria} onchange={() => { resultado = null; void consultar(); }}>
        {#each categorias as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}
      </select>
    </div>
  {/if}

  {#if error}
    <div class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo completar la consulta</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico fantasma" onclick={() => { error = ''; }}>Cerrar</button>
    </div>
  {/if}

  {#if cargando && !resultado}
    <div class="esqueleto esqueleto-tarjetas" role="status" aria-label="Consultando GitHub"><i></i><i></i><i></i><i></i></div>
  {:else if resultado}
    {#if !resultado.repos.length}
      <Tarjeta><EstadoVacio icono="buscar" titulo="Sin repositorios encontrados">
        <button class="control-vista" onclick={() => buscador.focus()}>Cambiar búsqueda</button>
      </EstadoVacio></Tarjeta>
    {:else}
      <div class="repositorios" aria-busy={cargando}>
        {#each resultado.repos as repo (`${repo.autor}/${repo.nombre}`)}
          <article class="tarjeta repo-card">
            <div class="repo-top">
              <div class="repo-titulos">
                <h3>{repo.nombre}</h3>
                <span class="autor mono">{repo.autor}</span>
              </div>
              <span class="pil hecha mono">{repo.estrellas.toLocaleString('es-CR')} ★</span>
            </div>
            <p class="desc">{repo.descripcion || 'Sin descripción.'}</p>
            <dl class="meta">
              <div><dt>Licencia</dt><dd>{repo.licencia}</dd></div>
              <div><dt>Creado</dt><dd>{fecha(repo.creado)}</dd></div>
              <div><dt>Último cambio</dt><dd>{fecha(repo.actualizado)}</dd></div>
            </dl>
            <div class="repo-pie">
              <button type="button" class="b chico abrir" onclick={() => abrir(repo)} aria-label={`Abrir ${repo.autor}/${repo.nombre} en el navegador`}>
                <Icono nombre="globo" />
                Abrir repositorio
              </button>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  {:else if vista === 'busqueda' && !error}
    <Tarjeta><EstadoVacio icono="globo" titulo="Busca en GitHub" detalle="Puedes buscar por nombre o descripción.">
      <button class="control-vista" onclick={() => buscador.focus()}>Ir al buscador</button>
    </EstadoVacio></Tarjeta>
  {/if}
</section>
</PaginaHerramienta>

<style>
  .github { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  h3, p, dl, dd { margin: 0; }
  h3 { font-size: 0.9375rem; font-weight: 650; overflow-wrap: anywhere; }
  p { color: var(--txt2); line-height: 1.5; overflow-wrap: anywhere; }
  .resumen-fuente { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.6rem 1rem; padding: 0.75rem 0.95rem; }
  .meta-fuente { display: grid; gap: 0.2rem; min-width: 0; flex: 1 1 18rem; }
  .vistas { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .categoria-campo { max-width: 20rem; }
  .categoria-campo select { height: 36px; width: 100%; }
  .busqueda { display: flex; flex-wrap: wrap; gap: 0.55rem; align-items: end; }
  .busqueda .campo { flex: 1 1 16rem; }
  .repositorios { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); gap: 0.7rem; }
  .repo-card { display: flex; flex-direction: column; gap: 0.65rem; padding: 0.9rem 1rem; min-width: 0; }
  .repo-card:hover { border-color: var(--linea2); }
  .repo-top { display: flex; flex-wrap: wrap; align-items: start; justify-content: space-between; gap: 0.45rem 0.55rem; }
  .repo-titulos { display: grid; gap: 0.15rem; min-width: 0; flex: 1 1 11rem; }
  .autor { font-size: var(--f-etiqueta); color: var(--txt3); overflow-wrap: anywhere; }
  .desc { font-size: var(--f-base); color: var(--txt2); line-height: 1.45; }
  .meta { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 6.5rem), 1fr)); gap: 0.45rem 0.75rem; font-size: var(--f-sec); }
  .meta > div { display: grid; gap: 0.1rem; min-width: 0; }
  dt { font-size: var(--f-etiqueta); color: var(--txt3); }
  dd { color: var(--txt); font-weight: 600; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .repo-pie { margin-top: auto; padding-top: 0.55rem; border-top: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); }
  @container biblioteca (max-width: 520px) {
    .categoria-campo { max-width: none; }
    .busqueda > button { width: 100%; }
    .repo-card { padding: 0.75rem 0.85rem; }
  }
</style>
