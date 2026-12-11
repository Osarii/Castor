<script lang="ts">
  import PastillaCategoria from '$lib/ui/PastillaCategoria.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import MenuBiblioteca from './MenuBiblioteca.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import DetalleReforzadoPanel from './DetalleReforzado.svelte';
  import { formatearBytes, insigniaSeguridad, nombreTipoSingular, textoAutor, textoLicencia } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { NOTA_ALMACENAMIENTO_QUIMERA, formatearCommitCorto, formatearShaCorto, type ProyectoDestino } from './instalacionModelo';
  import {
    NOTA_APROBACION_REFORZADA, etiquetaEstadoAgenteMcp, tiposReforzados,
    type DetalleReforzado, type ElementoReforzado, type FiltroTipoReforzado, type RespuestaReforzados,
  } from './reforzadoModelo';
  import { servicioReforzado } from './reforzadoServicio';
  let {
    proyecto, respuesta, cargando = false, error = '', preparandoId = null, focoId = null,
    alRecargar, alSolicitarActualizacion, alSolicitarActivacion, alDesactivar, alQuitarElemento, alIrACatalogo, alLimpiarFoco,
  }: {
    proyecto: ProyectoDestino | null; respuesta: RespuestaReforzados | null; cargando?: boolean; error?: string;
    preparandoId?: string | null; focoId?: string | null; alRecargar: () => void;
    alSolicitarActualizacion: (id: string) => void; alSolicitarActivacion: (elemento: ElementoReforzado) => void;
    alDesactivar: (id: string) => Promise<void>; alQuitarElemento: (id: string) => Promise<void>;
    alIrACatalogo: () => void; alLimpiarFoco: () => void;
  } = $props();
  let tipo = $state<FiltroTipoReforzado>('todos');
  let texto = $state('');
  let filaOrigen = $state<HTMLButtonElement>();
  let listaElementos = $state<HTMLElement>();
  let teclado = $state(true);
  let seleccionId = $state<string | null>(null);
  let detalle = $state<DetalleReforzado | null>(null);
  let cargandoDetalle = $state(false);
  let errorDetalle = $state('');
  let confirmarQuitarId = $state<string | null>(null);
  let operandoId = $state<string | null>(null);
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
      const datos = await servicioReforzado().obtenerDetalleReforzado(proyecto.id, id);
      if (actual === turnoDetalle) detalle = datos;
    } catch (e) {
      if (actual === turnoDetalle) {
        detalle = null;
        errorDetalle = limpiarErrorBiblioteca(e, 'No se pudo leer el MCP o plugin instalado.');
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
  async function desactivar(id: string) {
    if (operandoId) return;
    operandoId = id;
    errorAccion = '';
    try {
      await alDesactivar(id);
      if (seleccionId === id) void abrirDetalle(id);
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo desactivar el elemento.');
    } finally {
      operandoId = null;
    }
  }
  async function confirmarQuitar(id: string) {
    if (operandoId) return;
    operandoId = id;
    errorAccion = '';
    try {
      await alQuitarElemento(id);
      if (seleccionId === id) cerrarDetalle();
      confirmarQuitarId = null;
    } catch (e) {
      errorAccion = limpiarErrorBiblioteca(e, 'No se pudo quitar el elemento.');
    } finally {
      operandoId = null;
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
      if (seleccionId && elementosActuales) {
        const actualizado = elementosActuales.find(el => el.id === seleccionId);
        if (!actualizado) {
          cerrarDetalle();
        } else if (detalle && detalle.elemento.id === seleccionId) {
          detalle = { ...detalle, elemento: actualizado };
        }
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
</script>
<PaginaHerramienta cabeceraLocal titulo="MCPs y plugins" ocupado={cargando}>
    {#snippet metricas()}
      <TarjetaMetrica etiqueta="Aprobados" valor={respuesta?.total} />
      <TarjetaMetrica etiqueta="Activos" valor={respuesta?.totalActivos} />
      <TarjetaMetrica etiqueta="Coincidencias" valor={respuesta ? filtrados.length : null} />
    {/snippet}
<section class="reforzados" aria-label="MCPs y plugins con aprobación reforzada">
  {#if !proyecto}
    <Tarjeta><EstadoVacio icono="escudo" titulo="Selecciona o crea un proyecto"
      detalle="Los MCPs y plugins se aprueban y activan por proyecto.">
      <button class="control-vista" onclick={alIrACatalogo}>Explorar catálogo</button>
    </EstadoVacio></Tarjeta>
  {:else}
    <div class="resumen-cabecera tarjeta">
      <div class="meta">
        <p>
          MCPs y plugins en <strong>{proyecto.nombre}</strong>
          {#if respuesta}
            · <span class="mono">{respuesta.totalActivos} {respuesta.totalActivos === 1 ? 'activo' : 'activos'}</span>
            de <span class="mono">{respuesta.elementos.length}</span>
          {/if}
        </p>
      </div>
      <button type="button" class="b chico" disabled={cargando} onclick={alRecargar}>
        <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
        Actualizar lista
      </button>
    </div>
    <ComoFunciona><p>{NOTA_APROBACION_REFORZADA}</p><p>{NOTA_ALMACENAMIENTO_QUIMERA}</p></ComoFunciona>
    {#if respuesta?.compatibilidadAgentes.length}
      <section class="tarjeta panel-agentes" aria-label="Seguridad de MCPs por agente">
        <div class="linea-titulo">
          <Icono nombre="escudo" />
          <strong>Aislamiento y agentes compatibles para MCPs</strong>
        </div>
        <ul class="rejilla-agentes">
          {#each respuesta.compatibilidadAgentes as ag (ag.id)}
            {@const badge = etiquetaEstadoAgenteMcp(ag.estado)}
            <li class="agente-card">
              <div class="top-agente">
                <strong>{ag.nombre}</strong>
                <span class={`pil ${badge.clase}`}>{badge.texto}</span>
              </div>
              <p class="nota">{ag.motivo}</p>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    <div class="barra-filtros">
      <nav class="tipos" aria-label="Filtrar MCPs y plugins">
        <button type="button" class="b chico" aria-pressed={tipo === 'todos'} onclick={() => { tipo = 'todos'; }}>
          Todos {#if respuesta}<span class="cuenta mono">{respuesta.elementos.length}</span>{/if}
        </button>
        {#each tiposReforzados as t (t.id)}
          <button type="button" class="b chico" aria-pressed={tipo === t.id} onclick={() => { tipo = t.id; }}>
            {t.nombre} {#if respuesta}<span class="cuenta mono">{respuesta.conteos[t.id] ?? 0}</span>{/if}
          </button>
        {/each}
      </nav>
      <div class="campo buscador">
        <label for="busqueda-reforzados">Buscar MCP o plugin</label>
        <div class="entrada">
          <Icono nombre="buscar" />
          <input id="busqueda-reforzados" type="search" bind:value={texto} maxlength="80" placeholder="Nombre, categoría o ruta" />
          {#if texto}
            <button type="button" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda">
              <Icono nombre="cerrar" />
            </button>
          {/if}
        </div>
      </div>
    </div>
    {#if error}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx"><strong>No se pudo leer «MCPs y plugins»</strong><span>{error}</span></div>
        <button type="button" class="b chico" onclick={alRecargar}>Reintentar</button>
      </div>
    {/if}
    {#if errorAccion}
      <div class="banda" role="alert">
        <Icono nombre="alerta" />
        <div class="tx"><strong>Error en la acción</strong><span>{errorAccion}</span></div>
        <button type="button" class="b chico fantasma" onclick={() => { errorAccion = ''; }}>Cerrar</button>
      </div>
    {/if}
    {#if cargando && !respuesta}
      <div class="esqueleto esqueleto-lista" role="status" aria-label="Cargando MCPs y plugins"><i></i><i></i><i></i></div>
    {:else if respuesta && respuesta.elementos.length === 0}
      <Tarjeta><EstadoVacio icono="descargar" titulo={`Sin MCPs ni plugins en ${proyecto.nombre}`}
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
                {@const seg = insigniaSeguridad(el.skillspector)}
                {@const preparandoEste = preparandoId === el.id}
                {@const ocup = preparandoId !== null || operandoId !== null}
                <li class="tarjeta-interactiva" class:activo={seleccionId === el.id}>
                  <button type="button" class="item-principal" aria-current={seleccionId === el.id ? 'true' : undefined} onclick={(e) => abrirDetalle(el.id, e)}>
                    <div class="item-top">
                      <div class="item-titulo">
                        <strong>{el.name}</strong>
                        <PastillaCategoria texto={nombreTipoSingular(el.tipo)} />
                        <span class={`pil ${el.activo ? 'trabajando' : 'necesita'}`}>
                          {el.activo ? 'Activo (Claude aislado)' : el.analisis.tieneContenidoActivable ? 'Pendiente de aprobación' : 'Solo lectura'}
                        </span>
                      </div>
                      <span class={`pil ${seg.clase}`}>{seg.etiqueta}</span>
                    </div>
                    <p class="desc">{el.description || 'Sin descripción indicada.'}</p>
                    <div class="item-meta">
                      <span>Ejecuta: <strong>{el.analisis.ejecuciones.length}</strong></span>
                      <span>Conexiones: <strong>{el.analisis.conexiones.length}</strong></span>
                      {#if el.analisis.componentesBloqueados.length > 0}
                        <span class="bloq">Bloqueados: <strong>{el.analisis.componentesBloqueados.length}</strong></span>
                      {/if}
                      <span>Autor: <strong>{textoAutor(el.author)}</strong></span>
                      <span>Licencia: <strong>{textoLicencia(el.license)}</strong></span>
                      <span class="mono" title={el.commitSha}>commit:{formatearCommitCorto(el.commitSha)}</span>
                      <span class="mono" title={el.sha256Total}>sha256:{formatearShaCorto(el.sha256Total)}</span>
                      <span class="mono">{formatearBytes(el.bytesTotales)}</span>
                    </div>
                  </button>
                  <MenuBiblioteca nombre={el.name}>
                    {#if el.activo}
                      <button type="button" class="b chico peligro" disabled={ocup} onclick={() => desactivar(el.id)}>
                        <Icono nombre="candado" />
                        Desactivar
                      </button>
                    {:else if el.analisis.tieneContenidoActivable}
                      <button type="button" class="b chico primario" disabled={ocup} onclick={() => alSolicitarActivacion(el)}>
                        <Icono nombre="escudo" />
                        Activar (2.ª confirmación)
                      </button>
                    {:else}
                      <span class="pil error">Solo lectura (hooks/ajustes/mods bloqueados)</span>
                    {/if}
                    <button type="button" class="b chico" data-cierra-popover onclick={(e) => abrirDetalle(el.id, e)}>
                      <Icono nombre="ojo" />
                      Inspeccionar
                    </button>
                    <button type="button" class="b chico" disabled={ocup} onclick={() => alSolicitarActualizacion(el.id)}>
                      <Icono nombre="girando" clase={preparandoEste ? 'gira' : ''} />
                      {preparandoEste ? 'Comprobando…' : 'Actualizar'}
                    </button>
                    {#if confirmarQuitarId === el.id}
                      <span class="grupo-confirmar">
                        <button type="button" class="b chico peligro" disabled={operandoId !== null} onclick={() => confirmarQuitar(el.id)}>
                          Confirmar quitar
                        </button>
                        <button type="button" class="b chico fantasma" disabled={operandoId !== null} onclick={() => { confirmarQuitarId = null; }}>
                          Cancelar
                        </button>
                      </span>
                    {:else}
                      <button type="button" class="b chico peligro" disabled={ocup} onclick={() => { confirmarQuitarId = el.id; }}>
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
            <DetalleReforzadoPanel
                {detalle}
                cargando={cargandoDetalle}
                error={errorDetalle}
                preparandoActualizacion={preparandoId === seleccionId}
                operando={operandoId === seleccionId}
                alCerrar={cerrarDetalle}
                alReintentar={() => { if (seleccionId) void abrirDetalle(seleccionId); }}
                {alSolicitarActivacion}
                alDesactivar={desactivar}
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
  .reforzados { display: grid; gap: 0.875rem; min-width: 0; color: var(--txt); }
  p { margin: 0; color: var(--txt2); line-height: 1.5; overflow-wrap: anywhere; }
  .resumen-cabecera { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.6rem 1rem; padding: 0.75rem 0.95rem; }
  .barra-filtros { display: flex; flex-wrap: wrap; align-items: end; justify-content: space-between; gap: 0.6rem 1rem; }
  .meta { display: grid; gap: 0.2rem; min-width: 0; flex: 1 1 18rem; }
  .panel-agentes { display: grid; gap: 0.6rem; padding: 0.8rem 0.95rem; }
  .linea-titulo { display: flex; flex-wrap: wrap; align-items: center; gap: 0.45rem; font-size: var(--f-base); }
  .linea-titulo :global(.ic) { color: var(--pri-t); flex: none; }
  .rejilla-agentes { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr)); gap: 0.5rem; list-style: none; margin: 0; padding: 0; }
  .agente-card { display: grid; gap: 0.25rem; padding: 0.6rem 0.7rem; border: 1px solid var(--linea); border-radius: var(--r-sm); background: var(--campo); align-content: start; }
  .top-agente { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.35rem; }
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
  .bloq strong { color: var(--rojo); }
  @container biblioteca (max-width: 520px) {
    .buscador { max-width: none; width: 100%; }
  }
</style>
