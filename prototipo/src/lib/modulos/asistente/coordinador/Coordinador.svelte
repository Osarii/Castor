<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { proyectos, nav, chats, tareasUI, cargarTareas, tareasVisibles, agregarMensajeChat, obtenerContextoLocal, guardarContextoLocal } from '$lib/estado';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import { detectarRoles } from '$lib/modulos/persistente/detectarRoles';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import { aplicarRolesAManifiesto, crearConfigRolesPorDefecto } from '$lib/util/rolesAgentes';
  import FasesPrevistas from '$lib/modulos/persistente/FasesPrevistas.svelte';
  import { crearObjetivoPorFases, type RevisionFases } from '$lib/servicios/vistaFases';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import { agruparTareas } from '$lib/modulos/hoy/hoyModelo';
  import { desfaseHaz, estadoHazProyecto, estiloHaz } from '$lib/ui/hazBordeModelo';
  import HazBorde from '$lib/ui/HazBorde.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { servicioCoordinador as servicio } from './servicio';
  import { combinarContextoPreparado, resumenCuentas } from './modelo';
  import type { Estado } from '../modelo';
  import SeguimientoCoordinador from './SeguimientoCoordinador.svelte';
  import EditorDecisiones from './EditorDecisiones.svelte';
  import { ajustarSkillsPorFase, aplicarDecisiones, validarDecisionesAprobadas, type Decisiones } from './decisionesModelo';
  import type { AgentePlan } from '$lib/servicios/vistaFases';

  let { alEstado, alEscuchar, alOcuparVoz, visible = true }: {
    alEstado: (estado: Estado, texto: string) => void;
    alEscuchar: (activo: boolean) => void;
    alOcuparVoz: (activo: boolean) => void;
    visible?: boolean;
  } = $props();
  let campoPedido: HTMLTextAreaElement;

  let proyecto = $state(nav.proyecto || chats.activoProyectoId || ''), pedido = $state(''), repo = $state(''), base = $state(''), pruebas = $state('');
  let codigo = $state(''), archivosPruebas = $state('');
  let error = $state(''), aviso = $state('');
  let ocupado = $state(false), vigente = true;
  let deteniendo = $state<string[]>([]);
  let guardado = $state(false);
  let decisiones = $state<Decisiones>();
  let contextoDetectado: Awaited<ReturnType<typeof servicio.preparar>> | undefined;
  let solicitudId = crypto.randomUUID();
  let roles = $state(crearConfigRolesPorDefecto());
  let cuentaCodex = $state(''), cuentaClaude = $state(''), cuentaAgy = $state('');
  let agentes = $state<typeof roles.implementador.agente[]>([]);
  let revisores = $state<import('$lib/util/rolesAgentes').AgenteRol[]>([]);
  function cargarAgentes() {
    void detectarRoles().then(resultado => {
      if (!vigente) return;
      agentes = resultado.agentes;
      revisores = resultado.revisores;
      if (!resultado.roles) return;
      roles = resultado.roles;
      cuentaCodex = resultado.cuentas.codex ?? '';
      cuentaClaude = resultado.cuentas.claude ?? '';
      cuentaAgy = resultado.cuentas.agy ?? '';
    }).catch(() => { if (vigente) error = 'No se pudieron consultar los agentes.'; });
  }
  $effect(cargarAgentes);
  const id = $props.id();
  const numero = new Intl.NumberFormat('es-CR');
  const grupos = $derived(agruparTareas(tareasVisibles()));
  const vinculados = $derived(grupos.get(proyecto) ?? []);
  const proyectoMotor = $derived(proyectos.lista.find(p => p.id === proyecto)?.trabajo_id ?? proyecto);
  const lineas = (s: string) => s.split('\n').map(x => x.trim()).filter(Boolean);
  $effect(() => alEstado(error ? 'error' : ocupado ? 'pensando' : 'reposo',
    error || (ocupado ? 'Consultando el coordinador…' : 'Coordinador disponible')));

  function cambiarProyecto() {
    contextoDetectado = undefined;
    const c = obtenerContextoLocal(proyecto);
    repo = proyectos.lista.find(p => p.id === proyecto)?.repo || c.repo || '';
    base = c.base_commit || proyectos.lista.find(p => p.id === proyecto)?.base_commit || ''; pruebas = c.test_command || '';
    codigo = c.archivos_codigo.join('\n'); archivosPruebas = c.archivos_pruebas.join('\n');
    guardado = false; error = ''; aviso = ''; solicitudId = crypto.randomUUID();
    if (proyecto) void ejecutar(preparar);
  }
  async function preparar() {
    const id = proyecto;
    const c = await servicio.preparar(id, repo);
    if (!vigente || id !== proyecto) return;
    contextoDetectado = c;
    const combinado = combinarContextoPreparado(obtenerContextoLocal(id), c);
    repo = combinado.repo;
    base = combinado.base_commit;
    pruebas = combinado.test_command;
    codigo = '';
    archivosPruebas = '';
    guardarContextoLocal(id, combinado);
  }
  async function ejecutar(fn: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = ''; aviso = '';
    try { await fn(); } catch (e) { if (vigente) error = String(e); }
    finally { if (vigente) ocupado = false; }
  }
  function planificarConDecisiones(texto: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modelo?: string) {
    return servicio.planificarDecisiones(texto, {
      proyecto_id: proyectoMotor, repo: repo.trim(), base_commit: base.trim(), test_command: pruebas.trim(),
      archivos_codigo: contextoDetectado?.repo === repo.trim() ? contextoDetectado.archivos_codigo : lineas(codigo),
      archivos_pruebas: contextoDetectado?.repo === repo.trim() ? contextoDetectado.archivos_pruebas : lineas(archivosPruebas),
    }, agente, cuenta, confirmado, modelo, proyectoMotor);
  }
  async function guardar(revision: RevisionFases, decisiones?: Decisiones) {
    const p = proyectos.lista.find(p => p.id === proyecto);
    if (!p || !base.trim()) throw new Error('Elige un proyecto con repositorio y commit base.');
    if (!decisiones) throw new Error('Prepara y revisa las decisiones antes de empezar.');
    validarDecisionesAprobadas(decisiones, revision.fasesEditadas, roles.implementador.agente);
    const alcance = [...lineas(codigo), ...lineas(archivosPruebas)];
    const agente = roles.implementador.agente;
    const manifiesto = aplicarRolesAManifiesto({
      schema: 'orchestor.mission/v1',
      project: { id: p.trabajo_id ?? p.id, repo: repo.trim(), base_commit: base.trim(), test_command: decisiones.test_command.trim() || undefined },
      datos_proyecto: { decisiones: { ...decisiones, skills: decisiones.skills.filter(s => s.elegida) } },
      objective: revision.prompt.slice(0, 1200), authorized_files: alcance.length ? alcance : ['**'],
      assignments: [{ id: 'principal', agent: agente, write_scope: alcance.length ? alcance : ['**'] }],
    }, roles);
    const plan: NuevoObjetivoInput = {
      solicitud_id: solicitudId, titulo: pedido.trim().slice(0, 200),
      cuenta_codex: cuentaCodex || undefined, cuenta_claude: cuentaClaude || undefined, cuenta_agy: cuentaAgy || undefined,
      politica: { permisos: 'medio', modo: 'autonomo_controlado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
      tareas: [{ id: 'principal', criterio: pedido.trim().slice(0, 600), depende_de: [], revision_manual: true,
        variantes: [{ agente, manifiesto }] }],
    };
    const objetivo = await crearObjetivoPorFases(revision.prompt, repo.trim(), plan, {
      ...revision, fasesEditadas: aplicarDecisiones(revision.fasesEditadas, decisiones),
    });
    guardado = true;
    agregarMensajeChat(proyecto, { rol: 'asistente', texto: `Plan del coordinador: ${objetivo.titulo}.`, objetivoId: objetivo.id });
    tareasUI.objetivos = [...tareasUI.objetivos.filter(o => o.id !== objetivo.id), objetivo];
    try { await servicioObjetivos.continuar(objetivo.id, true, true); aviso = 'Plan enviado al coordinador.'; }
    catch (e) { aviso = `El objetivo quedó en pausa. ${String(e)}`; }
    await cargarTareas(true);
  }
  function continuar(id: string, tarea?: string) {
    void ejecutar(async () => {
      const o = tareasUI.objetivos.find(o => o.id === id);
      if (!o || (o.politica.permisos !== 'completo' && !window.confirm(`Confirmar ${tarea ? `fase ${tarea}` : 'continuación'} · ${o.titulo}\nCuentas: ${resumenCuentas(o) || 'Cuentas predeterminadas del motor'}\nMáximo: ${o.politica.max_invocaciones ?? 'según política'} invocaciones; reservadas: ${o.invocaciones_reservadas}. Consume cuota.`))) return;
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
  sondearVisible(cargarTareas, 5000, () => vinculados.length > 0 && !authFde.usuario, false);
  onMount(() => {
    void cargarTareas();
    if (proyecto) cambiarProyecto();
    return () => { vigente = false; };
  });
</script>

{#snippet encabezado(titulo: string, listo: boolean)}
  <header class="encabezado">
    <h3>{titulo}</h3>
    {#if listo}<span class="listo"><Icono nombre="check" />Listo</span>{/if}
  </header>
{/snippet}

<section class="planificador" aria-label="Coordinador de agentes">
  <p class="introduccion">Divide un pedido grande en fases para tus agentes</p>

  <Tarjeta>
    {@render encabezado('1 · Proyecto', !!proyecto)}
    <fieldset disabled={ocupado || guardado} aria-label="Proyecto">
      <div class="proyectos" role="group" aria-label="Proyectos disponibles">
        {#each proyectos.lista as p (p.id)}
          {@const estado = estadoHazProyecto(grupos.get(p.id) ?? [])}
          {@const estilo = estiloHaz(estado)}
          <button class="proyecto" type="button" aria-pressed={proyecto === p.id} title={p.nombre}
            onclick={() => { if (proyecto !== p.id) { proyecto = p.id; cambiarProyecto(); } }}>
            <strong>{p.nombre}</strong>
            {#if estilo}<small>{estilo.etiqueta}</small><HazBorde {estado} desfase={desfaseHaz(p.id)} />{/if}
          </button>
        {:else}
          <p>Todavía no hay proyectos disponibles.</p>
        {/each}
      </div>
      <p role="status">
        {#if repo}
          Carpeta: {repo} · Base Git: {base ? base.slice(0, 8) : 'Sin detectar'} · Pruebas: {pruebas || 'El plan propondrá cómo verificar el proyecto'}
        {:else}
          {proyecto ? 'Prepararé una carpeta dedicada si el proyecto aún no tiene repositorio.' : 'Elige un proyecto para consultar su carpeta, base Git y pruebas.'}
        {/if}
      </p>
      <details use:plegable>
        <summary>Avanzado · contexto y permisos del plan</summary>
        <div class="campos">
          <label>Repositorio<input bind:value={repo} /></label>
          <label>Base Git (SHA-1)<input bind:value={base} maxlength="40" /></label>
          <label>Comando de pruebas del motor<input bind:value={pruebas} /></label>
          <label>Archivos de código autorizados, uno por línea<textarea bind:value={codigo} rows="3"></textarea></label>
          <label>Archivos de pruebas autorizados, uno por línea<textarea bind:value={archivosPruebas} rows="3"></textarea></label>
        </div>
      </details>
    </fieldset>
  </Tarjeta>

  <Tarjeta>
      {@render encabezado('2 · Pedido', !!pedido.trim())}
      <textarea aria-label="Pedido" aria-describedby={id + '-caracteres'} disabled={ocupado || guardado}
        bind:this={campoPedido} bind:value={pedido} rows="4" maxlength="2000"
        placeholder="Describe el pedido que quieres dividir en fases"></textarea>
      <div class="pedido-acciones">
        <p id={id + '-caracteres'} class="contador" aria-label={numero.format(pedido.length) + ' de 2 000 caracteres'}>
          {numero.format(pedido.length)} / {numero.format(2000)}
        </p>
        {#if visible}
          <ControlDictado deshabilitado={ocupado || guardado} {alEscuchar} alOcupar={alOcuparVoz}
            alTexto={dictado => {
              pedido = [pedido.trimEnd(), dictado].filter(Boolean).join(' ');
              campoPedido?.focus();
            }} />
        {/if}
      </div>
      {#if pedido.length > 2000}<p role="status">Acorta el pedido a 2 000 caracteres antes de planificar.</p>{/if}
  </Tarjeta>

  {#if aviso}<p role="status">{aviso}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if guardado}
    <button class="control-vista" type="button" onclick={() => { guardado = false; pedido = ''; aviso = ''; solicitudId = crypto.randomUUID(); }}>Preparar otro pedido</button>
  {:else if proyecto && repo && base && pedido.trim()}
    <Tarjeta>
      <p>Planificar consume cuota y requiere confirmación. Revisa el plan y los archivos propuestos antes de guardar.</p>
      <details use:plegable>
        <summary>Roles y cuentas de ejecución</summary>
        <p>Continuar consume cuota y respeta el modo de permisos elegido. El modo Completo permite continuar sin otra aprobación.</p>
        <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={ocupado || !agentes.length} opciones={agentes} {revisores} compacto />
      </details>
      <FasesPrevistas prompt={pedido} {repo} agente={roles.implementador.agente} proveedoresPermitidos={agentes} proyectoPlan={proyectoMotor}
        concurrenciaMaximaFases={2} onCrear={guardar} {planificarConDecisiones} bind:decisiones
        alCambiarFases={(origen, destino, accion) => { if (decisiones) ajustarSkillsPorFase(decisiones, origen, destino, accion); }}>
        {#snippet editarDecisiones(actual, aviso, deshabilitado, fases)}
          {#if decisiones}
            {#key actual}
              <EditorDecisiones bind:decisiones {aviso} {deshabilitado} {fases}
                proyecto={{ id: proyectoMotor, nombre: proyectos.lista.find(p => p.id === proyecto)?.nombre ?? proyecto }} />
            {/key}
          {/if}
        {/snippet}
      </FasesPrevistas>
    </Tarjeta>
  {/if}

  <SeguimientoCoordinador {proyecto} {vinculados} {ocupado} {deteniendo} {continuar} {detener} />
</section>

<style>
  .planificador { container-type:inline-size; display:grid; gap:12px; min-width:0; font-family:var(--sans); }
  .introduccion { font-size:var(--f-base); }
  p,h3 { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); font-size:var(--f-sec); line-height:1.45; }
  h3 { font-size:var(--f-base); }
  .encabezado,.listo { display:flex; align-items:center; flex-wrap:wrap; gap:6px 10px; }
  .encabezado { justify-content:space-between; }
  .listo { gap:4px; color:var(--salvia-estado, var(--ok)); font-size:var(--f-sec); }
  .listo :global(.ic) { width:14px; height:14px; }
  fieldset,.campos,label { display:grid; gap:8px; min-width:0; }
  fieldset { border:0; margin:0; padding:0; }
  label { font-size:var(--f-sec); }
  input,textarea { width:100%; min-width:0; padding:7px 9px; border:1px solid var(--linea2); border-radius:var(--r-control); font:inherit; background:var(--campo); color:var(--txt); }
  textarea { resize:vertical; }
  summary { cursor:default; padding-block:6px; font-size:var(--f-sec); }
  .proyectos {
    display:grid; grid-template-columns:repeat(auto-fill, minmax(min(100%, 10rem), 1fr)); grid-auto-rows:3.5rem;
    gap:8px; max-height:calc(10.5rem + 20px); overflow:auto; overscroll-behavior:contain; padding:2px;
  }
  .proyecto {
    position:relative; display:grid; align-content:center; gap:2px; min-width:0; padding:6px 10px;
    border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); text-align:start; color:var(--txt);
  }
  .proyecto:hover:not(:disabled) { background:var(--hover); }
  .proyecto[aria-pressed='true'] { border-color:var(--atn); box-shadow:inset 0 0 0 1px var(--atn); }
  .proyecto :is(strong,small) { white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .proyecto small { color:var(--txt2); font-size:var(--f-etiqueta); }
  button:focus-visible,input:focus-visible,textarea:focus-visible,summary:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .proyecto:focus-visible { outline-offset:-4px; }
  .pedido-acciones { display:flex; align-items:center; justify-content:flex-end; gap:8px; }
  .contador { text-align:end; font-variant-numeric:tabular-nums; }
  button.control-vista { white-space:normal; }
  [role='alert'] { color:var(--rojo); }
</style>
