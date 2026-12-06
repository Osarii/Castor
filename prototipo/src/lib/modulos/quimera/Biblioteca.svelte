<script lang="ts">
  import { onMount } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import { proyectos, chats, cargarProyectos, normalizarErrorServidor } from '$lib/estado';
  import { irProyecto } from '$lib/estado/navegacion.svelte';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PortadaApp from '$lib/ui/PortadaApp.svelte';
  import { leerCasosVerificados, resolverBaseCasos } from '$lib/modulos/cerebro/casosVerificados';
  import { baseCasos, permiteLeerHead } from '$lib/modulos/cerebro/cerebroVistaModelo';
  import type { CasoMemoria } from '$lib/servicios/objetivos';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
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
  let lectura = $state.raw<{ id: string; casos: CasoMemoria[]; hora: number }>();
  let errorCasos = $state(''), cargandoCasos = $state(false);
  const origenCasos = $derived(proyectos.lista.find(p => p.id === proyectoElegido) ?? proyectos.lista[0]);
  const carpeta = $derived(origenCasos?.repo || chats.contextos[origenCasos?.id ?? '']?.repo || '');
  const referencia = $derived(origenCasos?.base_commit || chats.contextos[origenCasos?.id ?? '']?.base_commit);
  const verificados = $derived(lectura && lectura.id === origenCasos?.id ? lectura.casos : []);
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
  const cargaColeccion = $derived(proyectos.cargando || (coleccion === 'caso' && cargandoCasos));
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
    void resolverBaseCasos(repo, base).then(commit => leerCasosVerificados(p.trabajo_id || p.id, commit))
      .then(casos => { if (vigente) lectura = { id: p.id, casos, hora: Date.now() }; })
      .catch(err => { if (vigente) errorCasos = normalizarErrorServidor(err).mensaje; })
      .finally(() => { if (vigente) cargandoCasos = false; });
    return () => { vigente = false; };
  });

  function abrirProyecto(id: string) {

    irProyecto(id);
  }
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Biblioteca">
  <BarraHerramientas titulo="Biblioteca">
    {#if nativa}
      <label class="buscar">
        <Icono nombre="buscar" />
        <input type="search" bind:value={consulta} placeholder="Buscar problema o cliente" aria-label="Buscar en la biblioteca"
          oninput={e => { conPuntero = false; coleccion = e.currentTarget.value.trim() ? 'todos' : 'portada'; }} onkeydown={e => { if (e.key === 'Escape' && consulta) { e.stopPropagation(); consulta = ''; coleccion = 'portada'; } }} />
      </label>
    {/if}
  </BarraHerramientas>
  {#if !nativa}
    <div class="inspector-escritorio" data-momento-contenido>
      <EstadoVacio icono="libro" titulo="Biblioteca de Quimera" detalle="Abre la app de escritorio para consultar tu biblioteca." />
    </div>
  {:else}
    <PestanasSeccion etiqueta="Colecciones"
      activa={coleccion} seleccionar={(id, e) => {
        conPuntero = e.detail > 0; coleccion = id as typeof coleccion;
        if (id !== 'todos') consulta = '';
      }}
      secciones={[{ filas: [{ id: 'portada', titulo: 'Portada', icono: 'mosaico' }] },
        { titulo: 'Colecciones', filas: categorias.filter(c => c.id !== 'todos' || !!consultaNormalizada).map(c => ({
          ...c, cantidad: c.id === 'proyecto' ? proyectos.lista.length : c.id === 'caso' ? verificados.length : visibles.length,
        })) }]}>
      {#if coleccion === 'portada'}
        <PortadaApp titulo="Portada de biblioteca" icono="libro" vacio={proyectos.cargando ? 'Cargando biblioteca…' : 'No hay proyectos ni casos verificados'}
          subtitulo={lectura && lectura.id === origenCasos?.id ? `Leído a las ${new Date(lectura.hora).toLocaleTimeString('es-CR', { hour: '2-digit', minute: '2-digit' })}` : undefined}
          aviso={proyectos.error ? { titulo: 'Proyectos sin actualizar', detalle: proyectos.error.mensaje, error: true, accion: 'Reintentar', abrir: cargarProyectos }
            : errorCasos ? { titulo: 'No se pudieron consultar los casos', detalle: errorCasos, error: true, accion: 'Reintentar', abrir: () => consultaCasos++ } : undefined}
          metricas={registros.length ? [{ etiqueta: 'Proyectos', valor: proyectos.lista.length },
            ...(lectura?.id === origenCasos?.id ? [{ etiqueta: 'Casos verificados', valor: verificados.length }] : [])] : []}
          tituloFilas="Registros" filas={registros.slice(0, 6).map(f => ({
            id: f.id, identificador: f.tipo === 'proyecto' ? f.proyecto : f.metadatos, titulo: f.titulo, detalle: f.metadatos, abrir: e => { conPuntero = e.detail > 0; coleccion = f.tipo; seleccion = f.id; },
          }))} />
      {:else}
      {#if coleccion === 'caso'}
        <form class="fuente-casos" onsubmit={e => { e.preventDefault(); sha = String(new FormData(e.currentTarget).get('sha') ?? '').trim(); consultaCasos++; }}>
          <select class="control-vista" aria-label="Proyecto de los casos verificados" value={origenCasos?.id} onchange={e => { proyectoElegido = e.currentTarget.value; sha = ''; }}>
            {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
          </select>
          {#key origenCasos?.id}<input name="sha" aria-label="SHA del commit base" placeholder="SHA del commit base" maxlength="40" pattern="[a-fA-F0-9]{40}" required={!baseCasos(referencia) && !permiteLeerHead(carpeta, referencia)} />{/key}
          <button class="control-vista" disabled={cargandoCasos || !origenCasos}>Consultar casos</button>
        </form>
      {/if}
      <div class="division-escritorio registros">
        <nav class="lateral-escritorio" aria-label={consultaNormalizada ? 'Resultados de búsqueda' : 'Registros de la biblioteca'} use:navegarFilas>
          <h3 class="titulo-lista-escritorio">{consultaNormalizada ? 'Resultados' : 'Registros'} <span class="conteo">{visibles.length}</span></h3>
          {#if busqueda.tipo === 'buscando' || (!consultaNormalizada && cargaColeccion && !visibles.length)}
            <CargaEscritorio mensaje={consultaNormalizada ? 'Buscando casos…' : 'Cargando registros…'} />
          {/if}
          {#each visibles as ficha (ficha.id)}
            <button class="fila-escritorio ficha" data-fila aria-current={activa?.id === ficha.id ? 'true' : undefined}
              onclick={e => { conPuntero = e.detail > 0; seleccion = ficha.id; }}>
              <span class="registro-titulo"><strong title={ficha.titulo}>{ficha.titulo}</strong>
                {#if ficha.tipo === 'proyecto' && ficha.proyecto}<code title={ficha.proyecto}>{ficha.proyecto.slice(0, 8)}</code>{/if}</span>
              {#if ficha.metadatos}<small title={ficha.metadatos}>{ficha.metadatos}</small>{/if}
            </button>
          {/each}
        </nav>
        <div class="inspector-escritorio">
          {#if busqueda.tipo === 'error'}
            <EstadoVacio tipo="error" titulo="No se pudo consultar la biblioteca" detalle={busqueda.mensaje}>
              <button class="control-vista" onclick={() => revision++}>Reintentar</button>
            </EstadoVacio>
          {:else if coleccion === 'caso' && errorCasos}
            <EstadoVacio tipo="error" titulo="No se pudieron consultar los casos" detalle={errorCasos}>
              <button class="control-vista" onclick={() => consultaCasos++}>Reintentar</button>
            </EstadoVacio>
          {/if}
          {#if activa}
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
                {#if proyecto}
                  <button class="control-vista primaria-vista" use:relleno onclick={() => abrirProyecto(proyecto.id)}>
                    <EtiquetaRodante>Abrir proyecto</EtiquetaRodante>
                  </button>
                {/if}
              </article>
            {/key}
          {:else if busqueda.tipo === 'sin-coincidencias' || busqueda.tipo === 'resultados'}
            <EstadoVacio icono="buscar" titulo="Sin coincidencias en esta colección" detalle="Prueba con otro problema o cliente, o elige otra colección." />
          {:else if !consultaNormalizada && !cargaColeccion && !errorCasos}
            <EstadoVacio icono="libro" titulo="La colección está vacía" detalle="Usa la búsqueda para encontrar casos relacionados por problema o cliente." />
          {/if}
        </div>
      </div>
      {/if}
    </PestanasSeccion>
  {/if}
</section>

<style>
  .fuente-casos { display:flex; align-items:center; flex-wrap:wrap; gap:6px; padding:var(--espacio-inspector); }
  .fuente-casos input { min-height:32px; padding:0 8px; }
  .registros { grid-template-columns:minmax(125px,.85fr) minmax(0,1.35fr); }
  .buscar { display:flex; align-items:center; gap:6px; padding:0 8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  .buscar input { border:0; padding:0; min-width:0; width:min(24cqw,16rem); min-height:30px; color:var(--txt); background:transparent; font:inherit; }
  .conteo { float:inline-end; font-variant-numeric:tabular-nums; }
  .ficha { display:grid; gap:3px; }
  .registro-titulo { display:flex; min-width:0; justify-content:space-between; gap:6px; }
  .ficha :is(strong,small) { overflow:hidden; white-space:nowrap; text-overflow:ellipsis; }
  .inspector-escritorio { display:grid; align-content:start; gap:8px; overflow-wrap:anywhere; }
  article h3 { margin:0; font-size:var(--f-base); user-select:text; }
  dl { margin:10px 0; }
  dl div { display:grid; grid-template-columns:minmax(66px,.5fr) minmax(0,1fr); gap:8px; padding:8px 0; border-bottom:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; font-variant-numeric:tabular-nums; user-select:text; }
  .detalle { line-height:1.55; white-space:pre-wrap; user-select:text; }
  @container aplicacion (max-width:620px) {
    .buscar input { width:140px; }
  }
  @container aplicacion (max-width:400px) {
    .registros { grid-template-columns:minmax(0,1fr); }
  }
</style>
