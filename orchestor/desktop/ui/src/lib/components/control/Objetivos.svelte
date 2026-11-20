<script>
  import { onMount } from 'svelte';
  import { parseCrmDraft } from '../../crm-draft.js';
  let propuestaCrm = $state(null);
  async function importarCrm(event) {
    error=''; aviso='';
    try {
      const file=event.target.files?.[0];
      if(!file) return;
      if(file.size>24000) throw new Error('El archivo es demasiado grande.');
      const draft=parseCrmDraft(await file.text());
      propuestaCrm=draft; titulo=draft.title; criterio=draft.criteria; planJson=''; manifiesto=''; reemplazo=''; modo='supervisado'; revisionManual=true; vistaPrevia=null;
      aviso='Propuesta importada. Revise el objetivo y prepare el manifiesto S0 antes de guardar. No se ejecutó ninguna misión.';
    } catch(e) { error=e.message; }
    event.target.value='';
  }
  import { objetivos } from '../../api.js';
  import PreparacionObjetivo from './PreparacionObjetivo.svelte';
  let lista = $state([]);
  let plantillas = $state([]);
  let nombresPlantilla = $state({});
  let plantillaElegida = $state('');
  let tituloPlantilla = $state('');
  let plantillaPrevia = $state(null);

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
  let revisionManual = $state(false);
  let archivosAceptacion = $state('');
  let ordenes = $state({});
  let divisiones = $state({});
  let grupos = $state({});
  let inicio = $state('');
  let fin = $state('');
  let vencimiento = $state('');
  let maxInvocaciones = $state(undefined);
  let planJson = $state('');
  let vistaPrevia = $state(null);
  let bases = $state({});
  let candidatosReversion = $state({});
  let proyectoMemoria = $state('');
  let baseMemoria = $state('');
  let consultaMemoria = $state('');
  let casos = $state(null);
  let diagnosticoHost = $state(null);
  const requisitosHost = {
    ejecutor_real: 'Modo de ejecución real',
    claude: 'Claude (supervisión y auditoría)',
    codex: 'Codex (implementación)',
    antigravity: 'Antigravity (implementación)',
    aislamiento: 'Ejecutable de aislamiento',
    git_confiable: 'Binario Git de confianza',
  };
  let ocupado = $state(false);
  let error = $state('');
  let aviso = $state('');
  let eventos = $state([]);
  let reporte = $state({});
  let tituloEventos = $state('');
  async function cargar() { lista = await objetivos('listar'); }
  async function ejecutar(fn) {
    ocupado = true; error = ''; aviso = '';
    try { await fn(); await cargar(); } catch (e) { error = e.message; }
    finally { ocupado = false; }
  }
  function solicitud() {
    const minutos = (hhmm) => Number(hhmm.slice(0, 2)) * 60 + Number(hhmm.slice(3));
    if (Boolean(inicio) !== Boolean(fin)) throw new Error('Indique inicio y fin de la ventana UTC.');
    let tareas;
    if (planJson.trim()) {
      tareas = JSON.parse(planJson);
      if (!Array.isArray(tareas)) throw new Error('El plan debe ser una lista de tareas.');
    } else {
      const variantes = [{ agente, manifiesto: JSON.parse(manifiesto) }];
      if (reemplazo.trim()) variantes.push({ agente: agente === 'codex' ? 'antigravity' : 'codex', manifiesto: JSON.parse(reemplazo) });
      tareas = [{ id: 'principal', criterio, depende_de: [], variantes, revision_manual: revisionManual, archivos_aceptacion: archivosAceptacion.split("\n").map(s => s.trim()).filter(Boolean) }];
    }
    return {
      solicitud_id: solicitudId, titulo, tareas,
      politica: {
        modo, intentos_por_agente: Number(intentos), intentos_totales: Number(totales),
        sustituciones: Math.max(0, ...tareas.map(t => (t.variantes?.length ?? 0) - 1)),
        estancamiento: Number(estancamiento),
        ...(inicio ? { ventanas_utc: [{ inicio: minutos(inicio), fin: minutos(fin) }] } : {}),
        ...(vencimiento ? { vence_en: new Date(vencimiento + 'Z').toISOString() } : {}),
        ...(maxInvocaciones ? { max_invocaciones: maxInvocaciones } : {}),
      },
    };
  }
  async function crear() {
    await ejecutar(async () => {
      await objetivos('crear', solicitud());
      solicitudId = crypto.randomUUID();
      vistaPrevia = null;
      aviso = 'Objetivo guardado en pausa. Revise sus reglas antes de autorizar el trabajo.';
    });
  }
  async function verPlantillas() { plantillas = await objetivos('listar_plantillas'); }
  async function previsualizarPlantilla() {
    await ejecutar(async () => {
      const datos = { plantilla: plantillaElegida, solicitud_id: crypto.randomUUID(), ...(tituloPlantilla.trim() ? { titulo: tituloPlantilla.trim() } : {}) };
      const plan = await objetivos('previsualizar_plantilla', datos);
      plantillaPrevia = { datos, plan };
    });
  }
  function siguientePaso(t, limite) {
    if (t.estado === 'BLOQUEADA_RECUPERACION') return 'Pause el objetivo y use la comprobación de recuperación.';
    if (t.estado !== 'ESPERANDO_HUMANO') return '';
    if (t.entrada.depende_de.length && t.intentos === 0 && !t.base_integrada) return 'Compruebe que la base incluya los candidatos de las dependencias.';
    if (t.motivo.startsWith('Requisito de ejecución')) return 'Compruebe los proveedores del plan antes de autorizar otro intento.';
    if (t.motivo.startsWith('BLOQUEO:') || t.intentos >= limite) return '';
    if (t.diagnostico === 'pruebas') return 'Revise las pruebas fallidas antes de autorizar otro intento.';
    if (t.diagnostico === 'auditoria') return 'Revise los hallazgos de auditoría antes de autorizar otro intento.';
    return '';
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
    <summary>Preparación del host</summary>
    <button type="button" disabled={ocupado} onclick={() => ejecutar(async () => {
      diagnosticoHost = await objetivos('comprobar_proveedores');
    })}>Comprobar proveedores y requisitos</button>
    {#if diagnosticoHost}
      <div aria-live="polite">
        <ul>{#each Object.entries(requisitosHost) as [id, etiqueta] (id)}
          <li>{etiqueta}: {diagnosticoHost[id] ? 'Disponible' : 'Pendiente'}</li>
        {/each}</ul>
        {#if diagnosticoHost.motivo_aislamiento}<p>{diagnosticoHost.motivo_aislamiento}</p>{/if}
        {#if diagnosticoHost.motivo_git}<p>{diagnosticoHost.motivo_git}</p>{/if}
        <p>La comprobación detecta ejecutables y configuración local. La autenticación y el aislamiento efectivo se verifican durante la ejecución.</p>
      </div>
    {/if}
  </details>
  <details>
    <summary>Crear objetivo</summary>
    <label>Importar propuesta del CRM (JSON)<input type="file" accept="application/json,.json" onchange={importarCrm} disabled={ocupado} /></label>
    {#if propuestaCrm}<article aria-label="Contexto del reporte CRM"><h3>Reporte {propuestaCrm.reportId}</h3><p style="white-space:pre-wrap">{propuestaCrm.objective}</p><p>Incorpore este objetivo al manifiesto S0 y revise sus permisos. La importación vacía el plan y los manifiestos del formulario para preparar una misión nueva; no autoriza ejecución.</p><button type="button" onclick={() => propuestaCrm = null}>Cerrar contexto del reporte</button></article>{/if}
    <form oninput={() => vistaPrevia = null} onsubmit={(e) => { e.preventDefault(); crear(); }}>
      <label>Objetivo<input bind:value={titulo} required maxlength="500" /></label>
      <label>Plan de varias tareas (JSON opcional)<textarea class="codigo" bind:value={planJson} rows="3" spellcheck="false"></textarea></label>
      {#if !planJson.trim()}
      <label>Criterio de aceptación<textarea bind:value={criterio} required maxlength="4000" rows="2"></textarea></label>
      <p>El criterio describe lo esperado; las pruebas del manifiesto y el auditor deben comprobarlo. No se genera un plan automáticamente.</p>
      <label>Archivos de aceptación protegidos (uno por línea)<textarea bind:value={archivosAceptacion} rows="2"></textarea></label>
      <label class="casilla"><input type="checkbox" bind:checked={revisionManual} /> Pedir aprobación para cada intento</label>
      <label>Primer implementador<select bind:value={agente}><option value="codex">Codex</option><option value="antigravity">Antigravity</option></select></label>
      <label>Manifiesto S0 del primer agente<textarea class="codigo" bind:value={manifiesto} required rows="8" spellcheck="false"></textarea></label>
      <p>Use un manifiesto válido con un solo implementador y <code>budget.max_repairs: 0</code>. El objetivo controla los intentos. Los permisos existentes de Fiber siguen vigentes.</p>
      <label>Manifiesto del reemplazo, opcional<textarea class="codigo" bind:value={reemplazo} rows="5" spellcheck="false"></textarea></label>
      <p>El reemplazo debe mantener objetivo, alcance, pruebas y presupuesto. Solo cambia el implementador y el agente de las asignaciones.</p>
      {/if}
      <div class="campos">
        <label>Autonomía<select bind:value={modo}><option value="supervisado">Supervisado: autorizar cada avance</option><option value="semiautonomo">Semiautónomo: pausa al fallar</option><option value="autonomo_controlado">Autónomo controlado: reintentos autorizados</option></select></label>
        <label>Intentos por agente<input type="number" min="1" max="3" bind:value={intentos} required /></label>
        <label>Intentos totales<input type="number" min="1" max="30" bind:value={totales} required /></label>
        <label>Pausar tras errores iguales<input type="number" min="1" max="3" bind:value={estancamiento} required /></label>
      </div>
      <div class="campos">
        <label>Inicio diario (UTC)<input type="time" bind:value={inicio} /></label>
        <label>Fin diario (UTC)<input type="time" bind:value={fin} /></label>
        <label>Vencimiento (UTC)<input type="datetime-local" bind:value={vencimiento} /></label>
        <label>Máximo de invocaciones reservadas<input type="number" min="1" bind:value={maxInvocaciones} /></label>
      </div>
      <button disabled={ocupado} type="submit">Guardar objetivo en pausa</button>
      <button disabled={ocupado} type="button" onclick={() => ejecutar(async () => { vistaPrevia = await objetivos('previsualizar', solicitud()); })}>Validar y previsualizar</button>
      {#if vistaPrevia}
        <section aria-label="Vista previa del plan">
          <h3>Plan validado por Fiber</h3>
          <ul>{#each vistaPrevia.tareas as tarea (tarea.id)}
            <li>{tarea.id} · {tarea.agentes.join(' → ')}{tarea.revision_manual ? ' · aprobación por intento' : ''} · {tarea.invocaciones_por_intento} invocaciones reservadas por intento{tarea.depende_de.length ? ` · depende de ${tarea.depende_de.join(', ')}` : ''}
              {#each tarea.contratos as contrato (contrato.agente)}
                <p>{contrato.agente} · Pruebas: <code>{contrato.comando_pruebas}</code> · Escritura: {contrato.alcance.join(', ')}</p>
              {/each}
            </li>
          {/each}</ul>
        </section>
      {/if}

    </form>
  </details>
  <details>
    <summary>Reutilizar una plantilla</summary>
    <button disabled={ocupado} onclick={() => ejecutar(verPlantillas)}>Cargar plantillas guardadas</button>
    {#if plantillas.length}
      <form oninput={() => plantillaPrevia = null} onsubmit={(event) => { event.preventDefault(); previsualizarPlantilla(); }}>
        <label>Plantilla<select required bind:value={plantillaElegida}>
          <option value="">Seleccione una plantilla</option>
          {#each plantillas as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
        </select></label>
        <label>Título del nuevo objetivo (opcional)<input maxlength="500" bind:value={tituloPlantilla} /></label>
        <button disabled={ocupado} type="submit">Previsualizar plantilla</button>
      </form>
      {#if plantillaPrevia}
        <p>Se heredarán las ventanas, los límites y los manifiestos S0. Verifique que sus commits base sigan vigentes.</p>
        <ul>{#each plantillaPrevia.plan.tareas as t (t.id)}
          <li>{t.id} · {t.agentes.join(' → ')} · {t.criterio}
            {#each t.contratos as c (c.agente)}
              <p>{c.proyecto} · Base <code>{c.base.slice(0, 12)}</code> · {c.comando_pruebas}</p>
            {/each}
          </li>
        {/each}</ul>
        <button disabled={ocupado} onclick={() => ejecutar(async () => {
          await objetivos('crear_desde_plantilla', plantillaPrevia.datos);
          plantillaPrevia = null;
          aviso = 'Nuevo objetivo creado en pausa.';
        })}>Crear objetivo en pausa</button>
      {/if}
    {/if}
  </details>
  <button disabled={ocupado} onclick={() => ejecutar(cargar)}>Actualizar objetivos</button>
  {#if !lista.length}<p>No hay objetivos persistentes guardados.</p>{/if}
  {#each lista as o (o.id)}
    <article>
      <h3>{o.titulo}</h3>
      <p>{o.cancelado ? 'Cancelado' : o.vencido ? 'Vencido' : o.pausado ? 'En pausa' : 'Autorizado'} · {o.tareas.filter(t => t.estado === 'VERIFICADA').length}/{o.tareas.length} tareas verificadas · {o.politica.modo}</p>
      {#if o.politica.max_invocaciones}<p>Invocaciones reservadas: {o.invocaciones_reservadas}/{o.politica.max_invocaciones}</p>{/if}
      {#if o.politica.vence_en}<p>Vence: <time datetime={o.politica.vence_en}>{o.politica.vence_en}</time></p>{/if}
      {#if o.politica.ventanas_utc?.length}<p>Los intentos se inician dentro de las ventanas UTC del objetivo.</p>{/if}
      <div class="acciones">
        <button disabled={ocupado || o.cancelado || o.vencido || !o.pausado} onclick={() => accion(o, 'continuar')}>Autorizar y continuar</button>
        <button disabled={ocupado || o.cancelado || o.pausado} onclick={() => accion(o, 'pausar')}>Pausar nuevos intentos</button>
        <button disabled={ocupado || o.cancelado} onclick={() => accion(o, 'cancelar')}>Cancelar objetivo</button>
        <button disabled={ocupado} onclick={() => ejecutar(async () => { [eventos, reporte] = await Promise.all([objetivos('eventos', {id:o.id}), objetivos('reporte', {id:o.id})]); tituloEventos = o.titulo; })}>Ver historial y avance diario</button>
      </div>
      <PreparacionObjetivo objetivo={o} {ocupado} {ejecutar} />
      <details>
        <summary>Guardar configuración como plantilla</summary>
        <form onsubmit={(e) => {
          e.preventDefault();
          ejecutar(async () => {
            await objetivos('guardar_plantilla', { id: o.id, nombre: nombresPlantilla[o.id] });
            await verPlantillas();
            aviso = 'Plantilla guardada.';
          });
        }}>
          <label>Nombre<input required maxlength="100" bind:value={nombresPlantilla[o.id]} /></label>
          <button disabled={ocupado} type="submit">Guardar plantilla</button>
        </form>
      </details>
      {#if o.pausado && !o.cancelado && !o.vencido && o.tareas.length > 1 && !o.tareas.some(t => ['EJECUTANDO', 'PREPARANDO', 'BLOQUEADA_RECUPERACION'].includes(t.estado))}
        <form onsubmit={(e) => {
          e.preventDefault();
          ejecutar(() => objetivos('reordenar_plan', { id: o.id, revision: o.revision_plan, orden: (ordenes[o.id] ?? '').split(',').map(s => s.trim()) }));
        }}>
          <label>Orden de tareas · revisión {o.revision_plan}
            <input required placeholder={o.tareas.map(t => t.entrada.id).join(', ')} bind:value={ordenes[o.id]} />
          </label>
          <button disabled={ocupado} type="submit">Guardar orden</button>
        </form>
      {/if}
      {#each o.tareas as t (t.entrada.id)}
        <div class="tarea">
          <h4>{t.entrada.id} · {t.estado}</h4>
          <p>{t.entrada.criterio}</p>
          <p>Agente: {t.entrada.variantes[t.variante].agente} · Intentos: {t.intentos_agente}/{o.politica.intentos_por_agente} del agente; {t.intentos}/{o.politica.intentos_totales} totales.</p>
          <p>{t.motivo}</p>
          {#if siguientePaso(t, o.politica.intentos_totales)}<p>{siguientePaso(t, o.politica.intentos_totales)}</p>{/if}
          {#if t.uso_intentos?.length}
            <details>
              <summary>Uso por intento</summary>
              <ul>{#each t.uso_intentos as uso (uso.mision)}
                <li>{uso.agente} · {uso.reservadas} invocaciones reservadas
                  {#each Object.entries(uso.reservadas_por_proveedor ?? {}) as [proveedor, cantidad] (proveedor)}
                    · {proveedor}: {cantidad} reservadas
                  {/each}
                  {#if uso.uso_observado}
                    · {#each Object.entries(uso.uso_observado.invocaciones_por_proveedor) as [proveedor, cantidad] (proveedor)}
                      {proveedor}: {cantidad} ejecutadas.
                    {/each}
                    {#if uso.uso_observado.duracion_ms != null}{(uso.uso_observado.duracion_ms / 1000).toFixed(1)} s.{/if}
                  {:else}· Sin resultado confirmado.{/if}
                </li>
              {/each}</ul>
            </details>
          {/if}

          {#if t.estado === 'PENDIENTE' && t.entrada.depende_de.some(id => o.tareas.some(tarea => tarea.entrada.id === id && tarea.estado === 'CANCELADA'))}
            <p>En espera: se descartó una dependencia.</p>
          {/if}
          {#if t.historial_misiones.length}<p>Misiones de evidencia: {t.historial_misiones.join(', ')}</p>{/if}
          {#if t.entrada.depende_de.length && t.intentos === 0 && !t.base_integrada && t.estado === 'ESPERANDO_HUMANO' && !o.cancelado && !o.vencido}
            <form onsubmit={(e) => {
              e.preventDefault();
              ejecutar(() => objetivos('confirmar_integracion', { id: o.id, tarea: t.entrada.id, base_commit: bases[o.id + t.entrada.id] }));
            }}>
              <label>HEAD con los candidatos de las dependencias<input required pattern="[0-9a-f]{40}" bind:value={bases[o.id + t.entrada.id]} /></label>
              <button disabled={ocupado} type="submit">Verificar integración y autorizar base</button>
            </form>
          {/if}
          {#if o.pausado && !o.cancelado && !o.vencido && t.estado === 'PENDIENTE' && t.intentos === 0 && !t.division_aplicada && !t.base_integrada}
            {@const clave = o.id + ':' + t.entrada.id}
            {@const propuesta = divisiones[clave]}
            <details>
              <summary>Dividir por archivos</summary>
              <form onsubmit={(e) => {
                e.preventDefault();
                ejecutar(async () => {
                  divisiones[clave] = await objetivos('proponer_division', {id: o.id, tarea: t.entrada.id, revision: o.revision_plan, grupos: grupos[clave] ?? 2});
                });
              }}>
                <label>Grupos, incluido el cierre<input type="number" min="2" max="8" value={grupos[clave] ?? 2} oninput={(e) => { grupos[clave] = e.currentTarget.valueAsNumber; delete divisiones[clave]; }} required /></label>
                <button disabled={ocupado} type="submit">Proponer división</button>
              </form>
              {#if propuesta && propuesta.revision === o.revision_plan}
                <ol>{#each propuesta.subtareas as parte (parte.id)}
                  <li>{parte.id} · {parte.archivos.join(', ')}</li>
                {/each}</ol>
                <p>Archivos reservados para el cierre: {propuesta.archivos_para_el_cierre.join(', ')}.</p>
                <p>Mínimo adicional: {propuesta.invocaciones_minimas_adicionales} invocaciones reservadas. Cada etapa ejecuta las pruebas originales y requiere integrar su candidato para avanzar.</p>
                <button disabled={ocupado} onclick={() => ejecutar(async () => {
                  await objetivos('aplicar_division', {id: o.id, tarea: t.entrada.id, revision: propuesta.revision, grupos: grupos[clave] ?? 2, huella: propuesta.huella});
                  delete divisiones[clave];
                  aviso = 'División guardada. El objetivo sigue en pausa.';
                })}>Aplicar división al plan</button>
              {/if}
            </details>
          {/if}
          {#if t.entrada.revision_manual && t.estado === 'PENDIENTE' && !t.intento_aprobado}
            <button disabled={ocupado || o.cancelado || o.vencido} onclick={() => accion(o, 'aprobar_tarea', t.entrada.id)}>Autorizar un intento</button>
          {/if}
          {#if t.estado === 'VERIFICADA' && o.pausado}
            {#if t.candidato_reversion}
              <p>Candidato de reversión: <code>{t.candidato_reversion.commit}</code></p>
              <p>Referencia para revisar e integrar: <code>{t.candidato_reversion.referencia}</code></p>
            {:else}
              <details>
                <summary>Preparar reversión</summary>
                <p>Fiber prepara un commit inverso cuando el candidato integrado sigue en HEAD. La integración queda pendiente de revisión.</p>
                <form onsubmit={(e) => {
                  e.preventDefault();
                  ejecutar(() => objetivos('preparar_reversion', { id: o.id, tarea: t.entrada.id, candidato: candidatosReversion[o.id + ':' + t.entrada.id] }));
                }}>
                  <label>Commit del candidato integrado<input required pattern="[0-9a-f]{40}" bind:value={candidatosReversion[o.id + ':' + t.entrada.id]} /></label>
                  <button disabled={ocupado} type="submit">Generar candidato inverso</button>
                </form>
              </details>
            {/if}
          {/if}
          {#if t.estado === 'BLOQUEADA_RECUPERACION'}
            <button disabled={ocupado || !o.pausado} onclick={() => accion(o, 'revisar_recuperacion', t.entrada.id)}>Comprobar reinicio y base del proyecto</button>
          {/if}
          {#if ['PENDIENTE', 'ESPERANDO_HUMANO'].includes(t.estado)}
            <button disabled={ocupado || o.cancelado} onclick={() => accion(o, 'descartar_tarea', t.entrada.id)}>Descartar tarea</button>
          {/if}
          {#if t.estado === 'ESPERANDO_HUMANO'}<button disabled={ocupado || o.cancelado || o.vencido || t.intentos >= o.politica.intentos_totales || t.motivo.startsWith('BLOQUEO:')} onclick={() => accion(o, 'aprobar_tarea', t.entrada.id)}>Autorizar siguiente intento disponible</button>{/if}
        </div>
      {/each}
    </article>
  {/each}
  <details>
    <summary>Memoria de soluciones verificadas</summary>
    <form onsubmit={(e) => {
      e.preventDefault();
      ejecutar(async () => {
        const filtro = { proyecto: proyectoMemoria, base_commit: baseMemoria };
        if (!consultaMemoria.trim()) {
          casos = await objetivos('memoria', filtro);
        } else {
          const resultado = await objetivos('buscar_memoria', { ...filtro, consulta: consultaMemoria });
          casos = resultado.casos;
        }
      });
    }}>
      <label>Proyecto registrado<input required bind:value={proyectoMemoria} /></label>
      <label>HEAD actual<input required pattern="[0-9a-f]{40}" bind:value={baseMemoria} /></label>
      <label>Buscar por palabras (opcional)<input maxlength="2000" bind:value={consultaMemoria} /></label>
      <button disabled={ocupado} type="submit">Consultar soluciones integradas</button>
    </form>
    {#if casos?.length}
      <ul>{#each casos as caso (caso.mision)}<li>{caso.objetivo} · {caso.criterio} · misión {caso.mision}</li>{/each}</ul>
    {:else if casos}<p>No hay soluciones verificadas e integradas en esa base.</p>{/if}
  </details>
  {#if tituloEventos}
    <section aria-label="Historial de decisiones">
      <h3>{tituloEventos}</h3>
      <ul>{#each Object.entries(reporte) as [fecha, dia] (fecha)}
        <li><time datetime={fecha}>{fecha} UTC</time> · {dia.intentos} intentos · {dia.tareas_verificadas} verificadas · {dia.invocaciones_reservadas} invocaciones reservadas · {dia.avisos} avisos</li>
      {/each}</ul>
      <ol>{#each eventos as e (e.secuencia)}<li><time datetime={e.fecha}>{e.fecha}</time> · {e.tipo}</li>{/each}</ol>
    </section>
  {/if}
</section>

<style>
  .objetivos { display:grid; gap:1rem; max-width:72rem; }
  header p, p { line-height:1.5; }
  form, label { display:grid; gap:.5rem; }
  form { gap:1rem; padding-block:1rem; }
  .campos { display:grid; grid-template-columns:repeat(auto-fit,minmax(12rem,1fr)); gap:1rem; }
  input,textarea,select { width:100%; min-width:0; padding:.6rem; border:1px solid currentColor; border-radius:.4rem; color:inherit; background:transparent; }
  select option { color:CanvasText; background:Canvas; }
  .casilla { display:flex; align-items:center; }
  .casilla input { width:auto; }
  .codigo { font-family:monospace; }
  article, details, .mensaje { border:1px solid color-mix(in srgb,currentColor 25%,transparent); padding:1rem; border-radius:.6rem; }
  .acciones { display:flex; flex-wrap:wrap; gap:.5rem; }
  button { padding:.5rem .75rem; cursor:pointer; }
  button:disabled { opacity:.5; cursor:default; }
  .tarea { padding-block:1rem; overflow-wrap:anywhere; }
  :focus-visible { outline:2px solid currentColor; outline-offset:3px; }
</style>
