<script lang="ts">
  import { alternarMovimiento, duraciones, menu, relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy, onMount, tick } from 'svelte';
  import {
    abrirHojaNuevo, abrirTrabajo, avisos, cargarAvisos, cargarDispositivos, cargarTrabajos,
    detenerMonitorConexion, detenerRealtimeAvisos, dispositivos,
    estaEnLinea, iniciarMonitorConexion, iniciarRealtimeAvisos, irVistaTrabajos, reintentarConexion,
    reportarEstadoRealtime, trabajos, trabajoSeleccionado, type VistaTrabajos,
  } from '$lib/estado';
  import { actualizarDispositivosVinculados, authFde } from '$lib/estado/authEscritorio.svelte';
  import { enTauri } from '$lib/util/tauri';
  import PestanasSeccion from '$lib/ui/PestanasSeccion.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import './trabajos.css';
  import BandejaAvisos from './BandejaAvisos.svelte';
  import BannerAviso from './BannerAviso.svelte';
  import DetalleTrabajo from './DetalleTrabajo.svelte';
  import HojaNuevoTrabajo from './HojaNuevoTrabajo.svelte';
  import InicioFde from './InicioFde.svelte';
  import PerfilFde from './PerfilFde.svelte';
  import PrivacidadFde from './PrivacidadFde.svelte';
  import TableroTrabajos from './TableroTrabajos.svelte';
  import VincularQr from './VincularQr.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  const pantallas: readonly { id: VistaTrabajos; titulo: string }[] = [
    { id: 'inicio', titulo: 'Resumen' }, { id: 'tablero', titulo: 'Trabajos' },
    { id: 'detalle', titulo: 'Último trabajo' }, { id: 'avisos', titulo: 'Avisos' },
    { id: 'vincular', titulo: 'Vincular teléfono' }, { id: 'privacidad', titulo: 'Privacidad' },
    { id: 'perfil', titulo: 'Perfil' },
  ];

  const enLinea = $derived(estaEnLinea());
  const trabajo = $derived(trabajoSeleccionado());
  const equipos = $derived(enTauri() ? dispositivos.lista : []);
  const portada = $derived(trabajos.vista === 'inicio');
  let montado = $state(false);
  let conPuntero = $state(false);
  let inspectorAbierto = $state(true);
  let modo = $state<'trabajos' | 'dispositivos'>('trabajos');
  let seleccionado = $state('');
  let cargando = $state(true);
  let cargandoEquipos = $state(false);
  let errorMoviles = $state('');
  let ficha = $state<HTMLDivElement>();
  const movil = $derived(authFde.dispositivosReales.find(d => `movil:${d.id}` === seleccionado)
    ?? (!equipos.some(d => `equipo:${d.id}` === seleccionado) && !equipos.length ? authFde.dispositivosReales[0] : undefined));
  const equipo = $derived(!movil ? equipos.find(d => `equipo:${d.id}` === seleccionado) ?? equipos[0] : undefined);
  const maestro = $derived(trabajos.vista === 'tablero' || trabajos.vista === 'detalle');
  const segmento = $derived(maestro ? modo : trabajos.vista);
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'long' });

  async function leerEquipos() {
    if (cargandoEquipos) return;
    cargandoEquipos = true;
    errorMoviles = '';
    try {
      await Promise.all([enTauri() ? cargarDispositivos() : undefined, actualizarDispositivosVinculados()]);
    } catch (err) {
      errorMoviles = err instanceof Error ? err.message : 'No se pudieron cargar los teléfonos vinculados.';
    } finally { cargandoEquipos = false; }
  }

  async function actualizarTrabajos() {
    cargando = true;
    try { await Promise.all([cargarTrabajos(), cargarAvisos()]); }
    finally { cargando = false; }
  }

  async function reintentar() {
    if (enLinea) await Promise.all([actualizarTrabajos(), leerEquipos()]);
    else await reintentarConexion(async () => {
      await Promise.all([actualizarTrabajos(), leerEquipos()]);
      await iniciarRealtimeAvisos(reportarEstadoRealtime);
    });
  }

  onMount(() => {
    montado = true;
    iniciarMonitorConexion();
    void actualizarTrabajos();
    void leerEquipos();
  });

  $effect(() => {
    if (!montado) return;
    if (visible) void iniciarRealtimeAvisos(reportarEstadoRealtime);
    else detenerRealtimeAvisos();
  });

  $effect(() => {
    if (trabajos.vista === 'detalle' && trabajos.seleccionadoId) {
      modo = 'trabajos';
      inspectorAbierto = true;
    }
  });

  onDestroy(() => {
    detenerMonitorConexion();
    detenerRealtimeAvisos();
  });

  function cambiar(destino: VistaTrabajos, e: MouseEvent) {
    if (destino !== 'tablero') modo = 'trabajos';
    conPuntero = e.detail > 0;
    irVistaTrabajos(destino);
  }

  function abrirLista(pestana: typeof modo, e: MouseEvent) {
    modo = pestana;
    cambiar('tablero', e);
  }

  function elegirTrabajo(id: string, e: MouseEvent) {
    conPuntero = e.detail > 0;
    inspectorAbierto = true;
    if (trabajos.seleccionadoId !== id || trabajos.vista !== 'detalle') abrirTrabajo(id);
  }

  async function volverALista() {
    inspectorAbierto = false;
    irVistaTrabajos('tablero');
    await tick();
    const fila = document.querySelector<HTMLElement>(`[data-trabajo-fila="${CSS.escape(trabajo?.id ?? '')}"]`);
    (fila ?? document.querySelector<HTMLElement>('[data-buscar-trabajo]'))?.focus();
  }

  function elegirDispositivo(id: string, e: MouseEvent) {
    conPuntero = e.detail > 0;
    seleccionado = id;
  }

  function tecla(e: KeyboardEvent) {
    if (visible && e.key === 'Escape' && modo === 'trabajos' && maestro && inspectorAbierto && trabajo && !e.defaultPrevented
      && ficha?.contains(e.target as Node) && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) {
      e.preventDefault();
      void volverALista();
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<section class="panel-aplicacion vista-escritorio vista-trabajos" aria-label="Trabajos y teléfono">
  <BarraHerramientas titulo="Trabajos y teléfono">
    <details class="popover-vista opciones" use:plegable={{ popover: true, efecto: menu }}>
      <summary class="control-vista icono-vista" aria-label="Más opciones" title="Más opciones"><Icono nombre="ordenar" /></summary>
      <div class="contenido-popover-vista">
        {#each pantallas as p (p.id)}
          <button class="control-vista" data-cierra-popover onclick={e => cambiar(p.id, e)}>{p.titulo}</button>
        {/each}
      </div>
    </details>
    {#if !portada && segmento === 'dispositivos'}
      <button class="control-vista primaria-vista" use:relleno onclick={e => cambiar('vincular', e)}><Icono nombre="qr" />Vincular teléfono</button>
    {:else if maestro || portada}
      <button class="control-vista primaria-vista" use:relleno disabled={!enLinea} onclick={abrirHojaNuevo}><Icono nombre="mas" />Nuevo trabajo</button>
    {/if}
  </BarraHerramientas>

  <PestanasSeccion etiqueta="Secciones de Trabajos y teléfono" activa={segmento}
    seleccionar={(id, e) => {
      if (id === 'trabajos' || id === 'dispositivos') void abrirLista(id, e);
      else cambiar(id as VistaTrabajos, e);
    }}
    secciones={[{ filas: [
      { id: 'inicio', titulo: 'Resumen', icono: 'mosaico' },
      { id: 'trabajos', titulo: 'Trabajos', icono: 'maletin' },
      { id: 'dispositivos', titulo: 'Dispositivos', icono: 'celular' },
      { id: 'avisos', titulo: 'Avisos', icono: 'campana' },
      { id: 'vincular', titulo: 'Vincular por QR', icono: 'qr' },
      { id: 'perfil', titulo: 'Perfil' },
      { id: 'privacidad', titulo: 'Privacidad', icono: 'candado' },
    ] }]}>
    {#if portada}
      <div class="inspector-escritorio secundaria pagina">
        <InicioFde {enLinea} {cargando} {cargandoEquipos} {errorMoviles} {reintentar} abrirLista={e => abrirLista('trabajos', e)} />
      </div>
    {:else}
  <div class="conexion">
    <span role="status"><i class="punto-estado" class:activo={enLinea} class:esperando={!enLinea}></i>{enLinea ? 'En línea' : 'Sin conexión · solo lectura'}</span>
    <button class="control-vista" disabled={cargando || cargandoEquipos} onclick={reintentar}>{!enLinea || trabajos.error || errorMoviles || dispositivos.error ? 'Reintentar' : 'Actualizar'}</button>
    {#if trabajos.cargado}<small>{trabajos.lista.length} trabajos · {authFde.dispositivosReales.length} teléfonos vinculados</small>{/if}
  </div>
  <BannerAviso />
  {#if trabajos.error}
    <p class="estado-escritorio" role="alert">{trabajos.error}{trabajos.cargado ? ' · Sin actualizar' : ''}</p>
  {/if}
  {#if maestro && modo === 'dispositivos' && (errorMoviles || (enTauri() && dispositivos.error))}
    <p class="estado-escritorio" role="alert">{errorMoviles || dispositivos.error}{movil || equipo ? ' · Sin actualizar' : ''}</p>
  {/if}

  <div class="contenido" data-momento-contenido>
    {#if maestro}
      <div class="division-escritorio">
        {#if modo === 'trabajos'}
          <TableroTrabajos {cargando} seleccionadoId={inspectorAbierto ? trabajo?.id : undefined} alElegir={elegirTrabajo} />
        {:else}
          <aside class="lateral-escritorio" aria-label="Dispositivos" use:navegarFilas aria-busy={cargandoEquipos}>
            {#if cargandoEquipos}<CargaEscritorio mensaje="Cargando dispositivos…" />{/if}
            <h3 class="titulo-lista-escritorio">Teléfonos vinculados</h3>
            {#each authFde.dispositivosReales as d (d.id)}
              <button class="fila-escritorio" data-fila aria-current={movil?.id === d.id ? 'true' : undefined} onclick={e => elegirDispositivo(`movil:${d.id}`, e)}>
                <Icono nombre="celular" /><span class="fila-principal">{d.nombre}</span><small>Vinculado</small>
              </button>
            {:else}
              {#if !cargandoEquipos && !errorMoviles}<p class="estado-escritorio">Sin teléfonos vinculados.</p>{/if}
            {/each}
            {#if equipos.length}
              <h3 class="titulo-lista-escritorio equipos">Computadoras</h3>
              {#each equipos as d (d.id)}
                <button class="fila-escritorio" data-fila aria-current={equipo?.id === d.id ? 'true' : undefined} onclick={e => elegirDispositivo(`equipo:${d.id}`, e)}>
                  <Icono nombre="monitor" /><span class="fila-principal">{d.nombre}</span><small>{d.enLinea ? 'En línea' : 'Sin conexión'}</small>
                </button>
              {/each}
            {/if}
          </aside>
        {/if}
        <div class="inspector-escritorio" bind:this={ficha}>
          {#if modo === 'trabajos'}
            {#if trabajo && inspectorAbierto}
              {#key trabajo.id}
                <div in:alternarMovimiento={fundido}><Tarjeta><DetalleTrabajo enInspector alVolver={volverALista} /></Tarjeta></div>
              {/key}
            {:else if trabajos.cargado && !trabajos.error}
              {#if trabajos.lista.length}
                <EstadoVacio icono="maletin" titulo="Selecciona un trabajo" detalle="Abre una fila para consultar la misión y su línea de tiempo." />
              {:else}
                <EstadoVacio icono="maletin" titulo="Todavía no hay trabajos" detalle="Crea un trabajo o vincula el teléfono para recibir avisos en Quimera móvil.">
                  <button class="control-vista" disabled={!enLinea} onclick={abrirHojaNuevo}>Nuevo trabajo</button>
                </EstadoVacio>
              {/if}
            {/if}
          {:else if movil || equipo}
            {#key movil ? `movil:${movil.id}` : `equipo:${equipo?.id}`}
              <article class="ficha" in:alternarMovimiento={fundido}>
                <h3>{movil?.nombre ?? equipo?.nombre}</h3>
                <dl>
                  <div><dt>Tipo</dt><dd>{movil ? 'Teléfono' : equipo?.sistema === 'mac' ? 'Mac' : equipo?.sistema === 'windows' ? 'Windows' : 'Teléfono'}</dd></div>
                  <div><dt>Estado</dt><dd>{movil ? 'Vinculado a tu cuenta' : equipo?.enLinea ? 'En línea' : 'Sin conexión'}</dd></div>
                  {#if movil && Number.isFinite(Date.parse(movil.vinculado))}
                    <div><dt>Vinculado</dt><dd>{fecha.format(new Date(movil.vinculado))}</dd></div>
                  {:else if equipo?.detalle}
                    <div><dt>Actividad</dt><dd>{equipo.detalle}</dd></div>
                  {/if}
                </dl>
                {#if movil}<button class="control-vista" onclick={e => cambiar('vincular', e)}>Administrar vínculos</button>{/if}
              </article>
            {/key}
          {:else if !cargandoEquipos && !errorMoviles && (!enTauri() || !dispositivos.error)}
            <EstadoVacio icono="celular" titulo="Todavía no hay dispositivos" detalle="Genera un código QR para vincular un teléfono a tu cuenta.">
              <button class="control-vista" onclick={e => cambiar('vincular', e)}>Vincular teléfono</button>
            </EstadoVacio>
          {/if}
        </div>
      </div>
    {:else}
      {#key trabajos.vista}
        <div class="inspector-escritorio secundaria pagina">
          <PaginaHerramienta>
            <button class="control-vista volver-lista" onclick={e => abrirLista(trabajos.vista === 'vincular' ? 'dispositivos' : 'trabajos', e)}>
              <Icono nombre="atras" />Volver a la lista
            </button>
            {#if trabajos.vista === 'avisos'}
              {#if avisos.error}<Tarjeta><EstadoVacio tipo="error" titulo="Avisos sin actualizar" detalle={avisos.error}>
                <button class="control-vista" disabled={cargando} onclick={reintentar}>Reintentar</button>
              </EstadoVacio></Tarjeta>{/if}
              <BandejaAvisos {cargando} alActualizar={reintentar} />
            {:else}
              <div class="configuracion">
                {#if trabajos.vista === 'vincular'}
                  <VincularQr {visible} />
                  <ComoFunciona><p>Escanea el QR desde Quimera móvil. El código vence y el teléfono aparece en Dispositivos al completar el vínculo.</p></ComoFunciona>
                {:else if trabajos.vista === 'privacidad'}
                  <PrivacidadFde />
                {:else}
                  <PerfilFde {cargando} alReintentar={reintentar} />
                  <ComoFunciona><p>El perfil muestra la información del consultor, sus calificaciones y los trabajos recientes que devuelve la cuenta.</p></ComoFunciona>
                {/if}
              </div>
            {/if}
          </PaginaHerramienta>
        </div>
      {/key}
    {/if}
  </div>
    {/if}
  </PestanasSeccion>
</section>

<HojaNuevoTrabajo />
<style>
  :global(html:not([data-daltonismo='rojo-verde'], [data-daltonismo='azul-amarillo'], [data-daltonismo='sin-color'])) .vista-trabajos {
    --salvia-estado:color-mix(in srgb, var(--ok) 72%, #99ad75);
  }
  .opciones .contenido-popover-vista { width:max-content; min-width:11rem; padding:4px; }
  .opciones button { display:flex; width:100%; justify-content:flex-start; }
  .conexion,.conexion span { display:flex; align-items:center; gap:6px 10px; }
  .conexion { flex-wrap:wrap; padding:3px 12px; border-bottom:1px solid var(--linea); color:var(--txt2); font-size:var(--f-sec); }
  .conexion small { margin-inline-start:auto; }
  .contenido { display:flex; flex:1; min-height:0; }
  .secundaria { flex:1; }
  .pagina { padding:0; }
  .configuracion { display:grid; gap:12px; width:min(100%, 38rem); margin-inline:auto; }
  .configuracion p { margin:0; }
  .volver-lista { justify-self:start; }
  .equipos { margin-top:14px; }
  h3 { margin:0; overflow-wrap:anywhere; }
  .ficha dl { margin:10px 0; border:1px solid var(--linea); border-radius:var(--r-control); }
  .ficha dl div { display:flex; justify-content:space-between; gap:6px 12px; flex-wrap:wrap; padding:7px 10px; }
  .ficha dl div + div { border-top:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; }
</style>
