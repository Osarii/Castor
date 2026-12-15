<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { contarValoresDistintos } from '$lib/ui/pagina/metricasHerramientasModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import AvisoCopiaBiblioteca from './AvisoCopiaBiblioteca.svelte';
  import MenuBiblioteca from './MenuBiblioteca.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import UsarSiempre from './UsarSiempre.svelte';
  import DetalleInstaladoPanel from './DetalleInstalado.svelte';
  import UsoAgentesBiblioteca from './UsoAgentesBiblioteca.svelte';
  import {
    formatearBytes, formatearFechaUnix,
    insigniaSeguridad, nombreTipoSingular,
    textoAutor,
    textoLicencia,
  } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import {
    NOTA_ALMACENAMIENTO_QUIMERA,
    formatearCommitCorto,
    formatearShaCorto,
    tiposInstalables,
    type DetalleInstalado,
    type FiltroTipoInstalado,
    type ProyectoDestino,
    type RespuestaInstalados,
  } from './instalacionModelo';
  import { servicioInstalacion } from './instalacionServicio';
  let {
    proyecto,
    respuesta,
    cargando = false,
    error = '',
    preparandoId = null,
    focoId = null,
    alRecargar,
    alSolicitarActualizacion,
    alQuitarElemento,
    desinstalando, alDesinstalar,
    alIrACatalogo,
    alLimpiarFoco,
  }: {
    proyecto: ProyectoDestino | null;
    respuesta: RespuestaInstalados | null;
    cargando?: boolean;
    error?: string;
    preparandoId?: string | null;
    focoId?: string | null;
    alRecargar: () => void;
    alSolicitarActualizacion: (id: string) => void;
    desinstalando: boolean; alDesinstalar: (id: string) => void;
    alQuitarElemento: (id: string) => Promise<void>;
    alIrACatalogo: () => void;
    alLimpiarFoco: () => void;
  } = $props();
  let tipo = $state<FiltroTipoInstalado>('todos');
  let texto = $state('');
  let filaOrigen = $state<HTMLButtonElement>();
  let listaElementos = $state<HTMLElement>();
  let teclado = $state(true);
  let seleccionId = $state<string | null>(null);
  let detalle = $state<DetalleInstalado | null>(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');
  let confirmarQuitarId = $state<string | null>(null);
  let quitandoId = $state<string | null>(null);
  let errorAccion = $state('');
  let turnoDetalle = 0;
  async function abrirDetalle(id: string, evento?: MouseEvent) {
    if (evento?.currentTarget instanceof HTMLButtonElement) {
      filaOrigen = evento.currentTarget.closest('li')?.querySelector<HTMLButtonElement>('.item-principal') ?? evento.currentTarget;
      teclado = evento.detail === 0;
    } else {
      teclado = true;
    }
    if (seleccionId !== id) detalle = null;
    if (!proyecto) return;
    seleccionId = id;
    const actual = ++turnoDetalle;
    cargandoDetalle = true;
    errorDetalle = '';
    try {
      const datos = await servicioInstalacion().obtenerDetalleInstalado(proyecto.id, id);
      if (actual === turnoDetalle) detalle = datos;
    } catch (e) {
      if (actual === turnoDetalle) {
        detalle = null;
        errorDetalle = limpiarErrorBiblioteca(e, 'No se pudo leer el elemento instalado.');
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
    if (listaElementos?.closest('.cuerpo')?.contains(document.activeElement)) {
      (filaOrigen?.isConnected ? filaOrigen : listaElementos?.querySelector<HTMLButtonElement>('button.item-principal'))?.focus();
    }
    filaOrigen = undefined;
  }
  async function confirmarQuitar(id: string) {
    if (quitandoId) return;
    quitandoId = id;
    errorAccion = '';
    try {
      await alQuitarElemento(id);
      if (seleccionId === id) cerrarDetalle();
      confirmarQuitarId = null;
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo quitar el elemento.');
    } finally {
      quitandoId = null;
    }
  }
  let ultimoProyectoId: string | null = null;
  $effect(() => {
    const proyId = proyecto?.id ?? null;
    const elementosActuales = respuesta?.elementos ?? null;
    untrack(() => {
      if (proyId !== ultimoProyectoId) {
        ultimoProyectoId = proyId;
        cerrarDetalle();
        confirmarQuitarId = null;
        errorAccion = '';
        return;
      }
      if (seleccionId && elementosActuales && !elementosActuales.some(el => el.id === seleccionId)) {
        cerrarDetalle();
      }
    });
  });
  $effect(() => {
    const id = focoId;
    const proyId = proyecto?.id;
    untrack(() => {
      if (id && proyId) {
        void abrirDetalle(id);
        alLimpiarFoco();
      }
    });
  });
  const filtrados = $derived.by(() => {
    const lista = respuesta?.elementos ?? [];
    const palabras = texto.trim().toLowerCase().split(/\s+/).filter(Boolean).slice(0, 8);
    return lista.filter(el => {
      if (tipo !== 'todos' && el.tipo !== tipo) return false;
      if (!palabras.length) return true;
      const bolsa = `${el.name} ${el.description} ${el.category} ${el.path} ${el.author ?? ''}`.toLowerCase();
      return palabras.every(p => bolsa.includes(p));
    });
  });
  const firmaInstalados = $derived(
    (respuesta?.elementos ?? []).map(el => `${el.id}:${el.sha256Total}`).join('|'),
  );
</script>
<PaginaHerramienta cabeceraLocal titulo="Instaladas" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Instaladas" valor={respuesta?.total} />
      <TarjetaMetrica etiqueta="Tipos instalados" valor={respuesta ? contarValoresDistintos(respuesta.elementos.map(e => e.tipo)) : null} />
      <TarjetaMetrica etiqueta="Coincidencias" valor={respuesta ? filtrados.length : null} />
    {/snippet}
<section class="instalados" aria-label="Mis instalados">
  {#if !proyecto}
    <Tarjeta><EstadoVacio icono="maletin" titulo="Selecciona o crea un proyecto"
      detalle="Las skills instaladas se guardan en este equipo y cada proyecto elige cuáles usa.">
      <button class="control-vista" onclick={alIrACatalogo}>Explorar catálogo</button>
    </EstadoVacio></Tarjeta>
  {:else}
    <div class="resumen-cabecera tarjeta">
      <div class="meta">
        <p>
          Instalados en <strong>{proyecto.nombre}</strong>
          {#if respuesta}
            · {respuesta.total} elementos
          {/if}
        </p>
      </div>
      <button type="button" class="b chico" disabled={cargando} onclick={alRecargar}>
        <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
        Actualizar lista
      </button>
    </div>
    <ComoFunciona>
      <p>{NOTA_ALMACENAMIENTO_QUIMERA}</p>
      {#if respuesta}<p class="mono">{respuesta.ubicacion}</p>{/if}
    </ComoFunciona>
    <UsoAgentesBiblioteca proyectoId={proyecto.id} {firmaInstalados} />
    <div class="barra-filtros">
      <nav class="tipos" aria-label="Filtrar instalados por tipo">
        <button type="button" class="b chico" aria-pressed={tipo === 'todos'} onclick={() => { tipo = 'todos'; }}>
          Todos
          {#if respuesta}<span class="cuenta mono">{respuesta.elementos.length}</span>{/if}
        </button>
        {#each tiposInstalables as t (t.id)}
          <button type="button" class="b chico" aria-pressed={tipo === t.id} onclick={() => { tipo = t.id; }}>
            {t.nombre}
            {#if respuesta}<span class="cuenta mono">{respuesta.conteos[t.id] ?? 0}</span>{/if}
          </button>
        {/each}
      </nav>
      <div class="campo buscador">
        <label for="busqueda-instalados">Buscar en instalados</label>
        <div class="entrada">
          <Icono nombre="buscar" />
          <input
            id="busqueda-instalados"
            type="search"
            bind:value={texto}
            maxlength="80"
            placeholder="Nombre, categoría o ruta"
          />
          {#if texto}
            <button type="button" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda de instalados">
              <Icono nombre="cerrar" />
            </button>
          {/if}
        </div>
      </div>
    </div>
    {#if error}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>No se pudo leer «Mis instalados»</strong>
          <span>{error}</span>
        </div>
        <button type="button" class="b chico" onclick={alRecargar}>Reintentar</button>
      </div>
    {/if}
    {#if errorAccion}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx">
          <strong>Error en la acción</strong>
          <span>{errorAccion}</span>
        </div>
        <button type="button" class="b chico fantasma" onclick={() => { errorAccion = ''; }}>Cerrar</button>
      </div>
    {/if}
    {#if cargando && !respuesta}
      <div class="esqueleto esqueleto-lista" role="status" aria-label="Cargando elementos instalados">
        <i></i><i></i><i></i>
      </div>
    {:else if respuesta && respuesta.elementos.length === 0}
      <Tarjeta><EstadoVacio icono="descargar" titulo={`Sin elementos instalados en ${proyecto.nombre}`}
        detalle="Consulta el catálogo para revisar los archivos y las condiciones de instalación.">
        <button class="control-vista" onclick={alIrACatalogo}>Ir al catálogo</button>
      </EstadoVacio></Tarjeta>
    {:else if respuesta}
      <div class="cuerpo" class:con-detalle={seleccionId !== null} class:inspector-fijo={filtrados.length > 0}>
        <div class="columna-lista">
          {#if filtrados.length === 0}
            <Tarjeta><EstadoVacio icono="buscar" titulo="Sin coincidencias"
              detalle="Cambia el tipo o el texto de búsqueda.">
              <button class="control-vista" onclick={() => { tipo = 'todos'; texto = ''; }}>Limpiar filtros</button>
            </EstadoVacio></Tarjeta>
          {:else}
            <Tarjeta titulo="Inventario">
            <ul class="lista-inventario" bind:this={listaElementos} use:navegarFilas={'button.item-principal'}>
              {#each filtrados as el (el.id)}
                {@const copia = respuesta?.revisiones?.find(copia => copia.id === el.id)}
                {@const seg = insigniaSeguridad(copia ? copia.revision : el.skillspector)}
                {@const preparandoEste = preparandoId === el.id}
                {@const quitandoEste = quitandoId === el.id}
                <li class="tarjeta-interactiva" class:activo={seleccionId === el.id}>
                  <button
                    type="button"
                    class="item-principal"
                    aria-current={seleccionId === el.id ? 'true' : undefined}
                    onclick={(e) => abrirDetalle(el.id, e)}
                    oncontextmenu={e => void menuEntidad(e, { tipo: 'skill', abrir: () => void abrirDetalle(el.id), ruta: respuesta?.ubicacion })}
                  >
                    <div class="item-top">
                      <div class="item-titulo">
                        <strong>{el.name}</strong>
                        <span class="pil trabajando">Instalado</span>
                        <PastillaCategoria texto={nombreTipoSingular(el.tipo)} />
                        <PastillaCategoria texto={el.category} />
                      </div>
                      <span class={`pil ${seg.clase}`}>{seg.etiqueta}</span>
                    </div>
                    <p class="desc">{el.description || 'Sin descripción indicada.'}</p>
                    <div class="item-meta">
                      <span>Autor: <strong>{textoAutor(el.author)}</strong></span>
                      <span>Licencia: <strong>{textoLicencia(el.license)}</strong></span>
                      <span class="mono" title={el.commitSha}>commit:{formatearCommitCorto(el.commitSha)}</span>
                      <span class="mono" title={el.sha256Total}>sha256:{formatearShaCorto(el.sha256Total)}</span>
                      <span class="mono">{el.archivos.length} {el.archivos.length === 1 ? 'archivo' : 'archivos'} · {formatearBytes(el.bytesTotales)}</span>
                      <span>Actualizado: {formatearFechaUnix(el.actualizadoEn)}</span>
                    </div>
                  </button>
                  {#if proyecto.id === 'equipo' && el.tipo === 'skills'}<UsarSiempre id={el.id} deshabilitado={copia?.bloqueada} />{/if}
                  {#if copia}<AvisoCopiaBiblioteca {copia} {desinstalando} alDesinstalar={() => alDesinstalar(el.id)} />{/if}
                  <MenuBiblioteca nombre={el.name}>
                    <button type="button" class="b chico" data-cierra-popover onclick={(e) => abrirDetalle(el.id, e)}>
                      <Icono nombre="ojo" />
                      Ver archivos
                    </button>
                    <button
                      type="button"
                      class="b chico"
                      disabled={preparandoId !== null || quitandoId !== null || copia?.bloqueada}
                      onclick={() => alSolicitarActualizacion(el.id)}
                    >
                      <Icono nombre="girando" clase={preparandoEste ? 'gira' : ''} />
                      {preparandoEste ? 'Comprobando…' : 'Actualizar'}
                    </button>
                    {#if !copia?.bloqueada && confirmarQuitarId === el.id}
                      <span class="grupo-confirmar">
                        <button
                          type="button"
                          class="b chico peligro"
                          disabled={quitandoId !== null}
                          onclick={() => confirmarQuitar(el.id)}
                        >
                          {quitandoEste ? 'Quitando…' : 'Confirmar quitar'}
                        </button>
                        <button
                          type="button"
                          class="b chico fantasma"
                          disabled={quitandoId !== null}
                          onclick={() => { confirmarQuitarId = null; }}
                        >
                          Cancelar
                        </button>
                      </span>
                    {:else if !copia?.bloqueada}
                      <button
                        type="button"
                        class="b chico peligro"
                        disabled={preparandoId !== null || quitandoId !== null}
                        onclick={() => { confirmarQuitarId = el.id; }}
                      >
                        <Icono nombre="cerrar" />
                        Quitar
                      </button>
                    {/if}
                  </MenuBiblioteca>
                </li>
              {/each}
            </ul>
            </Tarjeta>
          {/if}
        </div>
        {#if seleccionId !== null}
          {#key seleccionId}
          <InspectorBiblioteca {teclado} enfocar={teclado && !!filaOrigen} alCerrar={cerrarDetalle}>
            <DetalleInstaladoPanel
                {detalle}
                cargando={cargandoDetalle}
                error={errorDetalle}
                preparandoActualizacion={preparandoId === seleccionId}
                quitando={quitandoId === seleccionId}
                alCerrar={cerrarDetalle}
                alReintentar={() => { if (seleccionId) void abrirDetalle(seleccionId); }}
                alActualizar={alSolicitarActualizacion}
                alQuitar={confirmarQuitar}
              />
          </InspectorBiblioteca>
        {/key}
        {:else if filtrados.length}
          <p class="inspector-vacio estado-escritorio">Selecciona un elemento para ver su ficha.</p>
        {/if}
      </div>
    {/if}
  {/if}
</section>
</PaginaHerramienta>
<style>
  .instalados { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  p { margin: 0; color: var(--txt2); line-height: 1.5; overflow-wrap: anywhere; }
  .resumen-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.6rem 1rem; padding: 0.75rem 0.95rem; }
  .barra-filtros { display: flex; flex-wrap: wrap; align-items: end; justify-content: space-between; gap: 0.6rem 1rem; }
  .meta { display: grid; gap: 0.2rem; min-width: 0; flex: 1 1 18rem; }
  .tipos { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .buscador { flex: 1 1 14rem; max-width: 24rem; }
  .columna-lista { display: grid; gap: 0.75rem; min-width: 0; }
  .item-principal { display: grid; gap: 0.45rem; text-align: left; width: 100%; color: var(--txt); border-radius: var(--r-sm); }
  .item-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.4rem 0.75rem; }
  .item-titulo { display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem; min-width: 0; }
  .item-titulo strong { font-size: 0.9375rem; font-weight: 650; overflow-wrap: anywhere; }
  .desc { font-size: var(--f-base); color: var(--txt2); line-height: 1.45; }
  .item-meta { display: flex; flex-wrap: wrap; gap: 0.3rem 0.85rem; font-size: var(--f-sec); color: var(--txt3); }
  .item-meta strong { color: var(--txt2); font-weight: 600; }
  @container biblioteca (max-width: 520px) { .buscador { max-width: none; width: 100%; } }
</style>
