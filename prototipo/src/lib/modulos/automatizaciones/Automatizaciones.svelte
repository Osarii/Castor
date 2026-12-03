<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { automatizaciones } from './estado';
  import { fechaUtc, type Frecuencia } from './modelo';
  import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { presentarVentanas, presentarVencimiento } from '../persistente/horarioPresentacion';
  import { tareasVisibles, cargarTareas } from '$lib/estado/tareas.svelte';
  import { abrirTareaTablero } from '$lib/shell/escritorio.svelte';
  let titulo = $state(''), tipo = $state('recordatorio'), objetivo = $state('');
  let frecuencia = $state<Frecuencia>('diaria'), fecha = $state(''), hora = $state('');
  let objetivos = $state<ObjetivoPersistente[]>([]), cargando = $state(false), ocupado = $state(false);
  let error = $state(''), borrar = $state<string | null>(null), cerrar = $state<string | null>(null);
  let verEjecucion = $state<string | null>(null);
  const elegido = $derived(objetivos.find(o => o.id === objetivo));
  const formato = (valor: number) => new Date(valor).toLocaleString('es', { timeZone: 'UTC', dateStyle: 'medium', timeStyle: 'short' }) + ' UTC';
  const nombres = { avisada: 'Aviso registrado', pendiente: 'PENDIENTE DE APROBACIÓN', enviada: 'Envío iniciado: revisar objetivo', aceptada: 'Solicitud aceptada por el motor', error: 'Requiere revisión', cerrada: 'Solicitud cerrada' };
  async function cargar() {
    cargando = true;
    try { objetivos = await servicioObjetivos.listar(); }
    catch (e) { error = `No se pudieron leer los objetivos: ${String(e)}`; }
    finally { cargando = false; }
  }
  async function accion(f: () => Promise<unknown>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { await f(); } catch (e) { error = String(e); } finally { ocupado = false; }
  }
  async function crear() {
    await automatizaciones.crear(titulo, tipo === 'agente' ? objetivo : null, frecuencia, fechaUtc(fecha, hora));
    titulo = '';
  }
  onMount(() => { void cargar(); });
</script>

<section class="automatizaciones">
  <h1>Automatizaciones</h1>
  <p>Solo corre con Quimera abierta en este equipo. Si se cierra o suspende, al volver se registra un único aviso por automatización, sin ráfagas.</p>
  <p>Los horarios son UTC fijos: no cambian al viajar ni con el horario de verano. Tu zona actual: {Intl.DateTimeFormat().resolvedOptions().timeZone}.</p>
  <form onsubmit={(e) => { e.preventDefault(); void accion(crear); }}>
    <h2>Crear automatización</h2>
    <label>Título<input bind:value={titulo} required maxlength="200" /></label>
    <label>Tipo<select bind:value={tipo}><option value="recordatorio">Recordatorio</option><option value="agente">Trabajo con agente</option></select></label>
    {#if tipo === 'agente'}
      <label>Objetivo existente<select bind:value={objetivo} required disabled={cargando}><option value="">Selecciona un objetivo</option>{#each objetivos as o (o.id)}<option value={o.id}>{o.titulo}</option>{/each}</select></label>
      <button type="button" class="b" disabled={cargando || ocupado} onclick={cargar}>Actualizar objetivos</button>
      {#if cargando}<p role="status">Cargando objetivos…</p>{/if}
      <p>Cada aprobación crea un objetivo nuevo con las fases, cuentas, base y límites vigentes de este objetivo de referencia. Créalo primero desde el chat o Fases. No modifica el original.</p>
      {#if elegido}
        <p>Presupuesto del motor: {elegido.politica.max_invocaciones ?? 'sin límite explícito'} invocaciones; {elegido.politica.max_fases_por_corrida ?? 'sin límite explícito'} fases por corrida. Reservadas: {elegido.invocaciones_reservadas}. Modo: {elegido.politica.modo}.</p>
        <p>{presentarVentanas(elegido.politica.ventanas_utc).join(' · ')}. Vencimiento: {presentarVencimiento(elegido.politica.vence_en)?.utc ?? 'sin vencimiento'}.</p>
      {/if}
      <p>Al llegar la hora queda PENDIENTE DE APROBACIÓN. Solo «Aprobar y ejecutar» puede gastar cuota, con los límites y horarios vigentes del objetivo.</p>
    {/if}
    <label>Repetición<select bind:value={frecuencia}><option value="una">Una vez</option><option value="diaria">Diaria</option><option value="semanal">Semanal</option></select></label>
    <div class="fecha"><label>Primera fecha (UTC)<input type="date" bind:value={fecha} required /></label><label>Hora (UTC)<input type="time" bind:value={hora} required /></label></div>
    <button class="b primario" disabled={ocupado || (tipo === 'agente' && !elegido)}>Crear automatización</button>
  </form>
  {#if error || $automatizaciones.error}<p transition:suave|global role="alert">{error || $automatizaciones.error}</p><button class="b" disabled={ocupado} onclick={() => accion(automatizaciones.revisar)}>Reintentar lectura local</button>{/if}
  <h2>Programadas ({$automatizaciones.lista.length}/100)</h2>
  <p>Pausar detiene nuevos avisos programados; no cancela trabajos ya autorizados ni solicitudes pendientes. «Ejecutar ahora» solicita aprobación si hay un agente.</p>
  {#if !$automatizaciones.lista.length}<p>No hay automatizaciones. Crea un recordatorio o vincula un objetivo para solicitar su aprobación a una hora.</p>{/if}
  {#each $automatizaciones.lista as a (a.id)}
    {@const trabajo = a.objetivo ? tareasVisibles().find(t => t.id === a.objetivo) : null}
    <article>
      <h3>{a.titulo}</h3>
      <p>{a.objetivo ? `Trabajo con agente · Objetivo: ${objetivos.find(o => o.id === a.objetivo)?.titulo ?? a.objetivo}` : 'Recordatorio'} · {a.frecuencia === 'una' ? 'Una vez' : a.frecuencia === 'diaria' ? 'Diaria' : 'Semanal'}</p>
      <p>{a.pausada ? 'En pausa' : a.proxima === null ? 'Sin próxima ejecución' : `Próxima: ${formato(a.proxima)}`}</p>
      <div class="acciones">
        {#if trabajo}<button class="b" disabled={ocupado} onclick={() => { abrirTareaTablero(trabajo.proyecto.id, trabajo.id); void cargarTareas(); }}>Ver objetivo y fases</button>{/if}
        <button class="b" disabled={ocupado} onclick={() => accion(() => automatizaciones.pausar(a.id))}>{a.pausada ? 'Reanudar' : 'Pausar'}</button>
        <button class="b" disabled={ocupado || a.historial.some(e => ['pendiente', 'enviada'].includes(e.estado))} onclick={() => accion(() => automatizaciones.ahora(a.id))}>Ejecutar ahora</button>
        <button class="b" disabled={ocupado} onclick={() => borrar = a.id}>Borrar…</button>
      </div>
      {#if borrar === a.id}
        <div class="confirmacion"><p>¿Borrar «{a.titulo}» y su historial local? No borra ni detiene el objetivo.</p><button class="b" disabled={ocupado} onclick={() => accion(async () => { await automatizaciones.borrar(a.id); borrar = null; })}>Confirmar borrado</button><button class="b" onclick={() => borrar = null}>Conservar</button></div>
      {/if}
      <details use:plegable open={a.historial.some(e => e.estado === 'pendiente' || e.estado === 'enviada')}><summary>Historial ({a.historial.length}/30)</summary>
        {#if !a.historial.length}<p>Aún no hay ejecuciones.</p>{/if}
        <ol>{#each a.historial as e (e.id)}<li>
          <strong>{nombres[e.estado]}</strong><p>Prevista: {formato(e.prevista)} · Registrada: {formato(e.registrada)}</p><p>{e.detalle}</p>
          {#if e.estado === 'pendiente'}
            <p>Autoriza crear una ejecución nueva con todas las fases y la política vigente del objetivo de referencia. Puede consumir cuota; cada ejecución tiene su propio presupuesto.</p>
            <button class="b primario" disabled={ocupado} onclick={() => accion(() => automatizaciones.aprobar(a.id, e.id))}>Aprobar y ejecutar</button>
          {/if}
          {#if e.objetivoEjecucion}<button class="b" onclick={() => verEjecucion = e.objetivoEjecucion!}>Ver ejecución y fases</button>{/if}
          {#if e.estado === 'pendiente' || e.estado === 'enviada'}
            <button class="b" disabled={ocupado} onclick={() => cerrar = e.id}>{e.estado === 'enviada' ? 'Ya revisé el objetivo…' : 'Descartar solicitud…'}</button>
            {#if cerrar === e.id}<p>Esto cierra la solicitud sin cancelar el trabajo del motor. Revisa las fases si hubo un envío.</p><button class="b" disabled={ocupado} onclick={() => accion(async () => { await automatizaciones.cerrarSolicitud(a.id, e.id); cerrar = null; })}>Confirmar cierre</button><button class="b" onclick={() => cerrar = null}>Volver</button>{/if}
          {/if}
        </li>{/each}</ol>
      </details>
    </article>
  {/each}
  {#if verEjecucion}
    <section aria-label="Detalle de ejecución">
      <button class="b" onclick={() => verEjecucion = null}>Cerrar detalle de ejecución</button>
      {#key verEjecucion}{#await import('../persistente/TrabajoPersistente.svelte')}<p role="status">Abriendo ejecución…</p>{:then modulo}<modulo.default objetivoId={verEjecucion} />{:catch}<p transition:suave|global role="alert">No se pudo abrir la ejecución. Revisa el objetivo desde Fases.</p>{/await}{/key}
    </section>
  {/if}
</section>

<style>
  .automatizaciones{display:grid;gap:16px;min-width:0;color:var(--txt)}h1,h2,h3,p{margin:0}h1{font-size:1.3rem}h2{font-size:1.05rem}h3{font-size:1rem;overflow-wrap:anywhere}p{font-size:var(--f-sec);line-height:1.6;color:var(--txt2);overflow-wrap:anywhere}form{display:grid;gap:12px;padding-block:12px 20px;border-bottom:1px solid var(--linea2)}label{display:grid;gap:6px;font-size:var(--f-sec);min-width:0}input,select{width:100%;min-width:0;padding:9px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit}input:focus-visible,select:focus-visible,summary:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}.fecha,.acciones{display:flex;flex-wrap:wrap;gap:10px}.fecha label{flex:1 1 150px}article{display:grid;gap:10px;padding-block:12px 20px;border-bottom:1px solid var(--linea2)}.b{height:auto;min-height:36px;white-space:normal;padding-block:8px}summary{cursor:pointer;font-size:var(--f-sec);padding-block:8px}ol{padding-left:20px}li{padding-block:10px;display:grid;gap:6px;border-bottom:1px solid var(--linea2)}strong{font-size:var(--f-sec)}.confirmacion{display:flex;gap:8px;flex-wrap:wrap;padding:12px;background:var(--panel-2);border-radius:var(--r-control)}.confirmacion p{width:100%}
</style>
