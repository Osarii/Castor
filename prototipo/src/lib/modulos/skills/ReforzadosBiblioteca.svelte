<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import MenuBiblioteca from './MenuBiblioteca.svelte';
  import InspectorBiblioteca from './InspectorBiblioteca.svelte';
  import DetalleReforzadoPanel from './DetalleReforzado.svelte';
  import { formatearBytes, insigniaSeguridad, nombreTipoSingular } from './catalogoModelo';
  import { limpiarErrorBiblioteca } from './catalogoServicio';
  import { NOTA_ALMACENAMIENTO_QUIMERA, type ProyectoDestino } from './instalacionModelo';
  import {
    NOTA_APROBACION_REFORZADA,
    etiquetaEstadoAgenteMcp,
    tiposReforzados,
    type DetalleReforzado,
    type ElementoReforzado,
    type FiltroTipoReforzado,
    type RespuestaReforzados,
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
  let ayudaAbierta = $state(false);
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
    if (listaElementos?.closest('.vista-dividida')?.contains(document.activeElement)) {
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

  const resumenLinea = $derived.by(() => {
    if (!proyecto) return '';
    if (!respuesta) return `MCPs y plugins en ${proyecto.nombre}`;
    return `${respuesta.totalActivos} ${respuesta.totalActivos === 1 ? 'activo' : 'activos'} de ${respuesta.total} aprobados en ${proyecto.nombre} · ${filtrados.length} ${filtrados.length === 1 ? 'coincidencia' : 'coincidencias'}`;
  });
</script>
<div class="vista-dividida" class:con-detalle={seleccionId !== null}>
  <PaginaQuimera etiqueta="MCPs y plugins con aprobación reforzada">
    <section class="reforzados" aria-label="MCPs y plugins con aprobación reforzada">
      <header class="cabecera-seccion">
        <div class="titulo-linea">
          <h1>MCPs y plugins</h1>
          {#if resumenLinea}<p class="resumen-callado">{resumenLinea}</p>{/if}
        </div>
        {#if proyecto}
          <BotonPagina variante="suave" tamano="fila" disabled={cargando} ocupado={cargando} textoOcupado="Actualizando…" onclick={alRecargar}>
            Actualizar lista
          </BotonPagina>
        {/if}
      </header>

      {#if !proyecto}
        <VacioPagina frase="Seleccioná o creá un proyecto. Los MCPs y plugins se aprueban y activan por proyecto.">
          {#snippet accion()}<BotonPagina variante="lleno" tamano="fila" onclick={alIrACatalogo}>Explorar catálogo</BotonPagina>{/snippet}
        </VacioPagina>
      {:else}
        <div class="filtros-linea">
          <div class="buscador">
            <Icono nombre="buscar" tamano={16} />
            <input id="busqueda-reforzados" type="search" aria-label="Buscar MCP o plugin" bind:value={texto} maxlength="80" placeholder="Buscar por nombre, categoría o ruta" />
            {#if texto}
              <button type="button" class="limpiar-btn" onclick={() => { texto = ''; }} aria-label="Limpiar búsqueda">
                <Icono nombre="cerrar" tamano={14} />
              </button>
            {/if}
          </div>

          <nav class="tipos" aria-label="Filtrar MCPs y plugins">
            <button type="button" class="filtro-btn" aria-pressed={tipo === 'todos'} onclick={() => { tipo = 'todos'; }}>
              Todos{#if respuesta} · {respuesta.elementos.length}{/if}
            </button>
            {#each tiposReforzados as t (t.id)}
              <button type="button" class="filtro-btn" aria-pressed={tipo === t.id} onclick={() => { tipo = t.id; }}>
                {t.nombre}{#if respuesta} · {respuesta.conteos[t.id] ?? 0}{/if}
              </button>
            {/each}
          </nav>
        </div>

        {#if error}
          <div class="aviso-error" role="alert">
            <div class="tx"><strong><Icono nombre="alerta" tamano={15} /> No se pudo leer «MCPs y plugins»</strong><span>{error}</span></div>
            <BotonPagina variante="suave" tamano="fila" onclick={alRecargar}>Reintentar</BotonPagina>
          </div>
        {/if}

        {#if errorAccion}
          <div class="aviso-error" role="alert">
            <div class="tx"><strong><Icono nombre="alerta" tamano={15} /> Error en la acción</strong><span>{errorAccion}</span></div>
            <BotonPagina variante="discreto" tamano="fila" onclick={() => { errorAccion = ''; }}>Cerrar</BotonPagina>
          </div>
        {/if}

        {#if cargando && !respuesta}
          <div class="silueta-lista" role="status" aria-label="Cargando MCPs y plugins"><i></i><i></i><i></i></div>
        {:else if respuesta && respuesta.elementos.length === 0}
          <VacioPagina frase={`Sin MCPs ni plugins en ${proyecto.nombre}. Consultá el catálogo para revisar los archivos y las condiciones de instalación.`}>
            {#snippet accion()}<BotonPagina variante="lleno" tamano="fila" onclick={alIrACatalogo}>Ir al catálogo</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if respuesta}
          <div class="columna-lista">
            {#if filtrados.length === 0}
              <VacioPagina frase="Sin coincidencias. Cambiá el tipo o el texto de búsqueda.">
                {#snippet accion()}<BotonPagina variante="suave" tamano="fila" onclick={() => { tipo = 'todos'; texto = ''; }}>Limpiar filtros</BotonPagina>{/snippet}
              </VacioPagina>
            {:else}
              <ul class="lista-plana" bind:this={listaElementos} use:navegarFilas={'button.item-principal'}>
                {#each filtrados as el (el.id)}
                  {@const seg = insigniaSeguridad(el.skillspector)}
                  {@const preparandoEste = preparandoId === el.id}
                  {@const ocup = preparandoId !== null || operandoId !== null}
                  <li class="fila-envoltorio" class:activo={seleccionId === el.id}>
                    <div class="fila-principal">
                      <button type="button" class="item-principal" aria-current={seleccionId === el.id ? 'true' : undefined} onclick={(e) => abrirDetalle(el.id, e)}>
                        <span class="marca" aria-hidden="true">
                          <Icono nombre="escudo" tamano={20} />
                        </span>
                        <span class="cuerpo-fila">
                          <span class="linea-nombre">
                            <strong class="nombre">{el.name}</strong>
                            <span class="meta-inline">
                              {nombreTipoSingular(el.tipo)}
                              · <span class:activo={el.activo} class:alerta={!el.activo}>
                                {el.activo ? 'Activo (Claude aislado)' : el.analisis.tieneContenidoActivable ? 'Pendiente de aprobación' : 'Solo lectura'}
                              </span>
                              · {seg.etiqueta}
                            </span>
                          </span>
                          <span class="desc">{el.description || 'Sin descripción indicada.'}</span>
                          <span class="meta-chica">
                            Ejecuta: {el.analisis.ejecuciones.length} · Conexiones: {el.analisis.conexiones.length}
                            {#if el.analisis.componentesBloqueados.length > 0}
                              · <span class="alerta">Bloqueados: {el.analisis.componentesBloqueados.length}</span>
                            {/if}
                            · {formatearBytes(el.bytesTotales)}
                          </span>
                        </span>
                      </button>

                      <div class="acciones-fila">
                        <MenuBiblioteca nombre={el.name}>
                          {#if el.activo}
                            <button type="button" class="peligro" disabled={ocup} onclick={() => desactivar(el.id)}>
                              <Icono nombre="candado" tamano={15} />
                              Desactivar
                            </button>
                          {:else if el.analisis.tieneContenidoActivable}
                            <button type="button" disabled={ocup} onclick={() => alSolicitarActivacion(el)}>
                              <Icono nombre="escudo" tamano={15} />
                              Activar (2.ª confirmación)
                            </button>
                          {:else}
                            <span class="solo-lectura">Solo lectura (hooks/ajustes/mods bloqueados)</span>
                          {/if}
                          <button type="button" data-cierra-popover onclick={(e) => abrirDetalle(el.id, e)}>
                            <Icono nombre="ojo" tamano={15} />
                            Inspeccionar
                          </button>
                          <button type="button" disabled={ocup} onclick={() => alSolicitarActualizacion(el.id)}>
                            <Icono nombre="girando" tamano={15} clase={preparandoEste ? 'gira' : ''} />
                            {preparandoEste ? 'Comprobando…' : 'Actualizar'}
                          </button>
                          {#if confirmarQuitarId === el.id}
                            <button type="button" class="peligro" disabled={operandoId !== null} onclick={() => confirmarQuitar(el.id)}>
                              Confirmar quitar
                            </button>
                            <button type="button" disabled={operandoId !== null} onclick={() => { confirmarQuitarId = null; }}>
                              Cancelar
                            </button>
                          {:else}
                            <button type="button" class="peligro" disabled={ocup} onclick={() => { confirmarQuitarId = el.id; }}>
                              <Icono nombre="cerrar" tamano={15} />
                              Quitar
                            </button>
                          {/if}
                        </MenuBiblioteca>
                      </div>
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}

        {#if respuesta?.compatibilidadAgentes.length}
          <SeccionPagina titulo="Aislamiento y agentes compatibles para MCPs">
            <ul class="lista-agentes">
              {#each respuesta.compatibilidadAgentes as ag (ag.id)}
                {@const badge = etiquetaEstadoAgenteMcp(ag.estado)}
                <li>
                  <div class="top-agente">
                    <strong>{ag.nombre}</strong>
                    <span class="estado-agente" class:bloqueado={badge.clase === 'error' || badge.clase === 'necesita'} class:activo={badge.clase === 'trabajando'}>
                      {badge.texto}
                    </span>
                  </div>
                  <p class="nota">{ag.motivo}</p>
                </li>
              {/each}
            </ul>
          </SeccionPagina>
        {/if}

        <details use:plegable class="como-funciona" bind:open={ayudaAbierta}>
          <summary>
            <span>Cómo funciona</span>
            <IndicadorDespliegue abierto={ayudaAbierta} />
          </summary>
          <div class="como-cuerpo">
            <p>{NOTA_APROBACION_REFORZADA}</p>
            <p>{NOTA_ALMACENAMIENTO_QUIMERA}</p>
          </div>
        </details>
      {/if}
    </section>
  </PaginaQuimera>

  {#if seleccionId !== null}
    <div class="panel-inspector">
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
    </div>
  {/if}
</div>
<style>
  .vista-dividida { flex: 1; min-height: 0; min-width: 0; display: flex; } .panel-inspector { flex: 0 0 clamp(320px, 38%, 480px); min-width: 0; min-height: 0; overflow: auto; background: var(--hoy-fila); } .reforzados { display: grid; gap: 18px; min-width: 0; color: var(--txt); } .cabecera-seccion { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 10px 20px; } .titulo-linea { display: grid; gap: 4px; flex: 1 1 20rem; min-width: 0; } h1 { margin: 0; font: 700 clamp(28px, 3.8cqi, 42px)/1.05 var(--titulo); letter-spacing: -0.025em; color: var(--hoy-titulo); } .resumen-callado { margin: 0; font-size: 13px; color: var(--txt2); font-variant-numeric: tabular-nums; } .filtros-linea { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 10px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 65%, transparent); } .buscador { display: inline-flex; align-items: center; gap: 8px; flex: 1 1 15rem; min-width: 0; min-height: 34px; padding: 0 12px; border-radius: 17px; background: var(--hoy-suave); color: var(--txt2); } .buscador input { flex: 1; min-width: 0; padding: 6px 0; border: 0; background: transparent; color: var(--txt); font: 400 14px var(--sans); } .buscador input:focus-visible { outline: none; } .buscador:focus-within { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .limpiar-btn { display: inline-grid; place-items: center; padding: 4px; border: 0; border-radius: 50%; background: transparent; color: var(--txt2); } .tipos { display: flex; flex-wrap: wrap; gap: 4px; } .filtro-btn { min-height: 34px; padding: 0 12px; border: 0; border-radius: 17px; background: transparent; color: var(--txt2); font: 500 13px var(--sans); } .filtro-btn:hover { background: var(--hoy-suave); color: var(--txt); } .filtro-btn[aria-pressed='true'] { background: var(--hoy-suave-hover); color: var(--hoy-titulo); font-weight: 600; } .filtro-btn:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .aviso-error { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; padding: 12px 14px; border-radius: 12px; background: var(--hoy-fila); font-size: 14px; } .aviso-error .tx { display: grid; gap: 2px; flex: 1 1 16rem; min-width: 0; } .aviso-error strong { display: flex; align-items: center; gap: 6px; color: var(--hoy-rojo-texto); } .aviso-error span { color: var(--txt2); font-size: 13px; } .silueta-lista { display: grid; gap: 10px; } .silueta-lista i { display: block; height: 60px; border-radius: 12px; background: var(--hoy-suave); } .lista-plana { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; } .fila-envoltorio { margin-inline: -12px; padding: 6px 12px; border-radius: 12px; } .fila-envoltorio:hover, .fila-envoltorio:focus-within, .fila-envoltorio.activo { background: var(--hoy-fila); } .fila-principal { display: flex; align-items: center; gap: 10px; min-width: 0; } .item-principal { flex: 1; min-width: 0; display: flex; align-items: flex-start; gap: 14px; padding: 6px 0; border: 0; border-radius: 10px; background: transparent; color: var(--txt); text-align: start; } .item-principal:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; } .marca { display: grid; place-items: center; width: 36px; padding-top: 2px; flex: none; color: var(--txt2); } .cuerpo-fila { display: grid; gap: 2px; flex: 1; min-width: 0; overflow-wrap: anywhere; } .linea-nombre { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; } .nombre { font: 600 17px/1.28 var(--sans); color: var(--txt); } .meta-inline { font-size: 13px; color: var(--txt2); } .activo { color: var(--hoy-verde); font-weight: 500; } .alerta { color: var(--hoy-rojo-texto); font-weight: 500; } .desc { font-size: 14px; line-height: 1.4; color: var(--txt2); overflow-wrap: anywhere; } .meta-chica { font-size: 13px; color: var(--txt3); font-variant-numeric: tabular-nums; } .acciones-fila { flex: none; opacity: 0; } .fila-envoltorio:hover .acciones-fila, .fila-envoltorio:focus-within .acciones-fila, .fila-envoltorio.activo .acciones-fila { opacity: 1; } .solo-lectura { padding: 6px 10px; font-size: 13px; color: var(--hoy-rojo-texto); }
  @media (hover: none) { .acciones-fila { opacity: 1; } } .lista-agentes { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; } .lista-agentes li { display: grid; gap: 2px; padding-bottom: 10px; border-bottom: 1px solid color-mix(in srgb, var(--linea) 45%, transparent); } .top-agente { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 10px; font-size: 15px; } .estado-agente { font-size: 13px; color: var(--txt2); } .estado-agente.activo { color: var(--hoy-verde); } .estado-agente.bloqueado { color: var(--hoy-rojo-texto); } .nota { margin: 0; font-size: 13px; color: var(--txt2); line-height: 1.45; } .como-funciona { padding-top: 12px; border-top: 1px solid color-mix(in srgb, var(--linea) 60%, transparent); font-size: 13px; color: var(--txt2); } .como-funciona summary { display: inline-flex; align-items: center; gap: 6px; list-style: none; font-weight: 600; cursor: default; } .como-funciona summary::-webkit-details-marker { display: none; } .como-cuerpo { display: grid; gap: 6px; margin-top: 8px; max-width: 68ch; } .como-cuerpo p { margin: 0; line-height: 1.5; }
  @container biblioteca (max-width: 820px) { .vista-dividida.con-detalle { flex-direction: column; } .panel-inspector { flex: 0 0 auto; max-height: 55vh; } }
</style>
