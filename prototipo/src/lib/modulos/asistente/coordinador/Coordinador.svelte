<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { LIMITACION_MOTOR, nombreGuardado } from '$lib/modulos/permisos/modelo';
  import { resumirAlcance } from '$lib/modulos/persistente/alcance';
  import { onMount } from 'svelte';
  import { proyectos, nav, chats, tareasUI, cargarTareas, tareasVisibles, agregarMensajeChat, obtenerContextoLocal, guardarContextoLocal } from '$lib/estado';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import { servicioCuotas } from '$lib/modulos/cuotas/servicio';
  import type { CuentaCuota } from '$lib/modulos/cuotas/modelo';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import { aplicarRolesAManifiesto, crearConfigRolesPorDefecto } from '$lib/util/rolesAgentes';
  import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import { agruparTareas } from '$lib/modulos/hoy/hoyModelo';
  import { desfaseHaz, estadoHazProyecto, estiloHaz } from '$lib/ui/hazBordeModelo';
  import HazBorde from '$lib/ui/HazBorde.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { servicioCoordinador as servicio } from './servicio';
  import { combinarContextoPreparado, faltaParaPlanificar, resumenCuentas, type ContextoCoordinador } from './modelo';
  import type { Estado } from '../modelo';
  import EditorPlan from './EditorPlan.svelte';
  import SeguimientoCoordinador from './SeguimientoCoordinador.svelte';

  let { alEstado, alEscuchar, alOcuparVoz, visible = true }: {
    alEstado: (estado: Estado, texto: string) => void;
    alEscuchar: (activo: boolean) => void;
    alOcuparVoz: (activo: boolean) => void;
    visible?: boolean;
  } = $props();
  let campoPedido: HTMLTextAreaElement;
  let vozOcupada = $state(false);

  let proyecto = $state(nav.proyecto || chats.activoProyectoId || ''), pedido = $state(''), repo = $state(''), base = $state(''), pruebas = $state('');
  let codigo = $state(''), archivosPruebas = $state(''), cuenta = $state('');
  let cuentas = $state<CuentaCuota[]>([]), error = $state(''), aviso = $state('');
  let ocupado = $state(false), consulta = $state(''), vigente = true;
  let deteniendo = $state<string[]>([]);
  let texto = $state(''), guardado = $state(false);
  let revision = $state<Awaited<ReturnType<typeof servicio.revisar>> | null>(null);
  let roles = $state(crearConfigRolesPorDefecto());
  let cuentaCodex = $state(''), cuentaClaude = $state(''), cuentaAgy = $state('');
  let estadoCuentas = $state<'cargando' | 'leidas' | 'error'>('cargando');
  const id = $props.id();
  const numero = new Intl.NumberFormat('es-CR');
  $effect(() => { if (revision && revision.texto !== texto) revision = null; });
  const grupos = $derived(agruparTareas(tareasVisibles()));
  const vinculados = $derived(grupos.get(proyecto) ?? []);
  const cuentasClaude = $derived(cuentas.filter(c => c.proveedor === 'claude'));
  const requisitos = $derived(faltaParaPlanificar({ proyecto, pedido, cuenta, ocupado, guardado }));
  const lineas = (s: string) => s.split('\n').map(x => x.trim()).filter(Boolean);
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
      if (!cuenta || !window.confirm(`Planificar con Claude · cuenta ${cuenta}. Consume cuota de tu suscripción. Se envían el pedido y las rutas relativas indicadas. ¿Confirmar?`)) return;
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
    void servicioCuotas.listar().then(lista => {
      if (!vigente) return;
      cuentas = lista; cuenta = lista.find(c => c.proveedor === 'claude')?.id ?? '';
      cuentaClaude = cuenta; cuentaCodex = lista.find(c => c.proveedor === 'codex')?.id ?? ''; cuentaAgy = lista.find(c => c.proveedor === 'agy')?.id ?? '';
      estadoCuentas = 'leidas';
    }).catch(e => {
      if (!vigente) return;
      estadoCuentas = 'error';
      error = String(e);
    });
    void cargarTareas();
    if (proyecto) cambiarProyecto();
    return () => { vigente = false; detenerConsulta(); };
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
      <details use:plegable oninput={() => { texto = ''; revision = null; }}>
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
        oninput={() => { texto = ''; revision = null; }} bind:this={campoPedido} bind:value={pedido} rows="4" maxlength="2000"
        placeholder="Describe el pedido que quieres dividir en fases"></textarea>
      <div class="pedido-acciones">
        <p id={id + '-caracteres'} class="contador" aria-label={numero.format(pedido.length) + ' de 2 000 caracteres'}>
          {numero.format(pedido.length)} / {numero.format(2000)}
        </p>
        {#if visible}
          <ControlDictado deshabilitado={ocupado || guardado} {alEscuchar} alOcupar={activo => { vozOcupada = activo; alOcuparVoz(activo); }}
            alTexto={dictado => {
              pedido = [pedido.trimEnd(), dictado].filter(Boolean).join(' ');
              texto = ''; revision = null; campoPedido?.focus();
            }} />
        {/if}
      </div>
      {#if pedido.length > 2000}<p role="status">Acorta el pedido a 2 000 caracteres antes de planificar.</p>{/if}
      {#if cuentasClaude.length}
        <label class="cuenta-plan"><span>Planificar con · Claude ·</span>
          <select bind:value={cuenta} disabled={ocupado || guardado}>
            <option value="">Elige una cuenta</option>
            {#each cuentasClaude as c (c.id)}<option value={c.id}>{c.nombre} · {c.id}</option>{/each}
          </select>
        </label>
      {:else}
        <p role="status">
          {#if estadoCuentas === 'cargando'}Leyendo cuentas locales…
          {:else if estadoCuentas === 'error'}No se pudieron leer las cuentas locales.
          {:else}No hay cuentas de Claude. Puedes agregar una en Ajustes › Agentes y ejecución › Cuentas de Claude.
          {/if}
        </p>
      {/if}
  </Tarjeta>

  <div class="confirmacion">
    <div class="acciones">
      {#if consulta}<button class="control-vista" onclick={detenerConsulta}>Detener planificación</button>{/if}
      <button class="control-vista primaria-vista planificar" use:relleno disabled={requisitos.deshabilitado || pedido.length > 2000 || vozOcupada}
        aria-describedby={requisitos.frase ? id + '-requisitos' : undefined}
        onclick={planificar}><EtiquetaRodante>Confirmar planificación con modelo</EtiquetaRodante></button>
    </div>
    <p id={id + '-requisitos'} role="status" class="requisitos">{requisitos.frase}</p>
    {#if ocupado}<p role="status">{consulta ? 'Planificando…' : 'Consultando el motor…'}</p>{/if}
    {#if aviso}<p role="status">{aviso}</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </div>

  {#if texto}
    <Tarjeta>
      {@render encabezado('3 · Plan', guardado)}
      {#if guardado}<button class="control-vista accion-plan" onclick={() => { guardado = false; texto = ''; revision = null; }}>Preparar otro pedido</button>{/if}
      <fieldset disabled={ocupado || guardado} aria-label="Revisar el plan">
        <details use:plegable>
          <summary>Roles, modelos y cuentas propuestas</summary>
          <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={ocupado || guardado} compacto />
          <button class="control-vista accion-plan" onclick={() => { try { texto = JSON.stringify(asignar(JSON.parse(texto)), null, 2); revision = null; } catch (e) { error = String(e); } }}>Aplicar roles y cuentas al borrador</button>
        </details>
        <details use:plegable>
          <summary>Avanzado · editar el plan</summary>
          <EditorPlan bind:texto {cuentas} deshabilitado={ocupado || guardado} />
        </details>
        <p>El borrador usa permisos estrictos para conservar los archivos de cada fase. Revisa la política efectiva antes de guardar.</p>
        <button class="control-vista accion-plan" onclick={revisar}>Validar y revisar plan con Fiber</button>
      </fieldset>
      {#if revision}
        <p>{LIMITACION_MOTOR}</p>
        <p>Permisos: {nombreGuardado(revision.previa.politica.permisos)}</p>
        <p>Cuentas: {resumenCuentas(revision.plan)} · Presupuesto máximo: {revision.plan.politica.max_invocaciones} invocaciones. Guardar no ejecuta agentes.</p>
        <ol class="fases" aria-label="Vista previa de fases">
          {#each revision.previa.tareas as t (t.id)}
            <li>
              <h4>{t.id}</h4>
              <p>{t.criterio}</p>
              <p>{t.agentes.join(', ')} · Depende de {t.depende_de.join(', ') || 'ninguna fase'} · {t.invocaciones_por_intento} invocaciones por intento</p>
              {#each t.contratos as c}<p>Escritura: {resumirAlcance(c.alcance)}</p>{/each}
            </li>
          {/each}
        </ol>
        <button class="control-vista primaria-vista accion-plan planificar" use:relleno disabled={ocupado || guardado || texto !== revision.texto}
          onclick={guardar}><EtiquetaRodante>{guardado ? 'Guardado en pausa' : 'Aprobar plan y guardar en pausa'}</EtiquetaRodante></button>
      {/if}
    </Tarjeta>
  {/if}

  <SeguimientoCoordinador {proyecto} {vinculados} {ocupado} {deteniendo} {continuar} {detener} />

  <ComoFunciona>
    <p>Revisa el plan y los archivos propuestos antes de guardar. Planificar consume cuota y requiere confirmación.</p>
    <p>Continuar consume cuota y respeta el modo de permisos elegido. El modo Completo permite continuar sin otra aprobación. El panda no tiene shell ni escribe en terminales. Tampoco publica, hace push ni borra.</p>
  </ComoFunciona>
</section>

<style>
  .planificador { container-type:inline-size; display:grid; gap:12px; min-width:0; font-family:var(--sans); }
  .introduccion { font-size:var(--f-base); }
  p,h3,h4 { margin:0; overflow-wrap:anywhere; }
  p { color:var(--txt2); font-size:var(--f-sec); line-height:1.45; }
  h3,h4 { font-size:var(--f-base); }
  .encabezado,.acciones,.listo { display:flex; align-items:center; flex-wrap:wrap; gap:6px 10px; }
  .encabezado { justify-content:space-between; }
  .listo { gap:4px; color:var(--salvia-estado, var(--ok)); font-size:var(--f-sec); }
  .listo :global(.ic) { width:14px; height:14px; }
  fieldset,.campos,label { display:grid; gap:8px; min-width:0; }
  fieldset { border:0; margin:0; padding:0; }
  label { font-size:var(--f-sec); }
  input,select,textarea { width:100%; min-width:0; padding:7px 9px; border:1px solid var(--linea2); border-radius:var(--r-control); font:inherit; background:var(--campo); color:var(--txt); }
  textarea { resize:vertical; }
  summary { cursor:pointer; padding-block:6px; font-size:var(--f-sec); }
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
  button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .proyecto:focus-visible { outline-offset:-4px; }
  .pedido-acciones { display:flex; align-items:center; justify-content:flex-end; gap:8px; }
  .cuenta-plan { display:flex; flex-wrap:wrap; align-items:center; }
  .cuenta-plan select { width:auto; max-width:100%; }
  .contador { text-align:end; font-variant-numeric:tabular-nums; }
  .confirmacion { display:grid; gap:4px; text-align:end; }
  .acciones { justify-content:flex-end; }
  .planificador button.planificar:disabled {
    background:var(--campo); color:var(--txt2); border-color:var(--linea2);
    box-shadow:none; opacity:1; cursor:not-allowed;
  }
  .planificar:disabled :global([data-relleno]),
  .planificar:disabled :global([data-etiqueta-rodante][aria-hidden]) { visibility:hidden; }
  .planificar:disabled :global([data-etiqueta-rodante]:not([aria-hidden])) { transform:none !important; }
  button.control-vista { white-space:normal; }
  [role='alert'] { color:var(--rojo); }
  .accion-plan { justify-self:start; }
  details .accion-plan { margin-block:6px; }
  .fases { list-style:none; display:grid; gap:8px; margin:0; padding:0; }
  .fases li { display:grid; gap:4px; padding:10px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); }
</style>
