<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { contarValoresDistintos } from '$lib/ui/pagina/metricasHerramientasModelo';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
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
  let ayudaAbierta = $state(false);
  let control: AbortController | undefined;
  let turno = 0;

  const fecha = (valor: string) => new Date(valor).toLocaleDateString('es-CR', { dateStyle: 'medium' });

  const resumenLinea = $derived.by(() => {
    if (!resultado) return cargando ? 'Consultando GitHub…' : 'Sin resultados cargados';
    const autores = contarValoresDistintos(resultado.repos.map(repo => repo.autor));
    const origen = resultado.cache ? 'Caché local' : 'GitHub';
    return `${resultado.repos.length} repositorios · ${autores} autores · ${origen} (${fecha(new Date(resultado.fecha).toISOString())} ${new Date(resultado.fecha).toLocaleTimeString('es-CR')}, caducidad 1 h)`;
  });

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
      error = 'No se pudo abrir el navegador del sistema. Revisá el navegador predeterminado e intentá de nuevo.';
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

<PaginaQuimera etiqueta="Explorador de GitHub">
  <section class="github" aria-label="Explorador de GitHub">
    <header class="cabecera-seccion">
      <div class="titulo-linea">
        <h1>GitHub</h1>
        <p class="resumen-callado" aria-live="polite" aria-atomic="true">{resumenLinea}</p>
      </div>
      {#if vista !== 'busqueda' || resultado || error}
        <BotonPagina variante="suave" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Consultando…" onclick={consultar}>
          Volver a consultar
        </BotonPagina>
      {/if}
    </header>

    <form class="filtros-linea" onsubmit={e => { e.preventDefault(); vista = 'busqueda'; resultado = null; void consultar(); }}>
      <div class="buscador">
        <Icono nombre="buscar" tamano={16} />
        <input
          id="busqueda-github"
          type="search"
          aria-label="Buscar repositorios públicos"
          bind:this={buscador}
          bind:value={texto}
          maxlength="80"
          required
          placeholder="Buscar repositorios por nombre o descripción"
          aria-describedby="privacidad-skills"
        />
        {#if texto}
          <button type="button" class="limpiar-btn" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda de GitHub">
            <Icono nombre="cerrar" tamano={14} />
          </button>
        {/if}
      </div>
      <BotonPagina type="submit" variante="lleno" tamano="fila" disabled={cargando || !texto.trim()}>Buscar</BotonPagina>

      <nav class="vistas" aria-label="Vistas de repositorios">
        {#each vistas as opcion (opcion.id)}
          <button type="button" class="filtro-btn" disabled={cargando} aria-pressed={vista === opcion.id} onclick={() => cambiar(opcion.id)}>
            {opcion.nombre}
          </button>
        {/each}
      </nav>

      {#if vista === 'categoria'}
        <select id="categoria-github" aria-label="Categoría" disabled={cargando} bind:value={categoria} onchange={() => { resultado = null; void consultar(); }}>
          {#each categorias as c (c.id)}<option value={c.id}>{c.nombre}</option>{/each}
        </select>
      {/if}
    </form>

    {#if sinConexion}
      <p class="aviso-linea" role="status"><strong>Sin conexión.</strong> Podés explorar los resultados guardados en la caché local.</p>
    {/if}
    {#if resultado?.aviso}
      <p class="aviso-linea" role="status"><strong>Aviso de GitHub:</strong> {resultado.aviso}</p>
    {/if}

    {#if vista === 'recientes'}
      <p class="nota">Actualizados en los últimos 7 días, ordenados por estrellas totales. GitHub no informa estrellas ganadas hoy.</p>
    {:else if vista === 'estrellas'}
      <p class="nota">Más estrellas totales entre los temas de skills, plugins de Claude, agentes, Codex y MCP.</p>
    {/if}

    {#if error}
      <div class="aviso-error" role="alert">
        <div class="tx">
          <strong><Icono nombre="alerta" tamano={15} /> No se pudo completar la consulta</strong>
          <span>{error}</span>
        </div>
        <BotonPagina variante="discreto" tamano="fila" onclick={() => { error = ''; }}>Cerrar</BotonPagina>
      </div>
    {/if}

    {#if cargando && !resultado}
      <div class="silueta-lista" role="status" aria-label="Consultando GitHub"><i></i><i></i><i></i><i></i></div>
    {:else if resultado}
      {#if !resultado.repos.length}
        <VacioPagina frase="Sin repositorios encontrados.">
          {#snippet accion()}<BotonPagina variante="suave" tamano="fila" onclick={() => buscador.focus()}>Cambiar búsqueda</BotonPagina>{/snippet}
        </VacioPagina>
      {:else}
        <ul class="lista-plana" aria-busy={cargando}>
          {#each resultado.repos as repo (`${repo.autor}/${repo.nombre}`)}
            <li>
              <FilaPagina
                nombre={repo.nombre}
                estado={`${repo.autor} · ${repo.descripcion || 'Sin descripción.'} · ${repo.licencia} · ${fecha(repo.actualizado)}`}
                dato={`${repo.estrellas.toLocaleString('es-CR')} ★`}
                onclick={() => abrir(repo)}
                lectura={`Abrir ${repo.autor}/${repo.nombre} en el navegador`}
              >
                {#snippet marca()}<Icono nombre="globo" tamano={20} />{/snippet}
                {#snippet acciones()}
                  <BotonPagina variante="discreto" tamano="fila" onclick={() => abrir(repo)} aria-label={`Abrir ${repo.autor}/${repo.nombre} en el navegador`}>
                    Abrir
                  </BotonPagina>
                {/snippet}
              </FilaPagina>
            </li>
          {/each}
        </ul>
      {/if}
    {:else if vista === 'busqueda' && !error}
      <VacioPagina frase="Buscá en GitHub por nombre o descripción.">
        {#snippet accion()}<BotonPagina variante="suave" tamano="fila" onclick={() => buscador.focus()}>Ir al buscador</BotonPagina>{/snippet}
      </VacioPagina>
    {/if}

    <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
      <summary>
        <span>Cómo funciona</span>
        <IndicadorDespliegue abierto={ayudaAbierta} />
      </summary>
      <div class="como-cuerpo">
        <p id="privacidad-skills">Las palabras de la búsqueda se envían a GitHub para consultar repositorios públicos.</p>
        <p>La consulta devuelve hasta 30 resultados. Los repositorios son de terceros y no tienen revisión de Quimera.</p>
      </div>
    </details>
  </section>
</PaginaQuimera>

<style>
  .github { display: grid; gap: 18px; min-width: 0; color: var(--txt); }
  .cabecera-seccion { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 10px 20px; }
  .titulo-linea { display: grid; gap: 4px; flex: 1 1 20rem; min-width: 0; }
  h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); }
  .resumen-callado, .nota { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; }
  .filtros-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); }
  .buscador { display: inline-flex; align-items: center; gap: 8px; flex: 1 1 16rem; min-width: 0; min-height: 34px; padding: 0 12px; border-radius: 17px; background: var(--hoy-suave); color: var(--txt2); }
  .buscador input { flex: 1; min-width: 0; padding: 6px 0; border: 0; background: transparent; color: var(--txt); font: 400 14px var(--sans); }
  .buscador input:focus-visible { outline: none; }
  .buscador:focus-within { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .limpiar-btn { display: inline-grid; place-items: center; padding: 4px; border: 0; border-radius: 50%; background: transparent; color: var(--txt2); }
  .vistas { display: flex; flex-wrap: wrap; gap: 4px; }
  .filtro-btn { min-height: 34px; padding: 0 12px; border: 0; border-radius: 17px; background: transparent; color: var(--txt2); font: 500 13px var(--sans); }
  .filtro-btn:hover:not(:disabled) { background: var(--hoy-suave); color: var(--txt); }
  .filtro-btn[aria-pressed='true'] { background: var(--hoy-suave-hover); color: var(--hoy-titulo); font-weight: 600; }
  .filtro-btn:focus-visible, select:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  select { min-height: 34px; padding: 4px 10px; border: 0; border-radius: 17px; background: var(--hoy-suave); color: var(--txt); font: 500 13px var(--sans); }
  .aviso-linea { margin: 0; padding: 10px 14px; border-radius: 10px; background: var(--hoy-fila); font-size: 13px; color: var(--txt2); }
  .aviso-error { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; }
  .aviso-error .tx { display: grid; gap: 2px; flex: 1 1 16rem; min-width: 0; }
  .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); }
  .aviso-error span { color: var(--txt2); font-size: 13px; }
  .silueta-lista { display: grid; gap: 10px; }
  .silueta-lista i { display: block; height: 54px; border-radius: 12px; background: var(--hoy-suave); }
  .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .lista-plana :global(.identidad small) { overflow-wrap: anywhere; }
  .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); }
  .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; }
  .como-funciona summary::-webkit-details-marker { display: none; }
  .como-cuerpo { display: grid; gap: 6px; margin-top: 8px; max-width: 68ch; }
  .como-cuerpo p { margin: 0; line-height: 1.5; }
</style>
