<script>
  import { onMount } from 'svelte';
  import { objetivos } from '../../api.js';
  let lista = $state([]);
  let solicitudId = crypto.randomUUID();
  let titulo = $state('');
  let criterio = $state('');
  let modo = $state('supervisado');
  let agente = $state('codex');
  let manifiesto = $state('');
  let reemplazo = $state('');
  let intentos = $state(3);
  let totales = $state(6);
  let estancamiento = $state(2);
  let ocupado = $state(false);
  let error = $state('');
  let aviso = $state('');
  let eventos = $state([]);
  let tituloEventos = $state('');
  async function cargar() { lista = await objetivos('listar'); }
  async function ejecutar(fn) {
    ocupado = true; error = ''; aviso = '';
    try { await fn(); await cargar(); } catch (e) { error = e.message; }
    finally { ocupado = false; }
  }
  async function crear() {
    await ejecutar(async () => {
      const variantes = [{ agente, manifiesto: JSON.parse(manifiesto) }];
      if (reemplazo.trim()) variantes.push({ agente: agente === 'codex' ? 'antigravity' : 'codex', manifiesto: JSON.parse(reemplazo) });
      await objetivos('crear', {
        solicitud_id: solicitudId, titulo, politica: { modo, intentos_por_agente: Number(intentos), intentos_totales: Number(totales), sustituciones: variantes.length - 1, estancamiento: Number(estancamiento) },
        tareas: [{ id: 'principal', criterio, depende_de: [], variantes }],
      });
      solicitudId = crypto.randomUUID();
      aviso = 'Objetivo guardado en pausa. Revise sus reglas antes de autorizar el trabajo.';
    });
  }
  async function accion(o, nombre, tarea) {
    await ejecutar(async () => {
      await objetivos(nombre, { id: o.id, ...(tarea ? { tarea } : {}) });
      aviso = nombre === 'pausar' ? 'No se iniciarán nuevos intentos. La misión activa continúa.' : 'Decisión guardada en el motor.';
    });
  }
  onMount(() => {
    ejecutar(cargar);
    const timer = setInterval(() => { if (!ocupado) cargar().catch(e => { error = e.message; }); }, 5000);
    return () => clearInterval(timer);
  });
</script>

<section class="objetivos" aria-labelledby="objetivos-titulo">
  <header><h2 id="objetivos-titulo">Trabajo persistente</h2><p>Objetivos guardados, intentos limitados y progreso respaldado por pruebas y auditoría.</p></header>
  <p>El servicio debe permanecer encendido. Tras un reinicio, las ejecuciones inciertas se bloquean para revisión. Las misiones producen candidatos; no integran sus cambios automáticamente.</p>
  {#if error}<p role="alert" class="mensaje">{error}</p>{/if}
  {#if aviso}<p role="status" class="mensaje">{aviso}</p>{/if}
  <details>
    <summary>Crear objetivo</summary>
    <form onsubmit={(e) => { e.preventDefault(); crear(); }}>
      <label>Objetivo<input bind:value={titulo} required maxlength="500" /></label>
      <label>Criterio de aceptación<textarea bind:value={criterio} required maxlength="4000" rows="2"></textarea></label>
      <p>El criterio describe lo esperado; las pruebas del manifiesto y el auditor deben comprobarlo. No se genera un plan automáticamente.</p>
      <div class="campos">
        <label>Autonomía<select bind:value={modo}><option value="supervisado">Supervisado: autorizar cada avance</option><option value="semiautonomo">Semiautónomo: pausa al fallar</option><option value="autonomo_controlado">Autónomo controlado: reintentos autorizados</option></select></label>
        <label>Primer implementador<select bind:value={agente}><option value="codex">Codex</option><option value="antigravity">Antigravity</option></select></label>
        <label>Intentos por agente<input type="number" min="1" max="3" bind:value={intentos} required /></label>
        <label>Intentos totales<input type="number" min="1" max="30" bind:value={totales} required /></label>
        <label>Pausar tras errores iguales<input type="number" min="1" max="3" bind:value={estancamiento} required /></label>
      </div>
      <label>Manifiesto S0 del primer agente<textarea class="codigo" bind:value={manifiesto} required rows="8" spellcheck="false"></textarea></label>
      <p>Use un manifiesto válido con un solo implementador y <code>budget.max_repairs: 0</code>. El objetivo controla los intentos. Los permisos existentes de Fiber siguen vigentes.</p>
      <label>Manifiesto del reemplazo, opcional<textarea class="codigo" bind:value={reemplazo} rows="5" spellcheck="false"></textarea></label>
      <p>El reemplazo debe mantener objetivo, alcance, pruebas y presupuesto. Solo cambia el implementador y el agente de las asignaciones.</p>
      <button disabled={ocupado} type="submit">Guardar objetivo en pausa</button>
    </form>
  </details>
  <button disabled={ocupado} onclick={() => ejecutar(cargar)}>Actualizar objetivos</button>
  {#if !lista.length}<p>No hay objetivos persistentes guardados.</p>{/if}
  {#each lista as o (o.id)}
    <article>
      <h3>{o.titulo}</h3>
      <p>{o.cancelado ? 'Cancelado' : o.pausado ? 'En pausa' : 'Autorizado'} · {o.tareas.filter(t => t.estado === 'VERIFICADA').length}/{o.tareas.length} tareas verificadas · {o.politica.modo}</p>
      <div class="acciones">
        <button disabled={ocupado || o.cancelado || !o.pausado} onclick={() => accion(o, 'continuar')}>Autorizar y continuar</button>
        <button disabled={ocupado || o.cancelado || o.pausado} onclick={() => accion(o, 'pausar')}>Pausar nuevos intentos</button>
        <button disabled={ocupado || o.cancelado} onclick={() => accion(o, 'cancelar')}>Cancelar objetivo</button>
        <button disabled={ocupado} onclick={() => ejecutar(async () => { eventos = await objetivos('eventos', {id:o.id}); tituloEventos = o.titulo; })}>Ver decisiones</button>
      </div>
      {#each o.tareas as t (t.entrada.id)}
        <div class="tarea">
          <h4>{t.entrada.id} · {t.estado}</h4>
          <p>{t.entrada.criterio}</p>
          <p>Agente: {t.entrada.variantes[t.variante].agente} · Intentos: {t.intentos_agente}/{o.politica.intentos_por_agente} del agente; {t.intentos}/{o.politica.intentos_totales} totales.</p>
          <p>{t.motivo}</p>
          {#if t.historial_misiones.length}<p>Misiones de evidencia: {t.historial_misiones.join(', ')}</p>{/if}
          {#if t.estado === 'ESPERANDO_HUMANO'}<button disabled={ocupado || o.cancelado || t.intentos >= o.politica.intentos_totales || t.motivo.startsWith('BLOQUEO:')} onclick={() => accion(o, 'aprobar_tarea', t.entrada.id)}>Autorizar siguiente intento disponible</button>{/if}
        </div>
      {/each}
    </article>
  {/each}
  {#if tituloEventos}<section aria-label="Historial de decisiones"><h3>Decisiones: {tituloEventos}</h3><ol>{#each eventos as e (e.secuencia)}<li><time>{e.fecha}</time> · {e.tipo}</li>{/each}</ol></section>{/if}
</section>

<style>
  .objetivos { display:grid; gap:1rem; max-width:72rem; }
  header p, p { line-height:1.5; }
  form, label { display:grid; gap:.5rem; }
  form { gap:1rem; padding-block:1rem; }
  .campos { display:grid; grid-template-columns:repeat(auto-fit,minmax(12rem,1fr)); gap:1rem; }
  input,textarea,select { width:100%; min-width:0; padding:.6rem; border:1px solid currentColor; border-radius:.4rem; color:inherit; background:transparent; }
  select option { color:CanvasText; background:Canvas; }
  .codigo { font-family:monospace; }
  article, details, .mensaje { border:1px solid color-mix(in srgb,currentColor 25%,transparent); padding:1rem; border-radius:.6rem; }
  .acciones { display:flex; flex-wrap:wrap; gap:.5rem; }
  button { padding:.5rem .75rem; cursor:pointer; }
  button:disabled { opacity:.5; cursor:default; }
  .tarea { padding-block:1rem; overflow-wrap:anywhere; }
  :focus-visible { outline:2px solid currentColor; outline-offset:3px; }
</style>
