<script lang="ts">
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import { contarAvisosResueltos, contarEquiposEnLinea } from './trabajosPaginaModelo';
  import { alternarMovimiento, duraciones, menu, relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { onDestroy, onMount, tick } from 'svelte';
  import {
    abrirHojaNuevo, abrirTrabajo, avisos, cargarAvisos, conteoAvisosPendientes, cargarDispositivos, cargarTrabajos,
    detenerMonitorConexion, detenerRealtimeAvisos, dispositivos,
    estaEnLinea, iniciarMonitorConexion, iniciarRealtimeAvisos, irVistaTrabajos, reintentarConexion,
    reportarEstadoRealtime, resumenTrabajos, trabajos, trabajoSeleccionado, type VistaTrabajos,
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
  import VincularIphone from './VincularIphone.svelte';
  import VincularQr from './VincularQr.svelte';

  let { visible = true }: { visible?: boolean } = $props();
  const pantallas: readonly { id: VistaTrabajos; titulo: string }[] = [
    { id: 'inicio', titulo: 'Resumen' }, { id: 'tablero', titulo: 'Trabajos' },
    { id: 'detalle', titulo: 'Último trabajo' }, { id: 'avisos', titulo: 'Avisos' },
    { id: 'vincular', titulo: 'Vincular teléfono' }, { id: 'privacidad', titulo: 'Privacidad' },
    { id: 'perfil', titulo: 'Perfil' },
  ];

  const cifras = $derived(resumenTrabajos());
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
  const errorDispositivos = $derived(errorMoviles || (enTauri() ? dispositivos.error : null));
  const equipo = $derived(!movil ? equipos.find(d => `equipo:${d.id}` === seleccionado) ?? equipos[0] : undefined);
  const maestro = $derived(trabajos.vista === 'tablero' || trabajos.vista === 'detalle');
  const segmento = $derived(maestro ? modo : trabajos.vista);
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const etiquetasPermiso = { granted: "Concedidas", denied: "Sin permiso", default: "Sin solicitar", no_soportado: "No disponibles" };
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
    {#if maestro}
      {#key modo}
      <PaginaHerramienta cabeceraLocal titulo={modo === 'trabajos' ? 'Trabajos' : 'Dispositivos'} expandir ocupado={cargando || cargandoEquipos}>
        {#snippet tarjetaEstado()}
          <TarjetaEstado nombre={enLinea ? 'En línea' : 'Sin conexión'} activo={enLinea}
            detalle={modo === 'dispositivos' ? errorDispositivos || 'Teléfonos y equipos vinculados a tu cuenta' : trabajos.error || (enLinea ? 'Cuenta disponible' : 'Solo lectura')}>
            {#snippet accion()}
              <button class="control-vista" disabled={cargando || cargandoEquipos} onclick={reintentar}>{!enLinea || trabajos.error || errorMoviles || dispositivos.error ? 'Reintentar' : 'Actualizar'}</button>
            {/snippet}
          </TarjetaEstado>
        {/snippet}
        {#snippet metricas()}
          {#if modo === 'trabajos'}
            <TarjetaMetrica etiqueta="Activos" valor={trabajos.cargado ? cifras.activos : null} />
            <TarjetaMetrica etiqueta="Esperando" valor={trabajos.cargado ? cifras.esperando : null} />
            <TarjetaMetrica etiqueta="Terminados" valor={trabajos.cargado ? cifras.terminados : null} />
          {:else}
            <TarjetaMetrica etiqueta="Teléfonos vinculados" valor={authFde.cargando || errorMoviles ? null : authFde.dispositivosReales.length} />
            <TarjetaMetrica etiqueta="Equipos registrados" valor={!enTauri() || cargandoEquipos || dispositivos.error ? null : equipos.length} />
            <TarjetaMetrica etiqueta="Equipos en línea" valor={!enTauri() || cargandoEquipos || dispositivos.error ? null : contarEquiposEnLinea(equipos)} />
          {/if}
        {/snippet}
        <BannerAviso />
        <div class="columnas-herramienta">
        {#if modo === 'trabajos'}
          {#if !trabajos.cargado || trabajos.lista.length}<Tarjeta titulo="Lista de trabajos"><TableroTrabajos {cargando} seleccionadoId={inspectorAbierto ? trabajo?.id : undefined} alElegir={elegirTrabajo} /></Tarjeta>{/if}
        {:else}
          {#if cargandoEquipos || authFde.dispositivosReales.length || equipos.length}
          <Tarjeta titulo="Dispositivos vinculados"><aside aria-label="Dispositivos" use:navegarFilas aria-busy={cargandoEquipos}>
            {#if cargandoEquipos}<CargaEscritorio mensaje="Cargando dispositivos…" />{/if}
            {#if authFde.dispositivosReales.length}<h3 class="titulo-lista-escritorio">Teléfonos vinculados</h3>{/if}
            {#each authFde.dispositivosReales as d (d.id)}
              <button class="fila-escritorio" data-fila aria-current={movil?.id === d.id ? 'true' : undefined} onclick={e => elegirDispositivo(`movil:${d.id}`, e)}>
                <Icono nombre="celular" /><span class="fila-principal">{d.nombre}</span><small>Vinculado</small>
              </button>
            {/each}
            {#if equipos.length}
              <h3 class="titulo-lista-escritorio equipos">Computadoras</h3>
              {#each equipos as d (d.id)}
                <button class="fila-escritorio" data-fila aria-current={equipo?.id === d.id ? 'true' : undefined} onclick={e => elegirDispositivo(`equipo:${d.id}`, e)}>
                  <Icono nombre="monitor" /><span class="fila-principal">{d.nombre}</span><small>{d.enLinea ? 'En línea' : 'Sin conexión'}</small>
                </button>
              {/each}
            {/if}
          </aside></Tarjeta>
          {/if}
        {/if}
        <div class="ficha-trabajos" bind:this={ficha}>
          {#if modo === 'trabajos'}
            {#if trabajo && inspectorAbierto}
              {#key trabajo.id}
                <div in:alternarMovimiento={fundido}><Tarjeta><DetalleTrabajo enInspector alVolver={volverALista} /></Tarjeta></div>
              {/key}
            {:else if trabajos.cargado && !trabajos.error}
              {#if !trabajos.lista.length}
                <Tarjeta><EstadoVacio icono="maletin" titulo="Todavía no hay trabajos" detalle="Crea un trabajo o vincula el teléfono para recibir avisos en Quimera móvil.">
                  <button class="control-vista" disabled={!enLinea} onclick={abrirHojaNuevo}>Nuevo trabajo</button>
                </EstadoVacio></Tarjeta>
              {/if}
            {/if}
          {:else if movil || equipo}
            {#key movil ? `movil:${movil.id}` : `equipo:${equipo?.id}`}
              <article class="ficha" in:alternarMovimiento={fundido}>
                <Tarjeta titulo={movil?.nombre ?? equipo?.nombre}>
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
                </Tarjeta>
              </article>
            {/key}
          {:else if !cargandoEquipos && !errorDispositivos}
            <Tarjeta><EstadoVacio icono="celular" titulo="Todavía no hay dispositivos" detalle="Genera un código QR para vincular un teléfono a tu cuenta.">
              <button class="control-vista" onclick={e => cambiar('vincular', e)}>Vincular teléfono</button>
            </EstadoVacio></Tarjeta>
          {/if}
        </div>
      </div>
      <ComoFunciona><p>{modo === 'trabajos' ? 'Abre un trabajo para consultar su misión, sus mensajes y la línea de tiempo.' : 'Los teléfonos se vinculan a tu cuenta por QR. Las computadoras muestran su último estado de conexión.'}</p></ComoFunciona>
      </PaginaHerramienta>
      {/key}
    {:else}
      {#key trabajos.vista}
        <div class="inspector-escritorio secundaria pagina">
          <PaginaHerramienta cabeceraLocal titulo={trabajos.vista === 'vincular' ? 'Vincular por QR' : pantallas.find(p => p.id === trabajos.vista)?.titulo} ocupado={cargando}>
            {#snippet controles()}
              <button class="control-vista" disabled={cargando || cargandoEquipos} onclick={reintentar}>Actualizar</button>
            {/snippet}
            {#snippet metricas()}
              {#if trabajos.vista === 'avisos'}
                <TarjetaMetrica etiqueta="Pendientes" valor={!avisos.cargado ? null : conteoAvisosPendientes()} />
                <TarjetaMetrica etiqueta="Resueltos" valor={!avisos.cargado ? null : contarAvisosResueltos(avisos.lista)} />
                <TarjetaMetrica etiqueta="Notificaciones del sistema" valor={etiquetasPermiso[avisos.permisoSistema]} />
              {:else if trabajos.vista === 'vincular'}
                <TarjetaMetrica etiqueta="Teléfonos vinculados" valor={authFde.cargando || errorMoviles ? null : authFde.dispositivosReales.length} />
                <TarjetaMetrica etiqueta="Código QR" valor={authFde.codigoActivo ? authFde.segundosRestantes > 0 ? 'Vigente' : 'Vencido' : 'Sin código activo'} />
                <TarjetaMetrica etiqueta="Cuenta" valor={authFde.usuario?.nombre || null} />
              {:else if trabajos.vista === 'privacidad'}
                <TarjetaMetrica etiqueta="Trabajos en esta sesión" valor={trabajos.cargado ? trabajos.lista.length : null} />
                <TarjetaMetrica etiqueta="Avisos en esta sesión" valor={!avisos.cargado ? null : avisos.lista.length} />
                <TarjetaMetrica etiqueta="Teléfonos vinculados" valor={errorMoviles ? null : authFde.dispositivosReales.length} />
              {:else if trabajos.perfil}
                <TarjetaMetrica etiqueta="Calificación" valor={trabajos.perfil.puntuacion > 0 ? trabajos.perfil.puntuacion + ' / 5' : null} />
                <TarjetaMetrica etiqueta="Trabajos recientes" valor={trabajos.perfil.recientes.length} />
                <TarjetaMetrica etiqueta="Verificación" valor={trabajos.perfil.verificado ? 'Verificado' : 'Sin verificar'} />
              {/if}
            {/snippet}
            <BannerAviso />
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
                  {#if enTauri()}<VincularIphone {visible} />{/if}
                  <VincularQr {visible} />
                {:else if trabajos.vista === 'privacidad'}
                  <PrivacidadFde />
                {:else}
                  <PerfilFde {cargando} alReintentar={reintentar} />
                {/if}
              </div>
            {/if}
          </PaginaHerramienta>
        </div>
      {/key}
    {/if}
    {/if}
  </PestanasSeccion>
</section>

<HojaNuevoTrabajo />
<style>
  :global(html:not([data-daltonismo='rojo-verde'], [data-daltonismo='azul-amarillo'], [data-daltonismo='sin-color'])) .vista-trabajos {
    --salvia-estado:var(--traza-en-curso);
  }
  .opciones .contenido-popover-vista { width:max-content; min-width:11rem; padding:4px; }
  .opciones button { display:flex; width:100%; justify-content:flex-start; }
  .secundaria { flex:1; }
  .pagina { padding:0; }
  .configuracion { display:grid; gap:14px; }
  .ficha-trabajos { min-width:0; }
  .volver-lista { justify-self:start; }
  .equipos { margin-top:14px; }
  .ficha dl { margin:10px 0; border:1px solid var(--linea); border-radius:var(--r-control); }
  .ficha dl div { display:flex; justify-content:space-between; gap:6px 12px; flex-wrap:wrap; padding:7px 10px; }
  .ficha dl div + div { border-top:1px solid var(--linea); }
  dt { color:var(--txt2); }
  dd { margin:0; }
</style>
