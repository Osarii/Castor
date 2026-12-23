<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { proyectos, nav, chats, tareasUI, cargarTareas, tareasVisibles, agregarMensajeChat, obtenerContextoLocal, guardarContextoLocal } from '$lib/estado';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { authFde } from '$lib/estado/authEscritorio.svelte';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import { detectarRoles } from '$lib/modulos/persistente/detectarRoles';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import { aplicarRolesAManifiesto, crearConfigRolesPorDefecto } from '$lib/util/rolesAgentes';
  import FasesPrevistas from '$lib/modulos/persistente/FasesPrevistas.svelte';
  import { ESTADO_FASES_VACIO, type EstadoFasesPrevistas } from '$lib/modulos/persistente/planFasesModelo';
  import { crearObjetivoPorFases, type CapaStack, type RevisionFases, type AgentePlan } from '$lib/servicios/vistaFases';
  import { servicioObjetivos, type NuevoObjetivoInput } from '$lib/servicios/objetivos';
  import { agruparTareas } from '$lib/modulos/hoy/hoyModelo';
  import { ladosDeTareas } from '$lib/modulos/hoy/portadaHoyModelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import IndicadorDespliegue from '$lib/ui/pagina/IndicadorDespliegue.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { estadoHazProyecto, estiloHaz } from '$lib/ui/hazBordeModelo';
  import { servicioCoordinador as servicio } from './servicio';
  import { archivosDelPlan, camposAlcanceDelProyecto, contextoCoordinadorParaGuardar } from './modelo';
  import { accionSeguimiento, faltaParaPlanificar, operacionCoordinador, pedidoDictado, planCerrado, ultimaPreparacion } from './coordinadorVistaModelo';
  import type { Estado } from '../modelo';
  import SeguimientoCoordinador from './SeguimientoCoordinador.svelte';
  import EditorDecisiones from './EditorDecisiones.svelte';
  import { ajustarSkillsPorFase, aplicarDecisiones, validarDecisionesAprobadas, type Decisiones } from './decisionesModelo';

  let { alEstado, alEscuchar, alOcuparVoz, visible = true }: {
    alEstado: (estado: Estado, texto: string) => void;
    alEscuchar: (activo: boolean) => void;
    alOcuparVoz: (activo: boolean) => void;
    visible?: boolean;
  } = $props();

  const id = $props.id();
  const numero = new Intl.NumberFormat('es-CR');
  const preparacion = ultimaPreparacion();
  const ejecutar = operacionCoordinador();
  let vigente = true;
  let contenedor: HTMLElement;
  let campoPedido = $state<HTMLTextAreaElement>();
  let campoBuscar = $state<HTMLInputElement>();
  let lista = $state<HTMLElement>();

  let proyecto = $state(nav.proyecto || chats.activoProyectoId || '');
  let pedido = $state(''), pedidoPlan = $state('');
  let repo = $state(''), base = $state(''), pruebas = $state('');
  let camposArchivos = $state(camposAlcanceDelProyecto(''));
  let error = $state(''), errorPreparar = $state(''), errorAgentes = $state(''), aviso = $state('');
  let preparando = $state(false), accionEnCurso = $state(''), guardando = $state(false), vozOcupada = $state(false);
  let preparandoPedido = $state(false), eligiendo = $state(false), filtro = $state('');
  let avanzado = $state(false), verRoles = $state(false), editandoPlan = $state(false);
  let paso = $state<'pedido' | 'plan'>('pedido');
  let planEnFoco = $state('');
  let versionPlan = $state(0);
  let decisiones = $state<Decisiones>();
  let planificador = $state<ReturnType<typeof FasesPrevistas>>();
  let estadoPlan = $state<EstadoFasesPrevistas>(ESTADO_FASES_VACIO);
  let solicitudId = crypto.randomUUID();
  const planesSinArrancar = new Set<string>();
  let inventario: Awaited<ReturnType<typeof servicio.preparar>> | undefined;
  let roles = $state(crearConfigRolesPorDefecto());
  let cuentaCodex = $state(''), cuentaClaude = $state(''), cuentaAgy = $state('');
  let agentes = $state<typeof roles.implementador.agente[]>();
  let revisores = $state<import('$lib/util/rolesAgentes').AgenteRol[]>([]);

  const grupos = $derived(agruparTareas(tareasVisibles()));
  const vinculados = $derived(grupos.get(proyecto) ?? []);
  const activos = $derived(vinculados.filter(v => !planCerrado(v.objetivo))
    .sort((a, b) => b.objetivo.creado_en.localeCompare(a.objetivo.creado_en)));
  const activo = $derived(activos.find(v => v.id === planEnFoco) ?? activos[0]);
  const elegido = $derived(proyectos.lista.find(p => p.id === proyecto));
  const proyectoMotor = $derived(elegido?.trabajo_id ?? proyecto);
  const resumenPedido = $derived(pedidoPlan.length <= 100 && !pedidoPlan.includes('\n')
    ? pedidoPlan : `Pedido · ${numero.format(pedidoPlan.length)} caracteres`);
  const seguimiento = $derived(!!activo && !preparandoPedido && paso === 'pedido');
  const ocupado = $derived(estadoPlan.cargando || estadoPlan.creando || guardando || !!accionEnCurso);
  const motivo = $derived(error || (!seguimiento ? errorPreparar || errorAgentes : ''));
  const listaFiltrada = $derived(proyectos.lista.filter(p =>
    p.nombre.toLocaleLowerCase('es-CR').includes(filtro.trim().toLocaleLowerCase('es-CR'))));
  const faltaPedido = $derived(faltaParaPlanificar({
    proyecto: elegido?.id ?? '', pedido, cuenta: '', ocupado: preparando || ocupado || vozOcupada, guardado: false, contexto: { repo, base },
  }));
  const faltaPlan = $derived(faltaParaPlanificar({
    proyecto: elegido?.id ?? '', pedido, cuenta: '', ocupado: preparando || ocupado, guardado: false,
    contexto: { repo, base }, requisitoPlan: estadoPlan.faltaPlan,
  }));
  $effect(() => alEstado(motivo ? 'error' : ocupado || preparando ? 'pensando' : 'reposo',
    motivo || (ocupado || preparando ? 'Consultando el coordinador…' : 'Coordinador disponible')));

  async function cargarAgentes() {
    errorAgentes = '';
    try {
      const resultado = await detectarRoles();
      if (!vigente) return;
      agentes = resultado.agentes;
      revisores = resultado.revisores;
      if (!resultado.roles) return;
      roles = resultado.roles;
      cuentaCodex = resultado.cuentas.codex ?? '';
      cuentaClaude = resultado.cuentas.claude ?? '';
      cuentaAgy = resultado.cuentas.agy ?? '';
    } catch { if (vigente) errorAgentes = 'No se pudieron consultar los agentes.'; }
  }

  async function enfocarTitulo() {
    await tick();
    contenedor?.querySelector<HTMLElement>('h1')?.focus();
  }

  async function abrirProyectos() {
    if (ocupado || vozOcupada) return;
    eligiendo = true;
    filtro = '';
    await tick();
    (campoBuscar ?? lista?.querySelector<HTMLElement>('[data-fila]')
      ?? contenedor?.querySelector<HTMLElement>('[data-volver-proyectos]'))?.focus();
  }

  async function cerrarProyectos() {
    eligiendo = false;
    await tick();
    contenedor?.querySelector<HTMLElement>('[data-elegir-proyecto]')?.focus();
  }

  function cambiarProyecto(nuevo: string) {
    if (ocupado) return;
    if (nuevo === proyecto) { void cerrarProyectos(); return; }
    reiniciarPlan();
    pedidoPlan = '';
    proyecto = nuevo;
    preparandoPedido = !!pedido.trim();
    void cerrarProyectos();
    cargarContexto();
    void preparar();
  }

  function cargarContexto() {
    inventario = undefined;
    const c = obtenerContextoLocal(proyecto);
    repo = c.repo || elegido?.repo || '';
    base = c.base_commit || elegido?.base_commit || '';
    pruebas = c.test_command || '';
    camposArchivos = camposAlcanceDelProyecto(proyecto, camposArchivos);
    error = ''; aviso = '';
  }

  function contextoParaGuardar(actual: string, detectado?: typeof inventario) {
    return contextoCoordinadorParaGuardar(obtenerContextoLocal(actual), {
      repo, base_commit: base, test_command: pruebas,
    }, detectado);
  }

  async function preparar() {
    if (!proyecto) return;
    const vigentePreparar = preparacion.iniciar();
    const actual = proyecto;
    preparando = true;
    errorPreparar = '';
    try {
      const c = await servicio.preparar(actual, repo);
      if (!vigentePreparar()) return;
      inventario = c;
      const combinado = contextoParaGuardar(actual, c);
      repo = combinado.repo;
      base = combinado.base_commit;
      pruebas = combinado.test_command;
      guardarContextoLocal(actual, combinado);
    } catch (e) { if (vigentePreparar()) errorPreparar = e instanceof Error ? e.message : String(e); }
    finally { if (vigentePreparar()) preparando = false; }
  }

  function reiniciarPlan() {
    planificador?.reiniciar();
    estadoPlan = ESTADO_FASES_VACIO;
    decisiones = undefined;
    solicitudId = crypto.randomUUID();
    versionPlan++;
    paso = 'pedido';
    avanzado = false;
    verRoles = false;
    editandoPlan = false;
  }

  async function abrirPedido() {
    preparandoPedido = true;
    paso = 'pedido';
    error = ''; aviso = '';
    await tick();
    campoPedido?.focus();
  }

  function guardarContextoEditado() {
    if (!proyecto || preparando || ocupado) return;
    guardarContextoLocal(proyecto, contextoParaGuardar(proyecto));
    errorPreparar = '';
    if (paso === 'plan' && estadoPlan.tieneOriginal) {
      // Cualquier corrección del contexto debe volver a pasar por la planificación.
      planificador?.reiniciar();
      solicitudId = crypto.randomUUID();
    }
  }

  function revisarPlan() {
    if (faltaPedido.deshabilitado) return;
    if (pedidoPlan !== pedido) {
      reiniciarPlan();
      pedidoPlan = pedido;
    }
    paso = 'plan';
    editandoPlan = false;
    void enfocarTitulo();
  }

  function planificarConDecisiones(texto: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modelo?: string, stack?: CapaStack[]) {
    const detectado = inventario?.repo === repo.trim() ? inventario : undefined;
    const { archivosCodigo, archivosPruebas } = archivosDelPlan(camposArchivos);
    return servicio.planificarDecisiones(texto, {
      proyecto_id: proyectoMotor, repo: repo.trim(), base_commit: base.trim(), test_command: pruebas.trim(),
      archivos_codigo: archivosCodigo.length ? archivosCodigo : detectado?.archivos_codigo ?? [],
      archivos_pruebas: archivosPruebas.length ? archivosPruebas : detectado?.archivos_pruebas ?? [],
    }, agente, cuenta, confirmado, modelo, proyectoMotor, stack);
  }
  async function guardar(revision: RevisionFases, decisiones?: Decisiones) {
    guardando = true;
    error = ''; aviso = '';
    try {
      const p = proyectos.lista.find(p => p.id === proyecto);
      if (!p || !repo.trim() || !base.trim()) throw new Error('Prepará el proyecto antes de empezar.');
      if (!decisiones) throw new Error('Prepará y revisá las decisiones antes de empezar.');
      validarDecisionesAprobadas(decisiones, revision.fasesEditadas, roles.implementador.agente);
      const { autorizados } = archivosDelPlan(camposArchivos);
      const agente = roles.implementador.agente;
      const manifiesto = aplicarRolesAManifiesto({
        schema: 'orchestor.mission/v1',
        project: { id: p.trabajo_id ?? p.id, repo: repo.trim(), base_commit: base.trim(), test_command: decisiones.test_command.trim() || undefined },
        datos_proyecto: { decisiones: { ...decisiones, skills: decisiones.skills.filter(s => s.elegida) } },
        objective: revision.prompt.slice(0, 1200), authorized_files: autorizados,
        assignments: [{ id: 'principal', agent: agente, write_scope: autorizados }],
      }, roles);
      const plan: NuevoObjetivoInput = {
        solicitud_id: solicitudId, titulo: pedido.trim().slice(0, 200),
        cuenta_codex: cuentaCodex || undefined, cuenta_claude: cuentaClaude || undefined, cuenta_agy: cuentaAgy || undefined,
        politica: { permisos: 'medio', modo: 'autonomo_controlado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
        tareas: [{ id: 'principal', criterio: pedido.trim().slice(0, 600), depende_de: [], revision_manual: false,
          variantes: [{ agente, manifiesto }] }],
      };
      const objetivo = await crearObjetivoPorFases(revision.prompt, repo.trim(), plan, {
        ...revision, fasesEditadas: aplicarDecisiones(revision.fasesEditadas, decisiones),
      });
      planEnFoco = objetivo.id;
      agregarMensajeChat(p.id, { rol: 'asistente', texto: `Plan del coordinador: ${objetivo.titulo}.`, objetivoId: objetivo.id });
      registrarObjetivo(objetivo);
      planesSinArrancar.add(objetivo.id);
      try {
        registrarObjetivo(await servicioObjetivos.continuar(objetivo.id, true, true));
        planesSinArrancar.delete(objetivo.id);
        aviso = 'Plan enviado al coordinador.';
      } catch (e) { error = `El plan se guardó, pero no pudo empezar. ${e instanceof Error ? e.message : String(e)}`; }
      await cargarTareas(true);
      pedido = '';
      pedidoPlan = '';
      estadoPlan = ESTADO_FASES_VACIO;
      preparandoPedido = false;
      paso = 'pedido';
      solicitudId = crypto.randomUUID();
      void enfocarTitulo();
    } finally { guardando = false; }
  }

  function registrarObjetivo(objetivo: Awaited<ReturnType<typeof servicio.detener>>) {
    tareasUI.objetivos = [...tareasUI.objetivos.filter(o => o.id !== objetivo.id), objetivo];
  }

  function actuar(id: string, tarea?: string) {
    const objetivo = vinculados.find(v => v.id === id)?.objetivo;
    const fase = tarea ? objetivo?.tareas.find(t => t.id === tarea) : undefined;
    if (!objetivo || ocupado || (tarea && !fase)) return;
    const accion = accionSeguimiento(objetivo, fase);
    if (!accion) return;
    void ejecutar(async () => {
      accionEnCurso = accion;
      aviso = '';
      try {
        const estado = accion === 'detener' ? await servicio.detener(id)
          : !tarea && planesSinArrancar.has(id) ? await servicioObjetivos.continuar(id, true, true)
          : await servicio.continuar(id, true, tarea);
        registrarObjetivo(estado);
        if (accion === 'reanudar') planesSinArrancar.delete(id);
        await cargarTareas(true);
        aviso = accion === 'detener' ? 'Se solicitó detener el plan. Se conserva el trabajo realizado.' : 'Se solicitó continuar el plan.';
      } finally { accionEnCurso = ''; }
    }, mensaje => { if (vigente) error = mensaje; });
  }

  function refrescar() {
    error = ''; aviso = '';
    void cargarTareas(true);
  }

  // La app ya sondea si hay una ventana visible. Este sondeo cubre el asistente sin sesión.
  sondearVisible(cargarTareas, 5000, () => vinculados.length > 0 && !authFde.usuario, false);
  onMount(() => {
    void cargarAgentes();
    void cargarTareas();
    if (proyecto) {
      cargarContexto();
      void preparar();
    }
    return () => { vigente = false; preparacion.invalidar(); };
  });
</script>

<svelte:window onkeydown={evento => {
            if (evento.key === 'Escape' && visible && eligiendo && !evento.defaultPrevented) {
              evento.preventDefault();
              void cerrarProyectos();
            }
          }} />

{#snippet selectorProyecto()}
  <BotonPagina data-elegir-proyecto variante="discreto" tamano="fila" disabled={ocupado || vozOcupada}
    aria-expanded={eligiendo} aria-controls={id + '-proyectos'} onclick={abrirProyectos}>
    {seguimiento ? 'Cambiar proyecto' : elegido?.nombre ?? 'Elegir proyecto'}<IndicadorDespliegue abierto={eligiendo} />
  </BotonPagina>
{/snippet}

{#snippet contextoAvanzado()}
  <SeccionPagina titulo="Avanzado" plegable bind:abierta={avanzado}>
    <fieldset class="contexto-coordinar" disabled={ocupado || preparando} aria-label="Contexto y permisos del plan">
      <label>Repositorio<input bind:value={repo} onchange={guardarContextoEditado} /></label>
      <label>Base Git (SHA-1)<input bind:value={base} onchange={guardarContextoEditado} maxlength="40" /></label>
      <label>Comando de pruebas<input bind:value={pruebas} onchange={guardarContextoEditado} /></label>
      <label>Archivos de código autorizados, uno por línea<textarea bind:value={camposArchivos.codigo} onchange={guardarContextoEditado} rows="3"></textarea></label>
      <label>Archivos de pruebas autorizados, uno por línea<textarea bind:value={camposArchivos.pruebas} onchange={guardarContextoEditado} rows="3"></textarea></label>
      <BotonPagina variante="suave" tamano="fila" onclick={preparar} disabled={!proyecto}>Volver a preparar el proyecto</BotonPagina>
    </fieldset>
  </SeccionPagina>
{/snippet}

<div class="coordinar-pagina" bind:this={contenedor}>
  <PaginaQuimera etiqueta="Coordinar">
    {#snippet foco()}
      {#if eligiendo}
        <FocoPagina titulo="Elegí un proyecto" tamano="compacto" />
      {:else if seguimiento && activo}
        <SeguimientoCoordinador parte="foco" {proyecto} {vinculados} {activo} {ocupado} {accionEnCurso} {actuar} {refrescar} nuevo={abrirPedido} />
      {:else if paso === 'plan'}
        <FocoPagina titulo={estadoPlan.planListo && !editandoPlan ? 'Revisá el plan' : 'Prepará el plan'} tamano="compacto" />
      {:else}
        <FocoPagina titulo="¿Qué querés construir?" />
      {/if}
    {/snippet}

    <div class="coordinar-contenido">
      {#if eligiendo}
        <div id={id + '-proyectos'} class="selector-proyectos">
          <div class="herramientas-proyectos">
            {#if proyectos.lista.length > 6}
              <input class="buscar-proyecto" type="search" bind:this={campoBuscar} bind:value={filtro} placeholder="Buscar proyecto" aria-label="Buscar proyecto" onkeydown={evento => {
                if (evento.key !== 'ArrowDown') return;
                evento.preventDefault();
                lista?.querySelector<HTMLElement>('[data-fila]')?.focus();
              }} />
            {/if}
            <BotonPagina data-volver-proyectos variante="discreto" tamano="fila" onclick={cerrarProyectos}>Volver</BotonPagina>
          </div>
          {#if listaFiltrada.length}
            <nav aria-label="Proyectos disponibles" use:navegarFilas bind:this={lista}>
              {#each listaFiltrada as p (p.id)}
                {@const tareas = grupos.get(p.id) ?? []}
                {@const lados = ladosDeTareas(tareas)}
                {@const estado = estadoHazProyecto(tareas)}
                {@const elegido = proyecto === p.id}
                <FilaPagina nombre={p.nombre} estado={elegido ? 'Elegido' : estiloHaz(estado)?.etiqueta ?? 'Sin plan'}
                  tono={estado === 'curso' ? 'trabaja' : estado === 'necesita' || estado === 'error' ? 'atencion' : estado === 'terminado' ? 'listo' : 'pendiente'}
                  onclick={() => cambiarProyecto(p.id)}>
                  {#snippet marca()}
                    {#if lados}<FiguraProyecto {lados} tamano={42} />
                    {:else}<Icono nombre="nodo" tamano={30} />{/if}
                  {/snippet}
                </FilaPagina>
              {/each}
            </nav>
          {:else}
            <VacioPagina frase={filtro ? 'No se encontraron proyectos' : 'Todavía no hay proyectos disponibles'}>
              {#snippet accion()}
                <BotonPagina variante="suave" tamano="fila" onclick={() => {
                  if (filtro) { filtro = ''; campoBuscar?.focus(); }
                  else void cerrarProyectos();
                }}>{filtro ? 'Limpiar búsqueda' : 'Volver al pedido'}</BotonPagina>
              {/snippet}
            </VacioPagina>
          {/if}
        </div>
      {:else if seguimiento && activo}
        <div class="resumen-coordinar">{@render selectorProyecto()}</div>
        <SeguimientoCoordinador parte="detalle" {proyecto} {vinculados} {activo} {ocupado} {accionEnCurso} {actuar} {refrescar} nuevo={abrirPedido} />
        {@render contextoAvanzado()}
      {:else if paso === 'pedido'}
        {#if proyectos.cargado && !proyectos.lista.length}
          <p role="status">Todavía no hay proyectos disponibles.</p>
        {/if}
        <div class="pedido-coordinar">
          <textarea class="campo-pedido" aria-label="Pedido" aria-describedby={id + '-caracteres'} disabled={ocupado}
            bind:this={campoPedido} bind:value={pedido} rows="4" maxlength="2000"
            oninput={() => { preparandoPedido = true; error = ''; aviso = ''; }}
            placeholder="Contá qué querés hacer y cómo sabrías que quedó listo"></textarea>
          <div class="pedido-acciones">
            {@render selectorProyecto()}
            <div class="pedido-utiles">
              <p id={id + '-caracteres'} aria-label={numero.format(pedido.length) + ' de 2 000 caracteres'}>{numero.format(pedido.length)} / {numero.format(2000)}</p>
              {#if visible}
                <ControlDictado deshabilitado={ocupado} {alEscuchar} alOcupar={activo => {
                vozOcupada = activo;
                alOcuparVoz(activo);
              }}
                  alTexto={dictado => {
                    pedido = pedidoDictado(pedido, dictado);
                    preparandoPedido = true;
                    error = '';
                    campoPedido?.focus();
                  }} />
              {/if}
            </div>
          </div>
          {#if pedido.length > 2000}<p role="status">Acortá el pedido a 2 000 caracteres.</p>{/if}
          {#if preparando}
            <p class="solo-lectura" role="status">Preparando el proyecto…</p>
          {/if}
          <div class="acciones-coordinar">
            <BotonPagina disabled={faltaPedido.deshabilitado} onclick={revisarPlan}>
              {preparando ? 'Preparando el proyecto…' : faltaPedido.frase || 'Preparar el plan'}
            </BotonPagina>
            {#if activo && preparandoPedido}
              <BotonPagina variante="suave" disabled={vozOcupada} onclick={() => { preparandoPedido = false; error = ''; aviso = ''; void enfocarTitulo(); }}>Ver plan activo</BotonPagina>
            {/if}
          </div>
        </div>
        {#if proyecto}{@render contextoAvanzado()}{/if}
        {#if elegido && !activo}
          <SeguimientoCoordinador parte="detalle" {proyecto} {vinculados} {ocupado} {accionEnCurso} {actuar} {refrescar} nuevo={abrirPedido} />
        {/if}
      {:else}
        <div class="resumen-coordinar">
          <p>{resumenPedido}</p>
          <BotonPagina variante="discreto" tamano="fila" disabled={ocupado} onclick={abrirPedido}>Corregir pedido</BotonPagina>
          {@render selectorProyecto()}
          {#if estadoPlan.planListo && !editandoPlan}
            <BotonPagina variante="discreto" tamano="fila" disabled={ocupado}
              onclick={() => { editandoPlan = true; void enfocarTitulo(); }}>Ajustar planificación</BotonPagina>
          {/if}
        </div>
      {/if}

      {#if pedidoPlan && proyecto}
        <div class="plan-coordinar" hidden={paso !== 'plan' || eligiendo || seguimiento}>
          {#key versionPlan}
            <FasesPrevistas bind:this={planificador} prompt={pedidoPlan} {repo} agente={roles.implementador.agente}
              proveedoresPermitidos={agentes} proyectoPlan={proyectoMotor} concurrenciaMaximaFases={2}
              onCrear={guardar} {planificarConDecisiones} bind:decisiones accionesExternas
              vista={estadoPlan.planListo && !editandoPlan ? 'fases' : 'revision'}
              alCambiarEstado={estado => {
                const listo = estado.planListo && untrack(() => !estadoPlan.planListo && paso === 'plan');
                estadoPlan = estado;
                if (listo) { editandoPlan = false; void enfocarTitulo(); }
              }}
              alCambiarFases={(origen, destino, accion) => { if (decisiones) ajustarSkillsPorFase(decisiones, origen, destino, accion); }}>
              {#snippet editarDecisiones(actual, aviso, deshabilitado, fases)}
                {#key actual}
                  <EditorDecisiones bind:decisiones {aviso} {deshabilitado} {fases}
                    proyecto={{ id: proyectoMotor, nombre: elegido?.nombre ?? proyecto }} />
                {/key}
              {/snippet}
            </FasesPrevistas>
          {/key}
          <div class="acciones-coordinar">
            {#if estadoPlan.planListo}
              {#if editandoPlan}
                <BotonPagina disabled={ocupado} onclick={() => { editandoPlan = false; void enfocarTitulo(); }}>Ver fases</BotonPagina>
              {:else}
                <BotonPagina ocupado={estadoPlan.creando || guardando} textoOcupado="Creando el plan…"
                  disabled={!estadoPlan.puedeCrear || !repo.trim() || !base.trim()} onclick={() => planificador?.crear()}>Empezar</BotonPagina>
              {/if}
            {:else}
              <BotonPagina ocupado={estadoPlan.cargando} textoOcupado="Consultando al agente…"
                disabled={faltaPlan.deshabilitado || !estadoPlan.puedePlanificar} onclick={() => planificador?.planificar()}>
                {faltaPlan.frase || 'Planificar'}
              </BotonPagina>
            {/if}
          </div>
          <SeccionPagina titulo="Roles y cuentas de ejecución" plegable bind:abierta={verRoles}>
            <p>Continuar consume cuota y usa los permisos elegidos.</p>
            <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy
              deshabilitado={ocupado || !agentes?.length} opciones={agentes ?? []} {revisores} compacto />
          </SeccionPagina>
          {@render contextoAvanzado()}
        </div>
      {/if}

      {#if !eligiendo}
        {#if aviso}<p role="status">{aviso}</p>{/if}
        {#if error}<p role="alert">{error}</p>{/if}
        {#if errorPreparar && !seguimiento}
          <div class="acciones-coordinar">
            <p role="alert">{errorPreparar}</p>
            <BotonPagina variante="suave" tamano="fila" disabled={preparando || ocupado} onclick={preparar}>Reintentar preparación</BotonPagina>
          </div>
        {/if}
        {#if errorAgentes && !seguimiento}
          <div class="acciones-coordinar">
            <p role="alert">{errorAgentes}</p>
            <BotonPagina variante="suave" tamano="fila" disabled={ocupado} onclick={cargarAgentes}>Consultar agentes de nuevo</BotonPagina>
          </div>
        {/if}
      {/if}
    </div>
  </PaginaQuimera>
</div>

<style>
  .coordinar-pagina { display:flex; min-width:0; min-height:100%; background:var(--hoy-fondo); font:14px/1.45 var(--sans); }
  .coordinar-pagina :global(.pagina-quimera > .ancho > .foco),
  .coordinar-pagina :global(.pagina-quimera > .ancho > .contenido) { padding-inline:clamp(20px,5cqi,64px); }
  .coordinar-pagina :global(.pagina-quimera > .ancho > .foco) { padding-block:clamp(24px,6vh,64px) 0; }
  .coordinar-pagina :global(.pagina-quimera > .ancho > .contenido) { padding-block-start:22px; }
  .coordinar-pagina :global(.foco-pagina:not(.con-figura)) { min-height:0; padding:0; }
  .coordinar-pagina :global(h1:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:4px; }
  .coordinar-contenido { display:grid; gap:20px; min-width:0; max-width:790px; }
  .pedido-coordinar, .plan-coordinar, .selector-proyectos { display:grid; gap:14px; min-width:0; }
  .plan-coordinar[hidden] { display:none; }
  .plan-coordinar { gap:22px; }
  p { margin:0; color:var(--txt2); overflow-wrap:anywhere; }
  input, textarea { box-sizing:border-box; width:100%; min-width:0; padding:9px 12px; border:0; border-radius:10px; background:var(--hoy-suave); color:var(--txt); font:inherit; }
  textarea { resize:vertical; }
  .campo-pedido { padding:15px 18px; min-height:132px; font-size:18px; line-height:1.5; }
  input:focus-visible, textarea:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .pedido-acciones, .pedido-utiles, .resumen-coordinar, .acciones-coordinar { display:flex; align-items:center; flex-wrap:wrap; gap:8px 12px; min-width:0; }
  .pedido-acciones { justify-content:space-between; }
  .pedido-utiles { margin-inline-start:auto; font-variant-numeric:tabular-nums; font-size:13px; }
  .pedido-acciones :global([data-elegir-proyecto]), .resumen-coordinar :global(.boton-pagina) { text-align:start; justify-content:flex-start; max-width:100%; }
  .pedido-acciones :global([data-elegir-proyecto]) { margin-inline-start:-15px; color:var(--txt); }
  .resumen-coordinar p { white-space:pre-wrap; }
  .resumen-coordinar { gap:2px 8px; }
  .resumen-coordinar p { width:100%; }
  .resumen-coordinar :global(.boton-pagina:first-of-type) { margin-inline-start:-15px; }
  .pedido-utiles :global(.dictado .placa) { border:0; box-shadow:none; background:var(--hoy-fila); }
  .pedido-utiles :global(.dictado :is(p,button,small,.tiempo)) { font-size:13px; }
  .pedido-utiles :global(.dictado .texto-reducido) { white-space:normal; overflow-wrap:anywhere; }
  .solo-lectura { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
  .buscar-proyecto { max-width:24rem; }
  .herramientas-proyectos { display:flex; flex-wrap:wrap; align-items:center; gap:6px 12px; }
  nav { display:grid; gap:1px; padding-inline:12px; }
  .contexto-coordinar, .contexto-coordinar label { display:grid; gap:7px; min-width:0; }
  .contexto-coordinar { border:0; padding:0; margin:0; gap:12px; }
  .contexto-coordinar :global(.boton-pagina) { justify-self:start; }
  [role="alert"] { color:var(--hoy-rojo-texto); white-space:pre-wrap; }

  /* Las piezas compartidas conservan sus controles y reciben la presentación de Coordinar. */
  .plan-coordinar :global(:is(.fases-previstas, .tarjeta-rol, .fp-item)) {
    background:transparent;
    border:0;
    border-radius:0;
    overflow:visible;
    padding:0;
  }
  .plan-coordinar :global(.fases-previstas .fp-lista) { display:grid; gap:10px; }
  .plan-coordinar :global(.fp-item:not(:has(details[open])) .edicion-fase) { display:none; }
  .plan-coordinar :global(.fp-tit .categoria-semantica) {
    margin-inline-start:7px;
    padding:0;
    border:0;
    background:none;
    color:var(--txt2);
    font-size:13px;
    white-space:normal;
  }
  .plan-coordinar :global(.fases-previstas .fp-tit strong) { font-size:16px; }
  .plan-coordinar :global(.fases-previstas .fp-tit) { min-height:0; }
  .plan-coordinar :global(.fases-previstas .revision > h3) { font:700 23px var(--titulo); }
  .plan-coordinar :global(.fases-previstas > :is(.preparacion, .revision)) { gap:14px; }
  .plan-coordinar :global(:is(.fases-previstas, .selector-roles) :is(label, legend, small, .rol-lbl, .rol-error, .rol-ayuda, .control-vista, .rec-meta, .paso-meta, .pastilla-semantica)) {
    font-size: max(13px, 0.8125rem);
    overflow-wrap:anywhere;
  }
  .plan-coordinar :global(:is(.fases-previstas, .selector-roles) :is(input:not([type="checkbox"]), select, textarea)) {
    border:0;
    border-radius:8px;
    background:var(--hoy-suave);
    font-size:14px;
  }
  .plan-coordinar :global(.fases-previstas .control-vista) {
    background:var(--hoy-suave) !important;
    border:0;
    box-shadow:none;
    border-radius:17px;
    color:var(--txt);
    min-height:34px;
    white-space:normal;
    text-align:start;
  }
  .plan-coordinar :global(.fases-previstas .control-vista:hover:not(:disabled)) { background:var(--hoy-suave-hover) !important; }
  .plan-coordinar :global(:is(.rol-ayuda, .rol-lbl, .rol-error, .cuenta-fase, .rec-meta, .rec-siempre)) { font-size:13px; }
  .plan-coordinar :global(.fases-previstas .fp-error) { background:none; padding:0; color:var(--hoy-rojo-texto); }
  .coordinar-pagina :global(.boton-pagina) { white-space:normal; }
  @container (max-width:520px) {
    .plan-coordinar :global(.selector-roles .rol-controles) { grid-template-columns:minmax(0,1fr); }
  }
</style>
