<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import { proyectos, chats, cargarProyectos, normalizarErrorServidor } from '$lib/estado';
  import { irProyecto, irSeccion } from '$lib/estado/navegacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import { leerCasosVerificados, resolverBaseCasos } from '$lib/modulos/cerebro/casosVerificados';
  import { baseCasos, permiteLeerHead } from '$lib/modulos/cerebro/cerebroVistaModelo';
  import type { CasoMemoria } from '$lib/servicios/objetivos';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, duraciones, relleno } from '$lib/ui/movimiento';
  import { estadoBusqueda, type RespuestaBusqueda } from './busqueda';
  import { fichasDeBusqueda, fichasRegistradas, filtrarColeccion, type Coleccion } from './bibliotecaModelo';

  let consulta = $state(''), seleccion = $state('');
  let coleccion = $state<Coleccion | 'portada'>('portada');
  let proyectoElegido = $state(''), sha = $state(''), consultaCasos = $state(0);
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
    { id: 'todos', titulo: 'Resultados', icono: 'buscar' },
    { id: 'proyecto', titulo: 'Proyectos', icono: 'panel' },
    { id: 'caso', titulo: 'Casos verificados', icono: 'notas' },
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
    cambiarColeccion(ficha.tipo, puntero);
    seleccion = ficha.id;
    await tick();
    listaColeccion?.querySelector<HTMLButtonElement>('[aria-current="true"]')?.focus();
  }

</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Biblioteca">
  <PaginaHerramienta titulo="Casos" soloBarra>
    {#snippet controles()}
      {#if nativa}
        <label class="buscar">
          <Icono nombre="buscar" />
          <input type="search" bind:this={entradaBusqueda} bind:value={consulta} placeholder="Buscar problema o cliente" aria-label="Buscar en la biblioteca"
            oninput={e => cambiarColeccion(e.currentTarget.value.trim() ? 'todos' : 'portada')}
            onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); cambiarColeccion('portada'); } }} />
        </label>
      {/if}
    {/snippet}
    {#snippet principal()}
      {#if coleccion === 'caso'}
        <button class="control-vista primaria-vista" use:relleno form="consulta-casos" type="submit" disabled={cargandoCasos || !origenCasos}>
          <Icono nombre="buscar" /><EtiquetaRodante>Consultar casos</EtiquetaRodante>
        </button>
      {:else if proyecto && coleccion === 'proyecto'}
        <button class="control-vista primaria-vista" use:relleno onclick={() => proyecto && irProyecto(proyecto.id)}>
          <EtiquetaRodante>Abrir proyecto</EtiquetaRodante>
        </button>
      {:else if nativa}
        <button class="control-vista primaria-vista" use:relleno onclick={buscar}><Icono nombre="buscar" /><EtiquetaRodante>Buscar casos</EtiquetaRodante></button>
      {/if}
    {/snippet}
    {#snippet secundarias()}
      <button class="control-vista" data-cierra-popover onclick={cargarProyectos} disabled={!nativa || proyectos.cargando}>Actualizar proyectos</button>
    {/snippet}
  </PaginaHerramienta>
  {#if !nativa}
    <PaginaHerramienta expandir>
      <Tarjeta><EstadoVacio icono="libro" titulo="Biblioteca de Quimera" detalle="Abre la app de escritorio para consultar tu biblioteca." /></Tarjeta>
    </PaginaHerramienta>
  {:else}
    <PestanasSeccion etiqueta="Colecciones"
      activa={coleccion} seleccionar={(id, e) => cambiarColeccion(id as typeof coleccion, e.detail > 0)}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] },
        { titulo: 'Colecciones', filas: categorias.filter(c => c.id !== 'todos' || !!consultaNormalizada).map(c => ({
          ...c, cantidad: c.id === 'proyecto' ? proyectos.lista.length : c.id === 'caso' ? verificados.length : visibles.length,
        })) }]}>
      <PaginaHerramienta expandir ocupado={proyectos.cargando || (coleccion === 'caso' && cargandoCasos) || busqueda.tipo === 'buscando'}>
        {#snippet metricas()}
          {#if coleccion === 'caso'}
            <TarjetaMetrica etiqueta="Casos verificados" valor={lecturaActual?.casos.length} />
            <TarjetaMetrica etiqueta="Commit consultado" valor={lecturaActual?.commit.slice(0, 12)} detalle={lecturaActual?.commit} />
            <TarjetaMetrica etiqueta="Última lectura" valor={lecturaActual ? fecha.format(lecturaActual.hora) : undefined} />
          {:else if coleccion === 'proyecto'}
            <TarjetaMetrica etiqueta="Proyectos" valor={proyectos.cargado || proyectos.lista.length ? proyectos.lista.length : undefined} />
            <TarjetaMetrica etiqueta="Proyecto seleccionado" valor={proyecto?.nombre} />
            <TarjetaMetrica etiqueta="Tareas recientes del proyecto" valor={proyecto?.tareas.length} />
          {:else}
            <TarjetaMetrica etiqueta="Proyectos" valor={proyectos.cargado || proyectos.lista.length ? proyectos.lista.length : undefined} />
            <TarjetaMetrica etiqueta="Casos verificados" valor={lecturaActual?.casos.length} detalle={origenCasos?.nombre} />
            <TarjetaMetrica etiqueta="Última lectura de casos" valor={lecturaActual ? fecha.format(lecturaActual.hora) : undefined} />
          {/if}
        {/snippet}
        {#if coleccion === 'caso'}
          <Tarjeta titulo="Origen de los casos">
            <form id="consulta-casos" class="fuente-casos" onsubmit={e => { e.preventDefault(); sha = String(new FormData(e.currentTarget).get('sha') ?? '').trim(); consultaCasos++; }}>
              <select class="control-vista" aria-label="Proyecto de los casos verificados" value={origenCasos?.id} disabled={!proyectos.lista.length}
                onchange={e => { proyectoElegido = e.currentTarget.value; sha = ''; }}>
                {#if !proyectos.lista.length}<option value="">Sin proyectos</option>{/if}
                {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
              </select>
              {#key origenCasos?.id}
                <input name="sha" bind:this={entradaSha} aria-label="SHA del commit base" placeholder="SHA del commit base" maxlength="40"
                  pattern="[a-fA-F0-9]{40}" required={!baseCasos(referencia) && !permiteLeerHead(carpeta, referencia)} />
              {/key}
            </form>
          </Tarjeta>
        {/if}
        {#if busqueda.tipo === 'error' || (coleccion !== 'proyecto' && errorCasos) || proyectos.error}
          <Tarjeta>
            {#if busqueda.tipo === 'error'}
              <EstadoVacio tipo="error" titulo="No se pudo consultar la biblioteca" detalle={busqueda.mensaje}>
                <button class="control-vista" onclick={() => revision++}>Reintentar</button>
              </EstadoVacio>
            {:else if coleccion !== 'proyecto' && errorCasos}
              <EstadoVacio tipo="error" titulo={lecturaActual ? 'Casos sin actualizar' : 'No se pudieron consultar los casos'} detalle={errorCasos}>
                <button class="control-vista" onclick={() => consultaCasos++}>Reintentar</button>
              </EstadoVacio>
            {:else if proyectos.error}
              <EstadoVacio tipo="error" titulo={proyectos.lista.length ? 'Proyectos sin actualizar' : 'No se pudieron cargar los proyectos'} detalle={proyectos.error.mensaje}>
                <button class="control-vista" onclick={cargarProyectos}>Reintentar</button>
              </EstadoVacio>
            {/if}
          </Tarjeta>
        {/if}
        {#if coleccion === 'portada' && registros.length}
          <Tarjeta titulo="Registros de la biblioteca">
            <nav aria-label="Registros de la biblioteca" use:navegarFilas>
              {#each registros.slice(0, 6) as ficha (ficha.id)}
                <button class="fila-escritorio" data-fila onclick={e => abrirFicha(ficha, e.detail > 0)}>
                  <Icono nombre={ficha.tipo === 'proyecto' ? 'maletin' : 'libro'} />
                  <span class="fila-principal">{ficha.titulo}</span><small>{ficha.metadatos}</small>
                </button>
              {/each}
            </nav>
          </Tarjeta>
        {:else if activa}
          <div class="columnas-herramienta">
            <Tarjeta titulo={coleccion === 'proyecto' ? 'Proyectos' : coleccion === 'caso' ? 'Casos verificados' : 'Resultados'}>
              <nav aria-label={consultaNormalizada ? 'Resultados de búsqueda' : 'Registros de la biblioteca'} bind:this={listaColeccion} use:navegarFilas>
                {#each visibles as ficha (ficha.id)}
                  <button class="fila-escritorio ficha" data-fila aria-current={activa?.id === ficha.id ? 'true' : undefined}
                    onclick={e => { conPuntero = e.detail > 0; seleccion = ficha.id; }}>
                    <strong title={ficha.titulo}>{ficha.titulo}</strong>
                    {#if ficha.metadatos}<small title={ficha.metadatos}>{ficha.metadatos}</small>{/if}
                  </button>
                {/each}
              </nav>
            </Tarjeta>
            <Tarjeta>
              {#key activa.id}
                <article in:alternarMovimiento={fundido}>
                  <h3>{activa.titulo}</h3>
                  <dl>
                    <div><dt>Colección</dt><dd>{categorias.find(categoria => categoria.id === activa?.tipo)?.titulo}</dd></div>
                    {#if activa.metadatos}<div><dt>Referencia</dt><dd>{activa.metadatos}</dd></div>{/if}
                    {#if activa.fecha}<div><dt>Fecha</dt><dd>{activa.fecha}</dd></div>{/if}
                    {#if activa.similitud !== undefined}<div><dt>Coincidencia</dt><dd>{porcentaje.format(activa.similitud)}</dd></div>{/if}
                  </dl>
                  {#if activa.detalle && activa.detalle !== activa.titulo}<p class="detalle">{activa.detalle}</p>{/if}
                  {#if proyecto && coleccion !== 'proyecto'}
                    <button class="control-vista" onclick={() => proyecto && irProyecto(proyecto.id)}>Abrir proyecto</button>
                  {/if}
                </article>
              {/key}
            </Tarjeta>
          </div>
        {:else if busqueda.tipo !== 'error' && !(coleccion === 'caso' && errorCasos) && !proyectos.error}
          <Tarjeta>
            {#if busqueda.tipo === 'buscando' || proyectos.cargando || (coleccion === 'caso' && cargandoCasos)}
              <CargaEscritorio mensaje={consultaNormalizada ? 'Buscando casos…' : 'Cargando registros…'} />
            {:else if consultaNormalizada}
              <EstadoVacio icono="buscar" titulo="No hay coincidencias en la biblioteca">
                <button class="control-vista" onclick={() => { cambiarColeccion('portada'); void buscar(); }}>Limpiar búsqueda</button>
              </EstadoVacio>
            {:else if coleccion === 'caso' && origenCasos}
              <EstadoVacio icono="libro" titulo={lecturaActual ? 'No hay casos verificados para este commit' : 'Consulta los casos de un commit'}>
                <button class="control-vista" onclick={() => entradaSha?.focus()}>Elegir commit</button>
              </EstadoVacio>
            {:else}
              <EstadoVacio icono="libro" titulo="Todavía no hay proyectos en la biblioteca">
                <button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
              </EstadoVacio>
            {/if}
          </Tarjeta>
        {/if}
        <ComoFunciona>
          {#if coleccion === 'caso'}
            <p>La consulta usa el proyecto y un SHA completo de Git. Si dejas el campo vacío, usa el commit base registrado o HEAD de la carpeta local cuando esté disponible.</p>
          {:else}
            <p>La biblioteca reúne proyectos y casos verificados del motor. La búsqueda consulta registros por problema o cliente.</p>
          {/if}
        </ComoFunciona>
      </PaginaHerramienta>
    </PestanasSeccion>
  {/if}
</section>

<style>
  .fuente-casos { display:flex; align-items:center; flex-wrap:wrap; gap:8px; }
  .fuente-casos input { min-height:32px; padding:0 8px; }
  .buscar { display:flex; align-items:center; gap:6px; padding:0 8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .buscar input { border:0; padding:0; min-width:0; width:min(24cqw,16rem); min-height:30px; color:var(--txt); background:transparent; font:inherit; }
  .ficha { display:grid; gap:3px; }
  .ficha :is(strong,small) { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  article { overflow-wrap:anywhere; }
  article h3 { margin:0; font-size:var(--f-base); user-select:text; }
  dl { margin:10px 0; }
  dl div { display:grid; grid-template-columns:minmax(66px,.5fr) minmax(0,1fr); gap:8px; padding:8px 0; border-bottom:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; font-variant-numeric:tabular-nums; user-select:text; }
  .detalle { line-height:1.55; white-space:pre-wrap; user-select:text; }
  @container aplicacion (max-width:620px) {
    .buscar input { width:140px; }
  }
</style>
