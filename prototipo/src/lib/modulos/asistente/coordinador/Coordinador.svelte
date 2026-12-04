<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { LIMITACION_MOTOR, nombreGuardado } from '$lib/modulos/permisos/modelo';
  import { resumirAlcance } from '$lib/modulos/persistente/alcance';
  import { onMount } from 'svelte';
  import { proyectos, nav, chats, tareasUI, cargarTareas, tareasVisibles, agregarMensajeChat, obtenerContextoLocal, guardarContextoLocal } from '$lib/estado';
  import { abrirTareaTablero, escritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { servicioCuotas } from '$lib/modulos/cuotas/servicio';
  import type { CuentaCuota } from '$lib/modulos/cuotas/modelo';
  import CuotaCuenta from '$lib/modulos/cuotas/CuotaCuenta.svelte';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import { aplicarRolesAManifiesto, crearConfigRolesPorDefecto } from '$lib/util/rolesAgentes';
  import { etiquetaEstadoObjetivo, etiquetaEstadoTarea, type NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import { servicioCoordinador as servicio } from './servicio';
  import { avisoObjetivo, combinarContextoPreparado, cuentasDelPlan, resumenCuentas, type ContextoCoordinador } from './modelo';
  import type { Estado } from '../modelo';
  import EditorPlan from './EditorPlan.svelte';

  let { alEstado }: { alEstado: (estado: Estado, texto: string) => void } = $props();

  let proyecto = $state(nav.proyecto || chats.activoProyectoId || ''), pedido = $state(''), repo = $state(''), base = $state(''), pruebas = $state('');
  let codigo = $state(''), archivosPruebas = $state(''), cuenta = $state('');
  let cuentas = $state<CuentaCuota[]>([]), error = $state(''), aviso = $state('');
  let ocupado = $state(false), consulta = $state(''), vigente = true;
  let deteniendo = $state<string[]>([]);
  let texto = $state(''), guardado = $state(false);
  let revision = $state<Awaited<ReturnType<typeof servicio.revisar>> | null>(null);
  let roles = $state(crearConfigRolesPorDefecto());
  let cuentaCodex = $state(''), cuentaClaude = $state(''), cuentaAgy = $state('');
  let cuotasAbiertas = $state(false);
  $effect(() => { if (revision && revision.texto !== texto) revision = null; });
  const vinculados = $derived(tareasVisibles().filter(t => t.proyecto.id === proyecto));
  const lineas = (s: string) => s.split('\n').map(x => x.trim()).filter(Boolean);
  const cuentasUsadas = $derived([...new Map([
    ...(revision ? cuentasDelPlan(cuentas, revision.plan) : []),
    ...vinculados.flatMap(v => cuentasDelPlan(cuentas, v.objetivo)),
  ].map(c => [`${c.proveedor}:${c.id}`, c])).values()]);
  $effect(() => alEstado(error ? 'error' : ocupado ? 'pensando' : texto && !guardado ? 'esperando' : 'reposo',
    error || (ocupado ? 'Consultando el coordinador…' : texto && !guardado ? 'Revisa el plan del coordinador' : 'Coordinador disponible')));

  function cambiarProyecto() {
    const c = obtenerContextoLocal(proyecto);
    repo = proyectos.lista.find(p => p.id === proyecto)?.repo || c.repo || '';
    base = c.base_commit || proyectos.lista.find(p => p.id === proyecto)?.base_commit || ''; pruebas = c.test_command || '';
    codigo = c.archivos_codigo.join('\n'); archivosPruebas = c.archivos_pruebas.join('\n');
    texto = ''; revision = null; guardado = false; error = ''; aviso = '';
    if (proyecto) void ejecutar(preparar);
  }
  function aplicarContexto(c: ContextoCoordinador) {
    repo = c.repo; base = c.base_commit; pruebas = c.test_command;
    codigo = c.archivos_codigo.join('\n'); archivosPruebas = c.archivos_pruebas.join('\n');
    guardarContextoLocal(proyecto, { ...obtenerContextoLocal(proyecto), ...c });
  }
  async function preparar() {
    const id = proyecto;
    const c = await servicio.preparar(id, repo);
    if (!vigente || id !== proyecto) return;
    const combinado = combinarContextoPreparado(obtenerContextoLocal(id), c);
    repo = combinado.repo;
    base = combinado.base_commit;
    pruebas = combinado.test_command;
    codigo = combinado.archivos_codigo.join('\n');
    archivosPruebas = combinado.archivos_pruebas.join('\n');
    guardarContextoLocal(id, combinado);
  }
  function contexto(): ContextoCoordinador {
    if (!proyecto) throw new Error('¿Para qué proyecto preparo el plan?');
    if (!repo.trim() || !/^[a-f\d]{40}$/i.test(base)) throw new Error('No pude leer la carpeta del proyecto. Selecciona su carpeta en Avanzado.');
    return { proyecto_id: proyecto, repo: repo.trim(), base_commit: base, test_command: pruebas.trim(), archivos_codigo: lineas(codigo), archivos_pruebas: lineas(archivosPruebas) };
  }
  async function ejecutar(fn: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = ''; aviso = '';
    try { await fn(); } catch (e) { if (vigente) error = String(e); }
    finally { if (vigente) ocupado = false; }
  }
  function asignar(plan: NuevoObjetivoInput) {
    return { ...plan, cuenta_codex: cuentaCodex || undefined, cuenta_claude: cuentaClaude || undefined, cuenta_agy: cuentaAgy || undefined,
      tareas: plan.tareas.map(t => ({ ...t, cuenta: t.variantes.every(v => v.agente === roles.implementador.agente) ? t.cuenta : undefined,
        variantes: t.variantes.map(v => ({ ...v, agente: roles.implementador.agente, manifiesto: aplicarRolesAManifiesto(v.manifiesto, roles) })) })) };
  }
  function planificar() {
    void ejecutar(async () => {
      // Leer HEAD otra vez antes de enviar la petición al planificador.
      const detectado = await servicio.preparar(proyecto, repo);
      repo = detectado.repo; base = detectado.base_commit;
      if (!pruebas) pruebas = detectado.test_command;
      const elegido = contexto();
      const c = { ...elegido,
        archivos_codigo: elegido.archivos_codigo.length ? elegido.archivos_codigo : detectado.archivos_codigo,
        archivos_pruebas: elegido.archivos_pruebas.length ? elegido.archivos_pruebas : detectado.archivos_pruebas };
      if (!cuenta || !window.confirm(`Planificar con Claude · cuenta ${cuenta}. Consume cuota de tu suscripción (porcentaje restante: consulta la lectura de esta cuenta). Se envían el pedido y las rutas relativas indicadas. ¿Confirmar?`)) return;
      const id = crypto.randomUUID(); consulta = id;
      try {
        const resultado = await servicio.planificar(id, pedido, c, cuenta, true);
        const plan = resultado.plan;
        if (!vigente || consulta !== id) return;
        plan.titulo = pedido.trim().slice(0, 200);
        texto = JSON.stringify(asignar(plan), null, 2); revision = null; guardado = false;
        aplicarContexto(resultado.contexto);
        revision = await servicio.revisar(texto);
      } finally { if (consulta === id) consulta = ''; }
    });
  }
  function detenerConsulta() {
    const id = consulta; consulta = '';
    if (id) void servicio.cancelarPlanificacion(id).catch(e => { if (vigente) error = String(e); });
  }
  function revisar() {
    void ejecutar(async () => { revision = null; revision = await servicio.revisar(texto); });
  }
  function guardar() {
    void ejecutar(async () => {
      if (!revision || guardado) return;
      const objetivo = await servicio.guardar(texto, revision, true);
      // Conservar el resultado antes de refrescar: un fallo de lectura no debe duplicarlo.
      guardado = true;
      agregarMensajeChat(proyecto, { rol: 'asistente', texto: `Plan del coordinador: ${objetivo.titulo}. Guardado en pausa.`, objetivoId: objetivo.id });
      tareasUI.objetivos = [...tareasUI.objetivos.filter(o => o.id !== objetivo.id), objetivo];
      aviso = 'Objetivo guardado en pausa. Puedes iniciarlo desde Fases con los permisos y límites indicados para cada proveedor.';
    });
  }
  function continuar(id: string, tarea?: string) {
    void ejecutar(async () => {
      const o = tareasUI.objetivos.find(o => o.id === id);
      if (!o || (o.politica.permisos !== 'completo' && !window.confirm(`Confirmar ${tarea ? `fase ${tarea}` : 'continuación'} · ${o.titulo}\nCuentas: ${resumenCuentas(o) || 'Cuentas predeterminadas del motor'}\nMáximo: ${o.politica.max_invocaciones ?? 'según política'} invocaciones; reservadas: ${o.invocaciones_reservadas}. Consume cuota. Consulta abajo la cuota por cuenta antes de confirmar.`))) return;
      await servicio.continuar(id, true, tarea); await cargarTareas(true);
    });
  }
  async function detener(id: string) {
    if (deteniendo.includes(id)) return;
    deteniendo = [...deteniendo, id];
    try {
      await servicio.detener(id); await cargarTareas(true);
      if (vigente) aviso = 'Detención solicitada al motor. Se conserva el trabajo realizado.';
    } catch (e) { if (vigente) error = String(e); }
    finally { if (vigente) deteniendo = deteniendo.filter(x => x !== id); }
  }
  // App ya sondea si hay una ventana visible; cubrir el panda abierto con todas minimizadas.
  sondearVisible(cargarTareas, 5000, () => vinculados.length > 0 && (!authFde.usuario || ![...escritorio.trabajos, ...escritorio.paneles].some(v => !v.minimizada)), false);
  onMount(() => {
    void servicioCuotas.listar().then(lista => {
      if (!vigente) return;
      cuentas = lista; cuenta = lista.find(c => c.proveedor === 'claude')?.id ?? '';
      cuentaClaude = cuenta; cuentaCodex = lista.find(c => c.proveedor === 'codex')?.id ?? ''; cuentaAgy = lista.find(c => c.proveedor === 'agy')?.id ?? '';
    }).catch(e => { if (vigente) error = String(e); });
    void cargarTareas();
    if (proyecto) cambiarProyecto();
    return () => { vigente = false; detenerConsulta(); };
  });
</script>

<section aria-label="Coordinador de agentes">
  <h3>Coordinar un pedido grande</h3>
  <p>Revisa el plan antes de guardar. Planificar consume cuota y requiere confirmación. Continuar consume cuota y respeta el modo elegido; Completo no pide otra aprobación. El panda no tiene shell ni escribe en terminales. No publica, hace push ni borra.</p>
  <fieldset disabled={ocupado || guardado}>
    <label>Proyecto<select bind:value={proyecto} onchange={cambiarProyecto}><option value="">Elige un proyecto</option>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>
    <label>Pedido<textarea oninput={() => { texto = ''; revision = null; }} bind:value={pedido} rows="4" maxlength="2000"></textarea></label>
    <p role="status">{repo ? `Carpeta: ${repo}. Base Git: ${base.slice(0, 8)}. ${pruebas ? `Pruebas: ${pruebas}.` : 'El plan propondrá cómo verificar el proyecto.'}` : 'Prepararé una carpeta dedicada si el proyecto aún no tiene repositorio.'} Los archivos los propone el plan; podrás revisarlos antes de aprobar.</p>
    <details use:plegable oninput={() => { texto = ''; revision = null; }}><summary>Avanzado · contexto y permisos del plan</summary>
      <label>Repositorio<input bind:value={repo} /></label><label>Base Git (SHA-1)<input bind:value={base} maxlength="40" /></label>
      <label>Comando de pruebas del motor<input bind:value={pruebas} /></label>
      <label>Archivos de código autorizados, uno por línea<textarea bind:value={codigo} rows="3"></textarea></label>
      <label>Archivos de pruebas autorizados, uno por línea<textarea bind:value={archivosPruebas} rows="3"></textarea></label>
    </details>
    <label>Cuenta para planificar · Claude<select bind:value={cuenta}><option value="">Elige una cuenta</option>{#each cuentas.filter(c => c.proveedor === 'claude') as c}<option value={c.id}>{c.nombre} · {c.id}</option>{/each}</select></label>
  </fieldset>
  {#if cuenta}{#key cuenta}<CuotaCuenta proveedor="claude" {cuenta} />{/key}{/if}
  <button class="primario" disabled={ocupado || guardado || !pedido.trim() || !proyecto || !cuenta} onclick={planificar}>Confirmar planificación con modelo</button>
  {#if consulta}<button onclick={detenerConsulta}>Detener planificación</button>{/if}
  {#if texto}
    {#if guardado}<button onclick={() => { guardado = false; texto = ''; revision = null; }}>Preparar otro pedido</button>{/if}
    <fieldset disabled={ocupado || guardado}>
      <details use:plegable><summary>Roles, modelos y cuentas propuestas</summary><SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={ocupado || guardado} compacto />
        <button onclick={() => { try { texto = JSON.stringify(asignar(JSON.parse(texto)), null, 2); revision = null; } catch (e) { error = String(e); } }}>Aplicar roles y cuentas al borrador</button>
      </details>
      <details use:plegable><summary>Avanzado · editar el plan</summary><EditorPlan bind:texto {cuentas} deshabilitado={ocupado || guardado} /></details>
      <p>El borrador usa permisos estrictos para conservar los archivos de cada fase. Revisa la política efectiva antes de guardar.</p>
      <button onclick={revisar}>Validar y revisar plan con Fiber</button>
    </fieldset>
    {#if revision}
      <p>{LIMITACION_MOTOR}</p>
      <p>Permisos: {nombreGuardado(revision.previa.politica.permisos)}</p>
      <p>Cuentas: {resumenCuentas(revision.plan)} · Presupuesto máximo: {revision.plan.politica.max_invocaciones} invocaciones. Guardar no ejecuta agentes.</p>
      <ol>{#each revision.previa.tareas as t}<li><strong>{t.id}</strong>: {t.criterio}<p>{t.agentes.join(', ')} · depende de {t.depende_de.join(', ') || 'ninguna'} · {t.invocaciones_por_intento} invocaciones por intento</p>{#each t.contratos as c}<p>Escritura: {resumirAlcance(c.alcance)}</p>{/each}</li>{/each}</ol>
      <button class="primario" disabled={ocupado || guardado || texto !== revision.texto} onclick={guardar}>{guardado ? 'Guardado en pausa' : 'Aprobar plan y guardar en pausa'}</button>
    {/if}
  {/if}
  <h3>Seguimiento real</h3>
  <button disabled={ocupado || tareasUI.cargando} onclick={() => void cargarTareas(true)}>Actualizar estados</button>
  {#if tareasUI.error}<p transition:suave|global role="alert">{tareasUI.error}</p>{/if}
  {#each vinculados as v (v.id)}
    <article><h4>{v.titulo} · {etiquetaEstadoObjetivo(v.objetivo.estado)}</h4><p role="status">{avisoObjetivo(v.objetivo)}</p>
      <p>Cuentas: {resumenCuentas(v.objetivo) || 'Predeterminadas del motor'}</p>
      <button disabled={ocupado || v.objetivo.cancelado || v.objetivo.estado === 'verificado'} onclick={() => continuar(v.id)}>Confirmar y continuar objetivo</button>
      <button disabled={deteniendo.includes(v.id)} onclick={() => void detener(v.id)}>{deteniendo.includes(v.id) ? 'Deteniendo…' : 'Detener'}</button>
      <ol>{#each v.objetivo.tareas as t (t.id)}<li><button onclick={() => abrirTareaTablero(proyecto, v.id, t.id)}>{t.id} · {etiquetaEstadoTarea(t.estado)}</button><p>{t.motivo}</p>
        {#if t.estado === 'esperando_aprobacion' || t.estado === 'pendiente' && t.revision_manual}<button disabled={ocupado} onclick={() => continuar(v.id, t.id)}>Confirmar y lanzar fase {t.id}</button>{/if}
      </li>{/each}</ol>
    </article>
  {:else}<p>No hay objetivos vinculados a este proyecto.</p>{/each}
  {#if cuentasUsadas.length}<details use:plegable bind:open={cuotasAbiertas}><summary>Cuota de las cuentas de ejecución</summary>{#if cuotasAbiertas}{#each cuentasUsadas as c (`${c.proveedor}:${c.id}`)}<h4>{c.nombre} · {c.id}</h4><CuotaCuenta proveedor={c.proveedor} cuenta={c.id} />{/each}{/if}</details>{/if}
  {#if ocupado}<p role="status">{consulta ? 'Planificando…' : 'Consultando el motor…'}</p>{/if}
  {#if aviso}<p role="status">{aviso}</p>{/if}{#if error}<p transition:suave|global role="alert">{error}</p>{/if}
</section>

<style>
  section,fieldset,label{display:grid;gap:.6rem;min-width:0}section{gap:.85rem}fieldset{border:0;padding:0;margin:0}h3,h4,p{overflow-wrap:anywhere;margin:0}h3{font-size:1rem}h4{font-size:var(--f-base)}p,li{font-size:var(--f-sec);line-height:1.5;overflow-wrap:anywhere}p{color:var(--txt2)}input,select,textarea{width:100%;padding:.6rem;border:1px solid var(--linea2);border-radius:var(--r-control);font:inherit;background:var(--campo);color:var(--txt)}textarea{resize:vertical}button{min-height:2.25rem;padding:.5rem .75rem;background:var(--campo);color:var(--txt);border:1px solid var(--linea2);border-radius:var(--r-control);white-space:normal}button:hover:not(:disabled){background:var(--hover)}button:disabled{opacity:.55}.primario{background:var(--vidrio-pri-fondo);color:var(--vidrio-pri-texto);border-color:var(--vidrio-pri-borde);box-shadow:var(--vidrio-pri-sombra);-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px)}.primario:hover:not(:disabled){background:var(--vidrio-pri-hover);border-color:var(--vidrio-pri-borde-hover)}button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}summary{cursor:pointer;padding:.5rem 0}article{display:grid;gap:.6rem;padding-block:.75rem;border-top:1px solid var(--linea)}ol{padding-left:1.25rem;margin:0}[role=alert]{color:var(--rojo)}
</style>
