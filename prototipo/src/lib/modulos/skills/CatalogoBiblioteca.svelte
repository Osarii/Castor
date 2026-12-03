<script lang="ts">
  import { onMount } from 'svelte';
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import DetalleElemento from './DetalleElemento.svelte';
  import {
    formatearFechaUnix,
    insigniaSeguridad,
    nombreTipoSingular,
    textoAutor,
    textoLicencia,
    tiposExtra,
    tiposPrincipales,
    type DetalleElemento as DetalleDatos,
    type FiltroSeguridad,
    type FiltroTipo,
    type RespuestaCatalogo,
  } from './catalogoModelo';
  import { limpiarErrorBiblioteca, servicioCatalogo } from './catalogoServicio';
  import type { ContextoInstalacionUi } from './instalacionModelo';

  let {
    alIrAGithub,
    contextoInstalacion,
    soloComplementos = false,
  }: {
    alIrAGithub: () => void;
    contextoInstalacion?: ContextoInstalacionUi;
    soloComplementos?: boolean;
  } = $props();

  const LIMITE_PAGINA = 48;

  let tipo = $state<FiltroTipo>('todos');
  let categoria = $state('todas');
  let seguridad = $state<FiltroSeguridad>('todos');
  let texto = $state('');
  let pagina = $state(1);

  let respuesta = $state<RespuestaCatalogo | null>(null);
  let cargando = $state(false);
  let error = $state('');

  let seleccionId = $state<string | null>(null);
  let detalle = $state<DetalleDatos | null>(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');

  let turnoLista = 0;
  let turnoDetalle = 0;
  let temporizadorBusqueda: ReturnType<typeof setTimeout> | undefined;

  async function cargarCatalogo(forzar = false, paginaDestino = pagina) {
    const actual = ++turnoLista;
    cargando = true;
    error = '';
    try {
      const datos = await servicioCatalogo().consultarCatalogo(
        { tipo, categoria, seguridad, texto, pagina: paginaDestino, limite: LIMITE_PAGINA },
        forzar,
      );
      if (actual === turnoLista) {
        respuesta = datos;
        pagina = datos.pagina;
        if (categoria !== 'todas' && !datos.categorias.includes(categoria)) {
          categoria = 'todas';
        }
      }
    } catch (e) {
      if (actual === turnoLista) {
        error = limpiarErrorBiblioteca(e, 'No se pudo cargar el catálogo de aitmpl.com.');
      }
    } finally {
      if (actual === turnoLista) cargando = false;
    }
  }

  async function abrirDetalle(id: string) {
    seleccionId = id;
    const actual = ++turnoDetalle;
    cargandoDetalle = true;
    errorDetalle = '';
    try {
      const datos = await servicioCatalogo().obtenerDetalle(id);
      if (actual === turnoDetalle) detalle = datos;
    } catch (e) {
      if (actual === turnoDetalle) {
        detalle = null;
        errorDetalle = limpiarErrorBiblioteca(e, 'No se pudo cargar el detalle del elemento.');
      }
    } finally {
      if (actual === turnoDetalle) cargandoDetalle = false;
    }
  }

  function cerrarDetalle() {
    ++turnoDetalle;
    seleccionId = null;
    detalle = null;
    errorDetalle = '';
    cargandoDetalle = false;
  }

  function elegirTipo(nuevo: FiltroTipo) {
    if (tipo === nuevo) return;
    tipo = nuevo;
    categoria = 'todas';
    pagina = 1;
    void cargarCatalogo(false, 1);
  }

  function programarBusqueda() {
    if (temporizadorBusqueda) clearTimeout(temporizadorBusqueda);
    temporizadorBusqueda = setTimeout(() => {
      pagina = 1;
      void cargarCatalogo(false, 1);
    }, 160);
  }

  function enviarBusqueda(evento: SubmitEvent) {
    evento.preventDefault();
    if (temporizadorBusqueda) clearTimeout(temporizadorBusqueda);
    pagina = 1;
    void cargarCatalogo(false, 1);
  }

  function limpiarBusqueda() {
    if (temporizadorBusqueda) clearTimeout(temporizadorBusqueda);
    texto = '';
    pagina = 1;
    void cargarCatalogo(false, 1);
  }

  function limpiarFiltros() {
    if (temporizadorBusqueda) clearTimeout(temporizadorBusqueda);
    tipo = 'todos';
    categoria = 'todas';
    seguridad = 'todos';
    texto = '';
    pagina = 1;
    void cargarCatalogo(false, 1);
  }

  function irAPagina(nueva: number) {
    if (!respuesta) return;
    const destino = Math.max(1, Math.min(respuesta.totalPaginas, nueva));
    if (destino === pagina) return;
    pagina = destino;
    void cargarCatalogo(false, destino);
  }

  const hayFiltrosActivos = $derived(
    tipo !== 'todos' || categoria !== 'todas' || seguridad !== 'todos' || texto.trim() !== '',
  );

  const tiposVisibles = $derived([
    ...(soloComplementos
      ? tiposPrincipales.filter(t => t.id === 'mcps' || t.id === 'plugins')
      : [...tiposPrincipales, ...tiposExtra.filter(t => (respuesta?.conteos[t.id] ?? 0) > 0)]),
  ]);

  const rango = $derived.by(() => {
    if (!respuesta || respuesta.totalFiltrados === 0) return { desde: 0, hasta: 0 };
    const desde = (respuesta.pagina - 1) * respuesta.limite + 1;
    const hasta = Math.min(respuesta.totalFiltrados, desde + respuesta.items.length - 1);
    return { desde, hasta };
  });

  onMount(() => {
    if (soloComplementos) tipo = 'plugins';
    void cargarCatalogo(false, 1);
    return () => {
      ++turnoLista;
      ++turnoDetalle;
      if (temporizadorBusqueda) clearTimeout(temporizadorBusqueda);
    };
  });
</script>

<section class="catalogo" aria-label={soloComplementos ? 'Complementos disponibles para instalar' : 'Catálogo completo de la biblioteca'} in:suave={{ soloOpacidad: true }}>
  <div class="resumen-fuente tarjeta">
    <div class="meta-fuente" aria-live="polite" aria-atomic="true">
      <p>
        Fuente: <strong>aitmpl.com</strong> (<span class="mono">davila7/claude-code-templates</span>, MIT).
        Las descargas reflejan solo instalaciones de este catálogo.
      </p>
      {#if respuesta}
        <p class="nota">
          {respuesta.desdeCache ? 'Caché local' : 'Catálogo actualizado'} ·
          {formatearFechaUnix(respuesta.actualizadoEn)} ·
          {respuesta.totalCatalogo.toLocaleString('es')} elementos.
        </p>
      {/if}
    </div>
    <button type="button" class="b chico" disabled={cargando} onclick={() => cargarCatalogo(true, pagina)}>
      <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
      Actualizar catálogo
    </button>
  </div>

  {#if respuesta?.aviso}
    <div class="banda aviso" role="status" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Aviso del catálogo</strong>
        <span>{respuesta.aviso}</span>
      </div>
    </div>
  {/if}

  <nav class="tipos" aria-label={soloComplementos ? 'Filtrar complementos disponibles' : 'Categorías del catálogo'}>
    {#if !soloComplementos}
    <button type="button" class="b chico" aria-pressed={tipo === 'todos'} onclick={() => elegirTipo('todos')}>
      Todos
      {#if respuesta}<span class="cuenta mono">{respuesta.totalCatalogo.toLocaleString('es')}</span>{/if}
    </button>
    {/if}
    {#each tiposVisibles as t (t.id)}
      {@const totalTipo = respuesta?.conteos[t.id] ?? 0}
      <button type="button" class="b chico" aria-pressed={tipo === t.id} onclick={() => elegirTipo(t.id)}>
        {t.nombre}
        {#if respuesta}<span class="cuenta mono">{totalTipo.toLocaleString('es')}</span>{/if}
      </button>
    {/each}
  </nav>

  <form class="controles" onsubmit={enviarBusqueda} aria-label="Buscar y filtrar catálogo">
    <div class="campo buscador">
      <label for="busqueda-biblioteca">Buscar en el catálogo</label>
      <div class="entrada">
        <Icono nombre="buscar" />
        <input
          id="busqueda-biblioteca"
          type="search"
          bind:value={texto}
          oninput={programarBusqueda}
          maxlength="120"
          placeholder="Nombre, descripción, autor o etiqueta"
        />
        {#if texto}
          <button type="button" onclick={limpiarBusqueda} aria-label="Limpiar búsqueda">
            <Icono nombre="cerrar" />
          </button>
        {/if}
      </div>
    </div>

    <div class="campo filtro">
      <label for="subcategoria-biblioteca">Subcategoría</label>
      <select
        id="subcategoria-biblioteca"
        bind:value={categoria}
        disabled={cargando || !respuesta}
        onchange={() => { pagina = 1; void cargarCatalogo(false, 1); }}
      >
        <option value="todas">Todas</option>
        {#each respuesta?.categorias ?? [] as cat (cat)}
          <option value={cat}>{cat}</option>
        {/each}
      </select>
    </div>

    <div class="campo filtro">
      <label for="seguridad-biblioteca">Revisión de seguridad</label>
      <select
        id="seguridad-biblioteca"
        bind:value={seguridad}
        disabled={cargando}
        onchange={() => { pagina = 1; void cargarCatalogo(false, 1); }}
      >
        <option value="todos">Todas</option>
        <option value="SAFE">Revisado (SAFE)</option>
        <option value="CAUTION">Precaución</option>
        <option value="DO_NOT_INSTALL">Bloqueado (DO_NOT_INSTALL)</option>
        <option value="sin_revision">Sin revisión</option>
      </select>
    </div>
  </form>

  {#if error && !respuesta}
    <div class="banda" role="alert" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>No se pudo abrir el catálogo de aitmpl.com</strong>
        <span>{error}</span>
      </div>
      <div class="acciones-error">
        <button type="button" class="b chico" onclick={() => cargarCatalogo(true, 1)}>Reintentar</button>
        <button type="button" class="b chico primario" onclick={alIrAGithub}>Explorar en GitHub</button>
      </div>
    </div>
  {:else if error}
    <div class="banda" role="alert" transition:suave|global>
      <Icono nombre="alerta" />
      <div class="tx">
        <strong>Error al consultar</strong>
        <span>{error}</span>
      </div>
      <button type="button" class="b chico" onclick={() => cargarCatalogo(true, pagina)}>Reintentar</button>
    </div>
  {/if}

  {#if cargando && !respuesta}
    <div class="esqueleto esqueleto-lista" role="status" aria-label="Cargando catálogo">
      <i></i><i></i><i></i><i></i>
    </div>
  {:else if respuesta}
    <div class="barra-resultados">
      <p class="nota" aria-live="polite">
        {#if respuesta.totalFiltrados === 0}
          Sin coincidencias para los filtros actuales.
        {:else}
          Mostrando {rango.desde.toLocaleString('es')}–{rango.hasta.toLocaleString('es')} de {respuesta.totalFiltrados.toLocaleString('es')} elementos
        {/if}
      </p>
      {#if cargando}
        <span class="nota" role="status">Actualizando…</span>
      {/if}
    </div>

    <div class="cuerpo" class:con-detalle={seleccionId !== null}>
      <div class="columna-lista">
        {#if respuesta.items.length === 0}
          <div class="vacio tarjeta" in:suave>
            <div class="circ"><Icono nombre="buscar" /></div>
            <strong>No hay elementos que coincidan</strong>
            <p>Prueba cambiando las palabras de búsqueda, la categoría o el filtro de seguridad.</p>
            {#if hayFiltrosActivos}
              <button type="button" class="b chico" onclick={limpiarFiltros}>Limpiar filtros</button>
            {/if}
          </div>
        {:else}
          <ul class="lista" aria-busy={cargando}>
            {#each respuesta.items as item (item.id)}
              {@const seg = insigniaSeguridad(item.skillspector)}
              <li>
                <button
                  type="button"
                  class="elemento tarjeta tarjeta-interactiva"
                  class:activo={seleccionId === item.id}
                  aria-current={seleccionId === item.id ? 'true' : undefined}
                  onclick={() => abrirDetalle(item.id)}
                >
                  <div class="elemento-top">
                    <div class="elemento-titulo">
                      <strong>{item.name}</strong>
                      <span class="pil hecha">{nombreTipoSingular(item.tipo)}</span>
                      <span class="pil hecha">{item.category}</span>
                      {#if contextoInstalacion?.instaladosPorId[item.id]}
                        <span class="pil trabajando">Instalado</span>
                      {:else if contextoInstalacion?.reforzado?.reforzadosPorId[item.id]}
                        {@const refItem = contextoInstalacion.reforzado.reforzadosPorId[item.id]}
                        <span class={`pil ${refItem.activo ? 'trabajando' : 'necesita'}`}>
                          {refItem.activo ? 'Activo' : 'Apagado'}
                        </span>
                      {:else if item.politica === 'solo_lectura'}
                        <span class="pil dormida">Solo lectura</span>
                      {:else if item.politica === 'requiere_aprobacion_reforzada'}
                        <span class="pil necesita">Aprobación reforzada</span>
                      {/if}
                    </div>
                    <span class={`pil ${seg.clase}`}>{seg.etiqueta}</span>
                  </div>
                  <p class="desc">{item.descriptionCorta || 'Sin descripción indicada.'}</p>
                  <div class="elemento-pie">
                    <span>Autor: <strong>{textoAutor(item.author)}</strong></span>
                    <span>Licencia: <strong>{textoLicencia(item.license)}</strong></span>
                    <span class="mono">{item.downloads.toLocaleString('es')} descargas</span>
                    <span class="mono">{item.archivosCantidad} {item.archivosCantidad === 1 ? 'archivo' : 'archivos'}</span>
                  </div>
                </button>
              </li>
            {/each}
          </ul>

          {#if respuesta.totalPaginas > 1}
            {@const paginaActual = respuesta.pagina}
            <nav class="paginacion" aria-label="Paginación del catálogo">
              <button
                type="button"
                class="b chico"
                disabled={cargando || paginaActual <= 1}
                onclick={() => irAPagina(paginaActual - 1)}
              >
                <Icono nombre="atras" />
                Anterior
              </button>
              <span class="nota mono">
                Página {paginaActual} de {respuesta.totalPaginas}
              </span>
              <button
                type="button"
                class="b chico"
                disabled={cargando || paginaActual >= respuesta.totalPaginas}
                onclick={() => irAPagina(paginaActual + 1)}
              >
                Siguiente
                <Icono nombre="sig" />
              </button>
            </nav>
          {/if}
        {/if}
      </div>

      {#if seleccionId !== null}
        <DetalleElemento
          {detalle}
          {cargandoDetalle}
          {errorDetalle}
          {contextoInstalacion}
          alCerrar={cerrarDetalle}
          alReintentarDetalle={() => { if (seleccionId) void abrirDetalle(seleccionId); }}
        />
      {/if}
    </div>
  {/if}
</section>

<style>
  .catalogo { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  p { margin: 0; color: var(--txt2); line-height: 1.5; overflow-wrap: anywhere; }
  .resumen-fuente {
    display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between;
    gap: 0.55rem 1rem; padding: 0.75rem 0.95rem;
  }
  .meta-fuente { display: grid; gap: 0.2rem; min-width: 0; flex: 1 1 18rem; }
  .tipos { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .controles {
    display: grid; grid-template-columns: minmax(14rem, 1.8fr) repeat(2, minmax(10rem, 1fr));
    gap: 0.65rem; align-items: end;
  }
  .controles select { height: 36px; width: 100%; }
  .acciones-error { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .barra-resultados { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem; }
  .columna-lista { display: grid; gap: 0.75rem; min-width: 0; }
  .lista { display: grid; gap: 0.55rem; min-width: 0; list-style: none; margin: 0; padding: 0; }
  .elemento {
    display: grid; gap: 0.45rem; width: 100%; padding: 0.85rem 1rem; text-align: left; color: var(--txt);
    content-visibility: auto; contain-intrinsic-size: auto 116px;
  }
  .elemento-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.4rem 0.75rem; }
  .elemento-titulo { display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem; min-width: 0; }
  .elemento-titulo strong { font-size: 0.9375rem; font-weight: 650; overflow-wrap: anywhere; }
  .desc { font-size: var(--f-base); color: var(--txt2); line-height: 1.45; }
  .elemento-pie {
    display: flex; flex-wrap: wrap; gap: 0.35rem 0.9rem;
    padding-top: 0.4rem; border-top: 1px solid color-mix(in srgb, var(--linea) 65%, transparent);
    font-size: var(--f-sec); color: var(--txt3);
  }
  .elemento-pie strong { color: var(--txt2); font-weight: 600; }
  .paginacion { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.65rem; padding-top: 0.25rem; }
  @container biblioteca (max-width: 720px) {
    .controles { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .buscador { grid-column: 1 / -1; }
  }
  @container biblioteca (max-width: 480px) {
    .controles { grid-template-columns: minmax(0, 1fr); }
    .elemento { padding: 0.75rem 0.85rem; }
  }
  @media (max-width: 480px) { .controles { grid-template-columns: minmax(0, 1fr); } }
</style>
