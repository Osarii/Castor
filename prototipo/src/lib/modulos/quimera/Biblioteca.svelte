<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import { proyectos, chats, cargarProyectos, normalizarErrorServidor } from '$lib/estado';
  import { irProyecto, irSeccion } from '$lib/estado/navegacion.svelte';
  import { leerCasosVerificados, resolverBaseCasos } from '$lib/modulos/cerebro/casosVerificados';
  import { baseCasos, permiteLeerHead } from '$lib/modulos/cerebro/cerebroVistaModelo';
  import type { CasoMemoria } from '$lib/servicios/objetivos';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones } from '$lib/ui/movimiento';
  import '../cerebro/cerebro.css';
  import { estadoBusqueda, type RespuestaBusqueda } from './busqueda';
  import { fichasDeBusqueda, fichasRegistradas, filtrarColeccion, type Coleccion } from './bibliotecaModelo';

  let consulta = $state(''), seleccion = $state('');
  let coleccion = $state<Coleccion | 'portada'>('portada');
  let proyectoElegido = $state(''), sha = $state(''), consultaCasos = $state(0);
  let avanzadoAbierto = $state(false);
  let lectura = $state.raw<{ id: string; commit: string; casos: CasoMemoria[]; hora: number }>();
  let errorCasos = $state(''), cargandoCasos = $state(false);
  const origenCasos = $derived(proyectos.lista.find(p => p.id === proyectoElegido) ?? proyectos.lista[0]);
  const carpeta = $derived(origenCasos?.repo || chats.contextos[origenCasos?.id ?? '']?.repo || '');
  const referencia = $derived(origenCasos?.base_commit || chats.contextos[origenCasos?.id ?? '']?.base_commit);
  const lecturaActual = $derived(lectura && lectura.id === origenCasos?.id ? lectura : undefined);
  const verificados = $derived(lecturaActual?.casos ?? []);
  let entradaBusqueda = $state<HTMLInputElement>();
  let entradaSha = $state<HTMLInputElement>();
  let listaColeccion = $state<HTMLElement>();
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'short', timeStyle: 'short' });
  const registros = $derived(fichasRegistradas(proyectos.lista, verificados, origenCasos?.id));
  let respuesta = $state<RespuestaBusqueda | null>(null);
  let revision = $state(0), conPuntero = $state(false);
  const nativa = enTauri();
  const consultaNormalizada = $derived(consulta.trim());
  const busqueda = $derived(estadoBusqueda(consultaNormalizada, respuesta));
  const fichas = $derived(consultaNormalizada
    ? fichasDeBusqueda(busqueda.tipo === 'resultados' ? busqueda.casos : [])
    : registros);
  const visibles = $derived(filtrarColeccion(fichas, coleccion === 'portada' ? 'todos' : coleccion));
  const activa = $derived(visibles.find(ficha => ficha.id === seleccion) ?? visibles[0]);
  const proyecto = $derived(proyectos.lista.find(p => p.id === activa?.proyecto));
  const porcentaje = new Intl.NumberFormat('es-CR', { style: 'percent', maximumFractionDigits: 1 });
  const categorias = [
    { id: 'todos', titulo: 'Resultados' },
    { id: 'proyecto', titulo: 'Proyectos' },
    { id: 'caso', titulo: 'Casos verificados' },
  ] as const;
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };

  onMount(() => {
    if (!nativa) return;
    if (!proyectos.cargado && !proyectos.cargando) void cargarProyectos();
  });

  $effect(() => {
    const q = consultaNormalizada;
    void revision;
    respuesta = null;
    if (!q || !nativa) return;
    let vigente = true;
    const temporizador = setTimeout(async () => {
      try {
        const casos = await servicios.buscarCasos(q);
        if (vigente) respuesta = { consulta: q, tipo: 'resultados', casos };
      } catch (error) {
        if (vigente) respuesta = { consulta: q, tipo: 'error', mensaje: normalizarErrorServidor(error).mensaje };
      }
    }, 300);
    return () => { vigente = false; clearTimeout(temporizador); };
  });

  $effect(() => {
    const p = origenCasos, repo = carpeta, ref = referencia;
    void consultaCasos;
    const base = baseCasos(sha, ref);
    errorCasos = ''; cargandoCasos = false;
    if (!nativa || !p || (!base && !permiteLeerHead(repo, ref))) return;
    let vigente = true;
    cargandoCasos = true;
    void resolverBaseCasos(repo, base).then(async commit => {
      const casos = await leerCasosVerificados(p.trabajo_id || p.id, commit);
      if (vigente) lectura = { id: p.id, commit, casos, hora: Date.now() };
    })
      .catch(err => { if (vigente) errorCasos = normalizarErrorServidor(err).mensaje; })
      .finally(() => { if (vigente) cargandoCasos = false; });
    return () => { vigente = false; };
  });

  function cambiarColeccion(id: typeof coleccion, puntero = false) {
    conPuntero = puntero;
    coleccion = id;
    if (id !== 'todos') consulta = '';
  }

  async function buscar() {
    if (consultaNormalizada) cambiarColeccion('todos');
    await tick();
    entradaBusqueda?.focus();
  }

  async function abrirFicha(ficha: NonNullable<typeof activa>, puntero: boolean) {
    conPuntero = puntero;
    seleccion = ficha.id;
    if (coleccion === 'portada') cambiarColeccion(ficha.tipo, puntero);
    await tick();
    listaColeccion?.querySelector<HTMLButtonElement>('[aria-current="true"] [data-fila]')?.focus();
  }

  function tituloCategoria(tipo: string) {
    return categorias.find(categoria => categoria.id === tipo)?.titulo ?? tipo;
  }
</script>

{#snippet foco()}
  <section class="foco-buscar" aria-label="Buscar casos">
    <h1 class="titulo-buscar" tabindex="-1">¿Qué problema ya resolviste antes?</h1>
    {#if nativa}
      <form class="barra-buscar" onsubmit={e => { e.preventDefault(); void buscar(); }}>
        <input type="search" bind:this={entradaBusqueda} bind:value={consulta}
          placeholder="Buscar problema o cliente" aria-label="Buscar en la biblioteca"
          oninput={e => cambiarColeccion(e.currentTarget.value.trim() ? 'todos' : 'portada')}
          onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); cambiarColeccion('portada'); } }} />
        <BotonPagina type="submit" variante="lleno">Buscar casos</BotonPagina>
      </form>
      <div class="filtros-coleccion" role="group" aria-label="Colecciones">
        <button type="button" class:activa={coleccion === 'portada'} aria-pressed={coleccion === 'portada'} onclick={() => cambiarColeccion('portada', true)}>Todo</button>
        {#if consultaNormalizada}
          <button type="button" class:activa={coleccion === 'todos'} aria-pressed={coleccion === 'todos'} onclick={() => cambiarColeccion('todos', true)}>Resultados ({visibles.length})</button>
        {/if}
        <button type="button" class:activa={coleccion === 'proyecto'} aria-pressed={coleccion === 'proyecto'} onclick={() => cambiarColeccion('proyecto', true)}>Proyectos ({proyectos.lista.length})</button>
        <button type="button" class:activa={coleccion === 'caso'} aria-pressed={coleccion === 'caso'} onclick={() => cambiarColeccion('caso', true)}>Casos verificados ({verificados.length})</button>
      </div>
    {/if}
  </section>
{/snippet}

<section class="panel-aplicacion biblioteca-pagina" aria-label="Biblioteca">
  <BarraHerramientas titulo="Casos" />
  <PaginaQuimera etiqueta="Casos" {foco}>
    {#if !nativa}
      <VacioPagina frase="Abrí la app de escritorio para consultar tu biblioteca.">
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>{/snippet}
      </VacioPagina>
    {:else}
      <div class="resumen-fila">
        <p class="resumen-callado">
          {#if proyectos.cargado || proyectos.lista.length}{proyectos.lista.length} {proyectos.lista.length === 1 ? 'proyecto' : 'proyectos'}{/if}
          {lecturaActual ? ` · ${lecturaActual.casos.length} ${lecturaActual.casos.length === 1 ? 'caso verificado' : 'casos verificados'} · Actualizado ${fecha.format(lecturaActual.hora)}` : ''}
        </p>
        <BotonPagina tamano="fila" variante="discreto" onclick={cargarProyectos} disabled={proyectos.cargando}>
          {proyectos.cargando ? 'Actualizando…' : 'Actualizar proyectos'}
        </BotonPagina>
      </div>

      {#if busqueda.tipo === 'error'}
        <div role="alert">
          <VacioPagina frase={`No se pudo consultar la biblioteca · ${busqueda.mensaje}`}>
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => revision++}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        </div>
      {:else if coleccion !== 'proyecto' && errorCasos}
        <div role="alert">
          <VacioPagina frase={`${lecturaActual ? 'Casos sin actualizar' : 'No se pudieron consultar los casos'} · ${errorCasos}`}>
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => consultaCasos++}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        </div>
      {:else if proyectos.error}
        <div role="alert">
          <VacioPagina frase={`${proyectos.lista.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'} · ${proyectos.error.mensaje}`}>
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={cargarProyectos}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        </div>
      {/if}

      {#if visibles.length}
        <SeccionPagina titulo={coleccion === 'proyecto' ? 'Proyectos' : coleccion === 'caso' ? 'Casos verificados' : consultaNormalizada ? 'Resultados' : 'Registros recientes'} cuenta={visibles.length}>
          <nav aria-label={consultaNormalizada ? 'Resultados de búsqueda' : 'Registros de la biblioteca'} bind:this={listaColeccion} use:navegarFilas>
            {#each visibles as ficha (ficha.id)}
              {@const elegida = activa?.id === ficha.id && coleccion !== 'portada'}
              <div class="fila-envuelta" class:activa={elegida} aria-current={elegida ? 'true' : undefined}>
                <FilaPagina nombre={ficha.titulo} estado={ficha.metadatos || tituloCategoria(ficha.tipo)}
                  tono={ficha.tipo === 'caso' ? 'listo' : 'pendiente'}
                  dato={ficha.similitud !== undefined ? porcentaje.format(ficha.similitud) : ficha.fecha}
                  onclick={e => abrirFicha(ficha, e.detail > 0)} />
              </div>
            {/each}
          </nav>
        </SeccionPagina>

        {#if activa && coleccion !== 'portada'}
          <article class="detalle-abierto" aria-label="Detalle del registro" in:alternarMovimiento={fundido}>
            <p class="contexto-detalle">{tituloCategoria(activa.tipo)}{activa.metadatos ? ` · ${activa.metadatos}` : ''}</p>
            <h3>{activa.titulo}</h3>
            {#if activa.detalle && activa.detalle !== activa.titulo}
              <p class="texto-detalle">{activa.detalle}</p>
            {/if}
            <p class="nota-callada">
              {#if activa.fecha}{activa.fecha}{/if}
              {#if activa.similitud !== undefined}{activa.fecha ? ' · ' : ''}Coincidencia {porcentaje.format(activa.similitud)}{/if}
            </p>
            {#if proyecto}
              <div class="acciones-detalle">
                <BotonPagina tamano="fila" variante="suave" onclick={() => proyecto && irProyecto(proyecto.id)}>Abrir proyecto</BotonPagina>
              </div>
            {/if}
          </article>
        {/if}
      {:else if busqueda.tipo !== 'error' && !(coleccion === 'caso' && errorCasos) && !proyectos.error}
        {#if busqueda.tipo === 'buscando' || proyectos.cargando || (coleccion === 'caso' && cargandoCasos)}
          <CargaEscritorio mensaje={consultaNormalizada ? 'Buscando casos…' : 'Cargando registros…'} />
        {:else if consultaNormalizada}
          <VacioPagina frase="No hay coincidencias en la biblioteca">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => { cambiarColeccion('portada'); void buscar(); }}>Limpiar búsqueda</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if coleccion === 'caso' && origenCasos}
          <VacioPagina frase={lecturaActual ? 'No hay casos verificados para este commit' : 'Consultá los casos de un commit en Avanzado'}>
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => { avanzadoAbierto = true; void tick().then(() => entradaSha?.focus()); }}>Elegir commit</BotonPagina>{/snippet}
          </VacioPagina>
        {:else}
          <VacioPagina frase="Todavía no hay proyectos en la biblioteca">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>{/snippet}
          </VacioPagina>
        {/if}
      {/if}

      <SeccionPagina titulo="Avanzado" plegable bind:abierta={avanzadoAbierto}>
        <form id="consulta-casos" class="form-avanzado" onsubmit={e => { e.preventDefault(); sha = String(new FormData(e.currentTarget).get('sha') ?? '').trim(); consultaCasos++; }}>
          <div class="campos-avanzado">
            <label class="campo-avanzado">
              <span>Proyecto</span>
              <select aria-label="Proyecto de los casos verificados" value={origenCasos?.id} disabled={!proyectos.lista.length}
                onchange={e => { proyectoElegido = e.currentTarget.value; sha = ''; }}>
                {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
                {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
              </select>
            </label>
            <label class="campo-avanzado">
              <span>SHA del commit base</span>
              {#key origenCasos?.id}
                <input name="sha" bind:this={entradaSha} aria-label="SHA del commit base" placeholder="SHA completo (o vacío para HEAD)" maxlength="40"
                  pattern="[a-fA-F0-9]{40}" required={!baseCasos(referencia) && !permiteLeerHead(carpeta, referencia)} />
              {/key}
            </label>
          </div>
          <div class="acciones-detalle">
            <BotonPagina tamano="fila" variante="suave" type="submit" disabled={cargandoCasos || !origenCasos}
              ocupado={cargandoCasos} textoOcupado="Consultando…">Consultar casos</BotonPagina>
          </div>
          {#if lecturaActual}
            <p class="nota-callada">Commit consultado: <code>{lecturaActual.commit}</code> · {lecturaActual.casos.length} casos</p>
          {/if}
          <p class="nota-callada">Si dejás el campo vacío, usa el commit base registrado o HEAD de la carpeta local cuando esté disponible.</p>
        </form>
      </SeccionPagina>
    {/if}
  </PaginaQuimera>
</section>

<style>
  .biblioteca-pagina {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--hoy-fondo);
    color: var(--txt);
    font: 14px/1.45 var(--sans);
    container-type: inline-size;
  }
  .foco-buscar { display: grid; gap: 18px; max-width: 760px; padding-block: clamp(12px, 3vh, 32px) 6px; }
  .titulo-buscar {
    margin: 0;
    color: var(--hoy-titulo);
    font: 700 clamp(30px, 5cqi, 54px)/1.05 var(--titulo);
    letter-spacing: -0.035em;
    text-wrap: balance;
  }
  .barra-buscar { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .barra-buscar input {
    flex: 1 1 260px;
    box-sizing: border-box;
    min-height: 50px;
    padding: 10px 20px;
    border: 0;
    border-radius: 25px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 16px var(--sans);
  }
  .barra-buscar input:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .filtros-coleccion { display: flex; flex-wrap: wrap; gap: 6px; }
  .filtros-coleccion button {
    min-height: 34px;
    padding: 6px 14px;
    border: 0;
    border-radius: 17px;
    background: transparent;
    color: var(--txt2);
    font: 500 14px var(--sans);
  }
  .filtros-coleccion button:hover { background: var(--hoy-fila); color: var(--txt); }
  .filtros-coleccion button.activa { background: var(--hoy-suave); color: var(--hoy-titulo); font-weight: 600; }
  .filtros-coleccion button:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .resumen-fila { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; }
  .resumen-callado { margin: 0; color: var(--txt2); font-size: 14px; }
  .fila-envuelta { border-radius: 12px; }
  .fila-envuelta.activa :global(.fila-pagina) { background: var(--hoy-fila); }
  .detalle-abierto { display: grid; gap: 10px; max-width: 720px; padding-block: 16px 6px; border-top: 1px solid var(--linea); }
  .contexto-detalle { margin: 0; color: var(--txt2); font-size: 14px; font-weight: 600; }
  .detalle-abierto h3 { margin: 0; color: var(--hoy-titulo); font: 700 24px/1.15 var(--titulo); user-select: text; }
  .texto-detalle { margin: 0; color: var(--txt); font-size: 16px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .nota-callada { margin: 0; color: var(--txt2); font-size: 13px; overflow-wrap: anywhere; }
  .nota-callada code { font-family: var(--mono); font-size: 13px; }
  .acciones-detalle { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 4px; }
  .form-avanzado { display: grid; gap: 12px; max-width: 680px; padding-block: 6px; }
  .campos-avanzado { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 220px), 1fr)); gap: 12px; }
  .campo-avanzado { display: grid; gap: 6px; color: var(--txt2); font-size: 14px; }
  .campo-avanzado :is(select, input) {
    box-sizing: border-box;
    min-height: 40px;
    padding: 8px 14px;
    border: 0;
    border-radius: 12px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--sans);
  }
  .campo-avanzado input { font-family: var(--mono); }
  .campo-avanzado :is(select, input):focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
</style>
