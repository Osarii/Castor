<script lang="ts">
  import { borradorRecordatorio, mostrarPlantillas, plantillasRecordatorio } from './automatizacionesPaginaModelo';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { numeroCR } from '$lib/shell/navegacionModelo';
  import { plegable } from '$lib/ui/transicion';
  import { getContext, onMount, tick } from 'svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import GrupoFilas from '$lib/ui/GrupoFilas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, rebotarConfirmacion, relleno } from '$lib/ui/movimiento';
  import { escalonarTarjetas } from '$lib/ui/movimiento/vista.svelte';
  import { nombresEjecucion, nombresFrecuencia, resumirAutomatizacion } from './automatizacionesVistaModelo';
  import { automatizaciones } from './estado';
  import { fechaUtc, MAX_AUTOMATIZACIONES, MAX_HISTORIAL, type Frecuencia, type Automatizacion } from './modelo';
  import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { presentarVentanas, presentarVencimiento } from '../persistente/horarioPresentacion';
  import { tareasVisibles, cargarTareas } from '$lib/estado/tareas.svelte';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let titulo = $state(''), tipo = $state('recordatorio'), objetivo = $state('');
  let frecuencia = $state<Frecuencia>('diaria'), fecha = $state(''), hora = $state('');
  let objetivos = $state<ObjetivoPersistente[]>([]), cargando = $state(false), ocupado = $state(false);
  let error = $state(''), borrar = $state<string | null>(null), cerrar = $state<string | null>(null);
  let verEjecucion = $state<string | null>(null);
  const elegido = $derived(objetivos.find(o => o.id === objetivo));
  const formato = (valor: number) => new Date(valor).toLocaleString('es-CR', { timeZone: 'UTC', dateStyle: 'medium', timeStyle: 'short' }) + ' UTC';
  let errorObjetivos = $state('');
  let leyendo = $state(true);
  let creando = $state(false);
  let seleccion = $state<string | null>(null);
  let confirmado = $state(false);
  let teclado = $state(false);
  let botonNueva = $state<HTMLButtonElement>();
  let lista = $state<HTMLElement>();
  let tituloEntrada = $state<HTMLInputElement>();
  const activa = $derived($automatizaciones.lista.find(a => a.id === seleccion) ?? $automatizaciones.lista[0]);
  const inspector = { vars: { opacidad: 0 }, dur: .128, durReducida: 0, habilitado: () => !teclado };
  function confirmacion(nodo: HTMLElement) {
    const movimiento = rebotarConfirmacion(nodo);
    return { destroy: movimiento.matar };
  }
  async function leer() {
    leyendo = true;
    try { await automatizaciones.revisar(); }
    finally { leyendo = false; }
  }
  const programadas = $derived($automatizaciones.lista.filter(a => !a.pausada));
  const pausadas = $derived($automatizaciones.lista.filter(a => a.pausada));

  const porRevisar = $derived($automatizaciones.lista.find(a => ['error', 'pendiente'].includes(a.historial[0]?.estado)));
  async function abrirFormulario(evento: MouseEvent, modalidad = 'recordatorio', plantilla?: typeof plantillasRecordatorio[number]) {
    if (plantilla) {
      const borrador = borradorRecordatorio(plantilla, new Date());
      ({ titulo, frecuencia, fecha, hora } = borrador);
    }
    teclado = evento.detail === 0;
    tipo = modalidad;
    error = ''; confirmado = false;
    creando = true;
    if (tipo === 'agente' && !objetivos.length && !cargando) void cargar();
    await tick();
    tituloEntrada?.focus();
  }
  async function cerrarFormulario() {
    creando = false;
    await tick();
    if (botonNueva && !botonNueva.disabled) botonNueva.focus();
    else lista?.querySelector<HTMLButtonElement>('[aria-current="true"]')?.focus();
  }
  function escapeFormulario(nodo: HTMLFormElement) {
    const cerrarConEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !ocupado) {
        e.preventDefault();
        e.stopPropagation();
        void cerrarFormulario();
      }
    };
    nodo.addEventListener('keydown', cerrarConEscape);
    return { destroy: () => nodo.removeEventListener('keydown', cerrarConEscape) };
  }
  async function cargar() {
    cargando = true; errorObjetivos = '';
    try { objetivos = await servicioObjetivos.listar(); }
    catch (e) { errorObjetivos = `No se pudieron leer los objetivos: ${String(e)}`; }
    finally { cargando = false; }
  }
  async function accion(f: () => Promise<unknown>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await f(); } catch (e) { error = String(e); } finally { ocupado = false; }
  }
  async function crear() {
    await automatizaciones.crear(titulo, tipo === 'agente' ? objetivo : null, frecuencia, fechaUtc(fecha, hora));
    seleccion = $automatizaciones.lista.at(-1)?.id ?? null;
    titulo = ''; confirmado = true;
    await cerrarFormulario();
  }
  onMount(() => { void leer(); void cargar(); });
</script>

<section class="automatizaciones panel-aplicacion vista-escritorio" aria-label="Automatizaciones"
  use:escalonarTarjetas={{ pantalla: 'automatizaciones', lista: !leyendo, visible: visible() }}>
  <PaginaHerramienta titulo="Automatizaciones" soloBarra>
    {#snippet controles()}
    {#if confirmado}<span class="confirmado" role="status"><span use:confirmacion><Icono nombre="hecho" /></span>Guardada</span>{/if}
    {#if !creando}
      <button class="control-vista primaria-vista" use:relleno bind:this={botonNueva} onclick={(e) => abrirFormulario(e)} disabled={!!$automatizaciones.error || $automatizaciones.lista.length >= MAX_AUTOMATIZACIONES}><EtiquetaRodante><Icono nombre="mas" />Nueva automatización</EtiquetaRodante></button>
    {/if}
    {/snippet}
    {#snippet secundarias()}
      <button class="control-vista" disabled={creando || !!$automatizaciones.error || $automatizaciones.lista.length >= MAX_AUTOMATIZACIONES} onclick={e => { const menu = e.currentTarget.closest('details'); if (menu) menu.open = false; void abrirFormulario(e, 'agente'); }}>Programar trabajo con agente</button>
    {/snippet}
  </PaginaHerramienta>


  <PaginaHerramienta sinEntrada expandir ocupado={leyendo || ocupado}>
    {#snippet tarjetaEstado()}
  {#if porRevisar && !$automatizaciones.error}
    <TarjetaEstado nombre="Ejecución por revisar" activo={false} detalle={porRevisar.titulo}>
      {#snippet accion()}<button class="control-vista" onclick={e => { if (porRevisar) { seleccion = porRevisar.id; teclado = !e.detail; creando = false; } }}>Revisar ejecución</button>{/snippet}
    </TarjetaEstado>
  {/if}
  {#if $automatizaciones.error}
    <p class="estado-escritorio" role="alert">{$automatizaciones.error} {#if $automatizaciones.lista.length}· Sin actualizar{/if}
      <button class="control-vista" disabled={leyendo} onclick={leer}>Reintentar</button>
    </p>
  {/if}
    {/snippet}
  <div class="columnas-herramienta" data-momento-contenido>
    {#if $automatizaciones.lista.length || leyendo}<Tarjeta titulo="Programadas">
    <aside class="lista-automatizaciones" bind:this={lista} aria-label="Automatizaciones programadas" use:navegarFilas>
      {#if $automatizaciones.lista.length}<p>{numeroCR.format($automatizaciones.lista.length)} de {numeroCR.format(MAX_AUTOMATIZACIONES)}</p>{/if}
      {#if leyendo && !$automatizaciones.lista.length}
        <CargaEscritorio mensaje="Leyendo automatizaciones…" />
      {:else}
        {#snippet fila(a: Automatizacion)}
          {@const resumen = resumirAutomatizacion(a)}
          <button class="fila-escritorio seleccion-suave" data-fila data-entrada-tarjeta disabled={creando && ocupado} aria-current={activa?.id === a.id ? 'true' : undefined} onclick={(e) => { teclado = e.detail === 0; seleccion = a.id; creando = false; verEjecucion = null; confirmado = false; }}>
            <Icono nombre={a.objetivo ? 'nodo' : 'campana'} />
            <span class="fila-principal">
              <strong>{a.titulo}</strong><small>{resumen.estado}</small>
              <small>Próxima · {resumen.proxima === null ? '—' : formato(resumen.proxima)}</small>
              <small>Último registro · {resumen.ultima ? formato(resumen.ultima.registrada) : '—'}</small>
            </span>
            <code title={a.id}>{a.id.slice(0, 8)}</code>
          </button>
        {/snippet}
        <GrupoFilas titulo="Activas" cantidad={programadas.length}>
          {#each programadas as a (a.id)}{@render fila(a)}{/each}
        </GrupoFilas>
        <GrupoFilas titulo="Pausadas" cantidad={pausadas.length}>
          {#each pausadas as a (a.id)}{@render fila(a)}{/each}
        </GrupoFilas>
      {/if}
    </aside>
    </Tarjeta>{/if}
    <div class="detalle-automatizacion">
      {#if error}<p class="estado-escritorio" role="alert">{error}<button class="control-vista" onclick={() => error = ''}>Cerrar aviso</button></p>{/if}
      {#if creando}
        <div in:alternarMovimiento={inspector}>
          <Tarjeta titulo="Crear automatización"><form use:escapeFormulario onsubmit={(e) => { e.preventDefault(); void accion(crear); }}>
            <label>Título<input bind:this={tituloEntrada} bind:value={titulo} required maxlength="200" /></label>
            <label>Tipo<select bind:value={tipo} onchange={() => { if (tipo === 'agente' && !objetivos.length && !cargando) void cargar(); }}><option value="recordatorio">Recordatorio</option><option value="agente">Trabajo con agente</option></select></label>
            {#if tipo === 'agente'}
              <label>Objetivo existente<select bind:value={objetivo} required disabled={cargando}><option value="">Selecciona un objetivo</option>{#each objetivos as o (o.id)}<option value={o.id}>{o.titulo}</option>{/each}</select></label>
              <button type="button" class="b" disabled={cargando || ocupado} onclick={cargar}>Actualizar objetivos</button>
              {#if cargando}<p role="status">Cargando objetivos…</p>{:else if errorObjetivos}<p role="alert">{errorObjetivos}</p>{:else if !objetivos.length}<p>Sin objetivos disponibles en este equipo.</p>{/if}
              <ComoFunciona><p>Cada aprobación crea un objetivo nuevo con las fases, cuentas, base y límites vigentes de este objetivo de referencia. Créalo primero desde el chat o Fases. No modifica el original.</p>
              {#if elegido}
                <p>Presupuesto del motor: {elegido.politica.max_invocaciones ?? 'sin límite explícito'} invocaciones; {elegido.politica.max_fases_por_corrida ?? 'sin límite explícito'} fases por corrida. Reservadas: {elegido.invocaciones_reservadas}. Modo: {elegido.politica.modo}.</p>
                <p>{presentarVentanas(elegido.politica.ventanas_utc).join(' · ')}. Vencimiento: {presentarVencimiento(elegido.politica.vence_en)?.utc ?? 'sin vencimiento'}.</p>
              {/if}
              <p>Al llegar la hora queda PENDIENTE DE APROBACIÓN. Solo «Aprobar y ejecutar» puede gastar cuota, con los límites y horarios vigentes del objetivo.</p></ComoFunciona>
            {/if}
            <label>Repetición<select bind:value={frecuencia}><option value="una">Una vez</option><option value="diaria">Diaria</option><option value="semanal">Semanal</option></select></label>
            <div class="fecha"><label>Primera fecha (UTC)<input type="date" bind:value={fecha} required /></label><label>Hora (UTC)<input type="time" bind:value={hora} required /></label></div>
            <div class="acciones"><button class="control-vista" type="button" disabled={ocupado} onclick={cerrarFormulario}>Cancelar</button><button class="control-vista primaria-vista" use:relleno disabled={ocupado || (tipo === 'agente' && !elegido)}><EtiquetaRodante>Crear automatización</EtiquetaRodante></button></div>
          </form></Tarjeta>
        </div>
      {:else if activa}
        {@const a = activa}
        {@const resumen = resumirAutomatizacion(a)}
        {#key a.id}
          {@const trabajo = a.objetivo ? tareasVisibles().find(t => t.id === a.objetivo) : null}
          <article in:alternarMovimiento={inspector}>
            <Tarjeta titulo={a.titulo}>
            <p>{a.objetivo ? `Trabajo con agente · Objetivo: ${objetivos.find(o => o.id === a.objetivo)?.titulo ?? trabajo?.titulo ?? 'Sin título disponible'}` : 'Recordatorio'}</p>
            <dl class="ficha">
              <div><dt>Estado</dt><dd>{resumen.estado}</dd></div>
              <div><dt>Repetición</dt><dd>{nombresFrecuencia[a.frecuencia]}</dd></div>
              <div><dt>Próxima ejecución</dt><dd>{resumen.proxima === null ? 'Sin fecha programada' : formato(resumen.proxima)}</dd></div>
              <div><dt>Último registro</dt><dd>{resumen.ultima ? `${formato(resumen.ultima.registrada)} · ${nombresEjecucion[resumen.ultima.estado]}` : 'Aún no hay ejecuciones'}</dd></div>
            </dl>
            <div class="acciones">
              {#if trabajo}<button class="b" disabled={ocupado} onclick={() => { abrirTareaTablero(trabajo.proyecto.id, trabajo.id); void cargarTareas(); }}>Ver objetivo y fases</button>{/if}
              <button class="b" disabled={ocupado} onclick={() => accion(() => automatizaciones.pausar(a.id))}>{a.pausada ? 'Reanudar' : 'Pausar'}</button>
              <button class="b" disabled={ocupado || a.historial.some(e => ['pendiente', 'enviada'].includes(e.estado))} onclick={() => accion(() => automatizaciones.ahora(a.id))}>Ejecutar ahora</button>
              <button class="b" disabled={ocupado} onclick={() => borrar = a.id}>Borrar…</button>
            </div>
            {#if borrar === a.id}
              <div class="confirmacion"><p>¿Borrar «{a.titulo}» y su historial local? No borra ni detiene el objetivo.</p><button class="b" disabled={ocupado} onclick={() => accion(async () => { await automatizaciones.borrar(a.id); borrar = null; })}>Confirmar borrado</button><button class="b" onclick={() => borrar = null}>Conservar</button></div>
            {/if}
            </Tarjeta>
            <Tarjeta titulo="Historial"><details use:plegable open={a.historial.some(e => e.estado === 'pendiente' || e.estado === 'enviada')}><summary>Historial ({a.historial.length}/{MAX_HISTORIAL})</summary>
              {#if a.historial.length}<ol>{#each a.historial as e (e.id)}<li>
                <strong>{nombresEjecucion[e.estado]}</strong><p>Prevista: {formato(e.prevista)} · Registrada: {formato(e.registrada)}</p><p>{e.detalle}</p>
                {#if e.estado === 'pendiente'}
                  <p>Autoriza crear una ejecución nueva con todas las fases y la política vigente del objetivo de referencia. Puede consumir cuota; cada ejecución tiene su propio presupuesto.</p>
                  <button class="b primario" disabled={ocupado} onclick={() => accion(() => automatizaciones.aprobar(a.id, e.id))}>Aprobar y ejecutar</button>
                {/if}
                {#if e.objetivoEjecucion}<button class="b" onclick={() => verEjecucion = e.objetivoEjecucion!}>Ver ejecución y fases</button>{/if}
                {#if e.estado === 'pendiente' || e.estado === 'enviada'}
                  <button class="b" disabled={ocupado} onclick={() => cerrar = e.id}>{e.estado === 'enviada' ? 'Ya revisé el objetivo…' : 'Descartar solicitud…'}</button>
                  {#if cerrar === e.id}<p>Esto cierra la solicitud sin cancelar el trabajo del motor. Revisa las fases si hubo un envío.</p><button class="b" disabled={ocupado} onclick={() => accion(async () => { await automatizaciones.cerrarSolicitud(a.id, e.id); cerrar = null; })}>Confirmar cierre</button><button class="b" onclick={() => cerrar = null}>Volver</button>{/if}
                {/if}
              </li>{/each}</ol>{/if}
            </details></Tarjeta>
          </article>
        {/key}
        {#if verEjecucion}
          <Tarjeta>
          <section aria-label="Detalle de ejecución">
            <button class="b" onclick={() => verEjecucion = null}>Cerrar detalle de ejecución</button>
            {#key verEjecucion}{#await import('../persistente/TrabajoPersistente.svelte')}<p role="status">Abriendo ejecución…</p>{:then modulo}<modulo.default objetivoId={verEjecucion} />{:catch}<p role="alert">No se pudo abrir la ejecución. Revisa el objetivo desde Fases.</p>{/await}{/key}
          </section>
          </Tarjeta>
        {/if}
      {:else if mostrarPlantillas(leyendo, !!$automatizaciones.error, creando, $automatizaciones.lista.length)}
        <section class="inicio-recordatorios" aria-labelledby="primer-recordatorio">
          <h2 id="primer-recordatorio">Programa un recordatorio</h2>
          <p>Elige una plantilla para empezar.</p>
          <div class="plantillas" use:navegarFilas>
            {#each plantillasRecordatorio as plantilla (plantilla.id)}
              <button class="fila-vista plantilla seleccion-suave" data-fila data-entrada-tarjeta onclick={e => abrirFormulario(e, 'recordatorio', plantilla)}>
                <Icono nombre={plantilla.frecuencia === 'una' ? 'campana' : 'cal'} />
                <span><strong>{plantilla.titulo}</strong><small>{plantilla.detalle}</small></span>
                <Icono nombre="sig" tamano={14} />
              </button>
            {/each}
          </div>
        </section>
      {/if}
      <ComoFunciona discreta>
        <p>Las automatizaciones funcionan mientras Quimera está abierta en este equipo. Al volver después de un cierre o suspensión, se registra un aviso por automatización.</p>
        <p>Los horarios se guardan en UTC. Tu zona actual es {Intl.DateTimeFormat().resolvedOptions().timeZone}.</p>
        <p>Pausar detiene nuevos avisos programados. Los trabajos autorizados y las solicitudes pendientes conservan su estado.</p>
      </ComoFunciona>
    </div>
  </div>
  </PaginaHerramienta>
</section>

<style>
  .inicio-recordatorios { display:grid; align-content:start; gap:8px; }
  .inicio-recordatorios h2 { margin:0; color:var(--txt); font-size:var(--f-vista); }
  .plantillas { display:grid; gap:6px; max-width:38rem; }
  .plantilla { display:grid; grid-template-columns:auto minmax(0,1fr) auto; gap:8px; align-items:center; padding:9px; border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:var(--r-md); background:var(--panel); text-align:start; }
  .plantilla:focus-visible { background:var(--tarjeta-elevada); }
  .plantilla span { display:grid; gap:3px; }
  .plantilla small { color:var(--txt2); font-size:var(--f-sec); }
  .lista-automatizaciones { min-width:0; }
  p,dl,dd { margin:0; }
  p { color:var(--txt2); line-height:1.55; overflow-wrap:anywhere; }
  form,article,.detalle-automatizacion { display:grid; align-content:start; gap:12px; }
  label { display:grid; gap:5px; min-width:0; }
  input,select { width:100%; min-width:0; padding:6px 8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; }
  .fecha,.acciones,.confirmado { display:flex; align-items:center; flex-wrap:wrap; gap:7px; }
  .confirmado { color:var(--ok); }
  .confirmado > span { display:inline-flex; }
  .fecha label { flex:1 1 110px; }
  .fila-escritorio { align-items:start; }
  .fila-escritorio strong,.fila-escritorio small { display:block; margin-block:2px; }
  .ficha { background:var(--panel-2); border:1px solid var(--linea); border-radius:var(--r-control); }
  .ficha div { display:flex; flex-wrap:wrap; gap:4px 12px; justify-content:space-between; padding:7px 9px; }
  .ficha div + div { border-top:1px solid var(--linea); }
  .ficha dt { color:var(--txt2); }
  .ficha dd { font-variant-numeric:tabular-nums; }
  .confirmacion { background:var(--panel-2); border:1px solid var(--linea); }
  .confirmacion { padding:8px; border-radius:var(--r-control); }
  .confirmacion button { margin:5px 4px 0 0; }
  summary { cursor:default; padding-block:8px; }
  ol { padding-left:20px; }
  li { padding:8px 0; border-bottom:1px solid var(--linea); }
</style>
