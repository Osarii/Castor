<script lang="ts">
  import { onDestroy, tick, type Snippet } from 'svelte';
  import type { Decisiones } from '$lib/modulos/asistente/coordinador/decisionesModelo';
  import { invoke } from '@tauri-apps/api/core';
  import { plegable } from '$lib/ui/transicion';
  import { aparecer, relleno } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import {
    debeReiniciarPlan,
    editarEstructura,
    explicitarDependencias,
    lineas,
    puedeEditarEstructura,
    AREAS_FASE,
    type BorradorPlanFases,
    type ContextoPlanFases,
    type EstadoFasesPrevistas,
    type EtapaCargaPlan,
  } from './planFasesModelo';
  import PastillaAreaFase from './PastillaAreaFase.svelte';
  import InstalacionStack from './InstalacionStack.svelte';
  import { guardarAvance, leerAvance, olvidarAvance, type AvancePlan } from './avancePlanModelo';
  import RequisitosPlan from './RequisitosPlan.svelte';
  import { coberturaRequisitos, hayPlanEnCurso, listaParaPedido, mensajeAvancePlan, seguirPlanEnCurso, usaPlanPorPartes } from './requisitosPlanModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import CampoSugerencia from '$lib/ui/CampoSugerencia.svelte';
  import SelectorCuentaFase from './SelectorCuentaFase.svelte';
  import { cuentasElegibles, cuentasFasesParaEnvio, cuentasParaReparto, NOMBRE_PROVEEDOR, proveedorDeAgente, type CuentasPorProveedor } from './cuentasFaseModelo';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import {
    planificarFases,
    extraerRequisitosPlan,
    type RequisitoPlan,
    mejorarPromptFases,
    type RevisionFases,
    type FasePrevista,
    type AgentePlan,
    type CapaStack,
    type DatoFaltante,
    type TipoProyecto,
  } from '$lib/servicios/vistaFases';
  import RecomendacionesProyecto from './RecomendacionesProyecto.svelte';
  import { normalizarStackDelModelo } from './catalogoStack';
  import { combinarStackRevision, stackParaEnvio } from './recomendacionesProyectoModelo';
  import { DECIDE_QUIMERA, MAX_RESPUESTA_NEGOCIO, errorDatosNegocio, pedidoConDatosNegocio } from './datosNegocioModelo';

  let {
    prompt,
    repo = '',
    agente = 'codex',
    onCrear,
    concurrenciaMaximaFases = 1,
    repartirCuentas = false,
    cuentasFases = $bindable({}),
    proveedoresPermitidos,
    proyectoPlan,
    planificarConDecisiones,
    editarDecisiones,
    decisiones = $bindable(),
    alCambiarFases,
    accionesExternas = false,
    revisarAntesDePlanificar = false,
    alCambiarEstado,
    borradorPlan,
    alCambiarBorradorPlan,
    asegurarProyecto,
    esApp = false,
    tipoProyectoInicial,
    asegurarCarpeta,
    vista = 'todo',
  }: {
    prompt: string;
    repo?: string;
    /** Agente implementador: define de qué proveedor se listan las cuentas. */
    agente?: string;
    onCrear?: (opciones: RevisionFases, decisiones?: Decisiones) => Promise<void>;
    concurrenciaMaximaFases?: number;
    repartirCuentas?: boolean;
    /** Cuenta explícita por id de fase; ausente = automática. */
    cuentasFases?: Record<string, string>;
    proveedoresPermitidos?: readonly string[];
    proyectoPlan?: string;
    planificarConDecisiones?: (pedido: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modelo?: string, stack?: CapaStack[]) =>
      Promise<{ fases?: FasePrevista[]; decisiones?: Decisiones; aviso?: string; pregunta?: string }>;
    editarDecisiones?: Snippet<[Decisiones, string, boolean, FasePrevista[]]>;
    decisiones?: Decisiones;
    alCambiarFases?: (origen: string, destino: string, accion: 'unir' | 'partir') => void;
    /** Cuando es true, la ventana contenedora muestra los botones principales de planificar y crear. */
    accionesExternas?: boolean;
    revisarAntesDePlanificar?: boolean;
    alCambiarEstado?: (estado: EstadoFasesPrevistas) => void;
    borradorPlan?: BorradorPlanFases;
    alCambiarBorradorPlan?: (borrador: BorradorPlanFases) => void;
    asegurarProyecto?: () => Promise<{ id: string; nombre: string } | null>;
    esApp?: boolean;
    tipoProyectoInicial?: TipoProyecto;
    asegurarCarpeta?: () => Promise<string | null>;
    /** El asistente por pantallas muestra la revisión y las fases por separado, sin desmontarlas. */
    vista?: 'todo' | 'revision' | 'fases';
  } = $props();

  const proveedor = $derived(proveedorDeAgente(agente));
  let proveedorPlan = $state<AgentePlan>('codex');
  const directos = { ollama: 'Ollama (local)', deepseek: 'DeepSeek API', openrouter: 'OpenRouter API' };
  const esDirecto = $derived(Object.hasOwn(directos, proveedorPlan));
  const proveedorCuenta = $derived(proveedorDeAgente(proveedorPlan));
  let proveedorInicialAplicado = false;
  let ultimoAgenteProp: string | undefined;
  let ultimoProveedorPlanModelos: AgentePlan | undefined;
  let ultimoProveedorPlanCuenta: AgentePlan | undefined;
  let ultimoContextoPlan: ContextoPlanFases | undefined;
  $effect(() => {
    const agenteActual = agente;
    const proveedorActual = proveedor;
    if (!proveedorInicialAplicado) {
      proveedorInicialAplicado = true;
      ultimoAgenteProp = agenteActual;
      if (borradorPlan?.proveedorPlan) proveedorPlan = borradorPlan.proveedorPlan;
      else if (agenteActual === 'gemini' || agenteActual === 'personalizado') proveedorPlan = agenteActual;
      else if (proveedorActual) proveedorPlan = proveedorActual;
      if (borradorPlan) {
        cuentaPlanificacion = borradorPlan.cuentaPlanificacion;
        modeloPlan = borradorPlan.modeloPlan;
        original = borradorPlan.original;
        aceptado = borradorPlan.aceptado;
        confirmado = borradorPlan.confirmado;
        tipoProyecto = tipoProyectoInicial ?? borradorPlan.tipoProyecto;
        stackRecomendado = borradorPlan.stackEditado ? [...borradorPlan.stackEditado] : [];
        palabrasSkills = borradorPlan.palabrasSkills ? [...borradorPlan.palabrasSkills] : [];
        skillsMarcadas = borradorPlan.skillsMarcadas ? [...borradorPlan.skillsMarcadas] : [];
      } else if (tipoProyectoInicial) {
        tipoProyecto = tipoProyectoInicial;
      }
      recuperarAvance();
      void tick().then(() => {
        if (!desmontado && listaRequisitos && !planListo && hayPlanEnCurso(clavePlan(repo.trim(), textoPlan, requisitosVigentes))) {
          void detallar(false);
        }
      });
      return;
    }
    if (agenteActual === ultimoAgenteProp) return;
    ultimoAgenteProp = agenteActual;
    if (agenteActual === 'gemini' || agenteActual === 'personalizado') proveedorPlan = agenteActual;
    else if (proveedorActual) proveedorPlan = proveedorActual;
  });
  let todasCuentas = $state<Partial<CuentasPorProveedor>>({});
  let errorCuentas = $state('');
  let cargandoCuentas = $state(false);
  const elegiblesPlan = $derived(proveedorCuenta ? cuentasElegibles(proveedorCuenta, todasCuentas) : []);
  const opcionesPlan = $derived([
    ...Object.entries(NOMBRE_PROVEEDOR).filter(([id]) => !proveedoresPermitidos || proveedoresPermitidos.some(a => proveedorDeAgente(a) === id)),
    ...(agente === 'gemini' || proveedoresPermitidos?.includes('gemini') ? [['gemini', 'Gemini CLI']] : []),
    ...(agente === 'personalizado' || proveedoresPermitidos?.includes('personalizado') ? [['personalizado', 'Agente personalizado']] : []),
    ...Object.entries(directos),
  ]);
  let modelos = $state<string[]>([]);
  let modeloPlan = $state('');
  let errorModelos = $state('');
  let cargandoModelos = $state(false);

  async function cargarModelos(id: AgentePlan) {
    cargandoModelos = true; errorModelos = '';
    try {
      const lista = await invoke<string[]>('modelos_planificador_api', { agente: id });
      if (proveedorPlan === id) {
        modelos = lista;
        if (!modeloPlan && lista.length === 1) modeloPlan = lista[0];
        else if (modeloPlan && !lista.includes(modeloPlan)) modeloPlan = '';
      }
    } catch (e) {
      if (proveedorPlan === id) errorModelos = e instanceof Error ? e.message : String(e);
    } finally {
      if (proveedorPlan === id) cargandoModelos = false;
    }
  }

  $effect(() => {
    const id = proveedorPlan;
    const cambioProveedor = ultimoProveedorPlanModelos !== undefined && ultimoProveedorPlanModelos !== id;
    ultimoProveedorPlanModelos = id;
    modelos = [];
    if (cambioProveedor) modeloPlan = '';
    errorModelos = '';
    cargandoModelos = false;
    if (esDirecto) void cargarModelos(id);
  });
  $effect(() => {
    if (proveedorCuenta && todasCuentas[proveedorCuenta] && cuentaPlanificacion && !elegiblesPlan.some(c => c.id === cuentaPlanificacion)) {
      cuentaPlanificacion = '';
    }
    if (!proveedoresPermitidos || cuentaPlanificacion) return;
    const cuenta = elegiblesPlan.find(c => c.elegida && c.sesion_iniciada)
      ?? elegiblesPlan.find(c => c.sesion_iniciada)
      ?? elegiblesPlan.find(c => c.estado_sesion === 'no_comprobable');
    if (cuenta) cuentaPlanificacion = cuenta.id;
  });

  async function cargarCuentas(p: 'codex' | 'claude' | 'agy') {
    errorCuentas = '';
    cargandoCuentas = true;
    try {
      const lista = await crearServicioCuentasAgente(p).listar();
      todasCuentas = { ...todasCuentas, [p]: lista };
      // Una cuenta que ya no existe no se envía.
    } catch {
      todasCuentas = { ...todasCuentas, [p]: [] };
      errorCuentas = 'No se pudieron cargar las cuentas. Vuelve a abrir este panel para intentarlo de nuevo.';
    } finally {
      cargandoCuentas = false;
    }
  }
  $effect(() => { if (proveedor && !todasCuentas[proveedor]) void cargarCuentas(proveedor); });
  $effect(() => { if (proveedorCuenta && proveedorCuenta !== proveedor && !todasCuentas[proveedorCuenta]) void cargarCuentas(proveedorCuenta); });

  let cuentaPlanificacion = $state('');
  const cuentaConsulta = $derived(proveedorCuenta ? cuentaPlanificacion : 'predeterminada');
  let confirmado = $state(false);
  $effect(() => {
    const id = proveedorPlan;
    if (ultimoProveedorPlanCuenta === undefined) {
      ultimoProveedorPlanCuenta = id;
      return;
    }
    if (ultimoProveedorPlanCuenta === id) return;
    ultimoProveedorPlanCuenta = id;
    cuentaPlanificacion = '';
    confirmado = false;
  });
  let original = $state('');
  let aceptado = $state('');
  let planificado = $state('');
  let planificadoStack = $state('[]');
  let tipoProyecto = $state<TipoProyecto | undefined>(undefined);
  let stackRecomendado = $state<CapaStack[]>([]);
  let stackSugerido = $state<CapaStack[]>();
  let palabrasSkills = $state<string[]>([]);
  let datosFaltantes = $state<DatoFaltante[]>();
  let respuestasNegocio = $state<Record<string, string>>({});
  let skillsMarcadas = $state<string[]>([]);
  let redactandoSkill = $state(false);
  let recRef = $state<ReturnType<typeof RecomendacionesProyecto>>();
  let avisoDecisiones = $state('');
  let pregunta = $state('');
  // Crear la carpeta cambia `repo` a mitad de la consulta; ese cambio no debe borrar la autorización.
  let asegurandoCarpeta = false;
  $effect(() => {
    const actual: ContextoPlanFases = {
      prompt,
      repo,
      proveedor: proveedor ?? '',
      proveedorPlan,
      proyectoPlan: proyectoPlan?.trim() ?? '',
    };
    if (asegurandoCarpeta && ultimoContextoPlan) actual.repo = ultimoContextoPlan.repo;
    if (ultimoContextoPlan === undefined) {
      ultimoContextoPlan = actual;
      return;
    }
    const reiniciar = debeReiniciarPlan(ultimoContextoPlan, actual);
    ultimoContextoPlan = actual;
    if (!reiniciar) return;
    confirmado = false; original = ''; aceptado = ''; planificado = ''; planificadoStack = '[]'; fases = [];
    tipoProyecto = tipoProyectoInicial; stackRecomendado = []; palabrasSkills = []; skillsMarcadas = [];
    stackSugerido = undefined;
    datosFaltantes = undefined; respuestasNegocio = {};
    decisiones = undefined; avisoDecisiones = ''; pregunta = '';
    revisionRequisitos = undefined; avancePorPartes = undefined; requisitosRetirados = [];
  });
  $effect(() => {
    if (!proveedorInicialAplicado) return;
    alCambiarBorradorPlan?.({
      proveedorPlan,
      cuentaPlanificacion,
      modeloPlan,
      original,
      aceptado,
      confirmado,
      tipoProyecto,
      stackEditado: $state.snapshot(stackRecomendado),
      palabrasSkills: $state.snapshot(palabrasSkills),
      skillsMarcadas: $state.snapshot(skillsMarcadas),
    });
  });
  function recuperarAvance() {
    const avance = leerAvance(repo.trim(), original);
    if (!avance) return;
    ({ datosFaltantes, respuestasNegocio, pregunta, fases, planificado, planificadoStack, decisiones, avisoDecisiones, error,
      revisionRequisitos, avancePorPartes, requisitosRetirados = [] } = avance);
  }
  $effect(() => {
    if (!proveedorInicialAplicado) return;
    guardarAvance(repo.trim(), original, $state.snapshot({
      datosFaltantes, respuestasNegocio, pregunta, fases, planificado, planificadoStack, decisiones, avisoDecisiones, error,
      revisionRequisitos, avancePorPartes, requisitosRetirados,
    }));
  });
  let cargando = $state(false);
  let etapaCarga = $state<EtapaCargaPlan>(null);
  let agenteEnCurso = $state<AgentePlan>('codex');
  let error = $state<string | null>(null);
  let fases = $state<FasePrevista[]>([]);
  let creando = $state(false);
  let errorCrear = $state('');
  let revisionRequisitos = $state<AvancePlan['revisionRequisitos']>();
  let avancePorPartes = $state<AvancePlan['avancePorPartes']>();
  let requisitosRetirados = $state<string[]>([]);
  let tituloRequisitos = $state<HTMLDivElement>();
  let desmontado = false;
  onDestroy(() => { desmontado = true; });

  const preguntasPlan = $derived([
    ...(datosFaltantes ?? []),
    ...(pregunta ? [{ clave: 'pregunta_planificador', pregunta, obligatorio: true }] : []),
  ]);
  const faltaNegocio = $derived(errorDatosNegocio(preguntasPlan, respuestasNegocio));
  const textoBase = $derived((original ? aceptado : prompt).trim());
  const textoPlan = $derived(pedidoConDatosNegocio(textoBase, preguntasPlan, respuestasNegocio));
  const porPartes = $derived(!planificarConDecisiones && usaPlanPorPartes(textoPlan));
  const listaRequisitos = $derived(listaParaPedido(revisionRequisitos, textoPlan));
  const requisitosVigentes = $derived(listaRequisitos?.requisitos.filter(r => !requisitosRetirados.includes(r.id)) ?? []);
  $effect(() => {
    if (revisionRequisitos && !listaRequisitos) { revisionRequisitos = undefined; requisitosRetirados = []; }
    if (avancePorPartes && avancePorPartes.pedido !== textoPlan) avancePorPartes = undefined;
  });
  const cobertura = $derived(coberturaRequisitos(requisitosVigentes, fases));
  const ultimoAvance = $derived(avancePorPartes?.pedido === textoPlan ? mensajeAvancePlan(avancePorPartes.avance) : undefined);
  const etiquetaPlan = $derived(porPartes ? (listaRequisitos ? 'Armar fases' : 'Revisar requisitos') : undefined);
  const huellaStackActual = $derived(JSON.stringify(stackParaEnvio(stackRecomendado)));
  const planListo = $derived(
    !faltaNegocio && fases.length > 0 && textoPlan === planificado && huellaStackActual === planificadoStack,
  );
  const faltaPlan = $derived.by(() => {
    if (planListo) return '';
    if (!repo.trim() && !asegurarCarpeta) return 'Falta elegir la carpeta';
    if (!textoBase) return 'Falta describir qué debe hacer';
    if (faltaNegocio) return faltaNegocio;
    if (proveedorCuenta && !cuentaPlanificacion) return 'Falta elegir la cuenta';
    if (esDirecto && !modeloPlan) return 'Falta elegir el modelo';
    if (!confirmado) return 'Falta autorizar la planificación';
    if (listaRequisitos?.requisitos.some(r => !r.texto.trim())) return 'Completá el texto de cada requisito';
    return '';
  });
  const puedePlanificar = $derived(!cargando && !redactandoSkill && !creando && !faltaPlan);
  const puedeCrear = $derived(planListo && !cobertura.faltan.length && !creando && !cargando && !redactandoSkill && !cargandoCuentas);

  $effect(() => {
    alCambiarEstado?.({
      tieneOriginal: Boolean(original),
      planListo,
      cargando: cargando || redactandoSkill,
      etapaCarga: redactandoSkill ? 'redactando_skill' : etapaCarga,
      agentePlan: cargando ? agenteEnCurso : proveedorPlan,
      reintentando: false,
      creando,
      puedePlanificar,
      puedeCrear,
      faltaPlan,
      etiquetaPlan,
      mensajeAvance: cargando ? ultimoAvance : undefined,
    });
  });

  export async function planificar() {
    if (!puedePlanificar) return;
    if (revisarAntesDePlanificar && !datosFaltantes) {
      await detallar(true, Boolean(original));
      if (!datosFaltantes || !puedePlanificar || porPartes) return;
    }
    if (!original) {
      const base = prompt.trim();
      if (!base) return;
      original = base;
      aceptado = base;
    }
    return detallar(false);
  }

  export function crear() {
    return crearObjetivo();
  }

  export function reiniciar() {
    olvidarAvance(repo.trim(), original);
    revisionRequisitos = undefined; avancePorPartes = undefined; requisitosRetirados = [];
    confirmado = false;
    original = '';
    aceptado = '';
    planificado = '';
    planificadoStack = '[]';
    tipoProyecto = tipoProyectoInicial;
    stackRecomendado = [];
    stackSugerido = undefined;
    palabrasSkills = [];
    datosFaltantes = undefined;
    respuestasNegocio = {};
    skillsMarcadas = [];
    fases = [];
    decisiones = undefined;
    avisoDecisiones = '';
    pregunta = '';
    error = null;
    errorCrear = '';
  }

  export async function activarSkillsElegidas(proyectoId: string, ruta: string) {
    await recRef?.activarSkillsElegidas(proyectoId, ruta);
  }

  function entrar(nodo: HTMLElement) {
    if (document.activeElement?.matches(':focus-visible')) return;
    if (planificarConDecisiones) return aparecer(nodo, { vars: { y: 4, opacidad: 0 }, dur: .14 });
    return aparecer(nodo, movimientoReducido()
      ? { vars: { opacidad: 0 }, dur: .12, fundirReducido: true }
      : { vars: { y: 4, opacidad: 0 }, dur: .22 });
  }

  function plantearPregunta(texto: string) {
    const respuestaAnterior = respuestasNegocio.pregunta_planificador?.trim();
    if (pregunta && respuestaAnterior) {
      const clave = `decision_plan_${datosFaltantes?.length ?? 0}`;
      datosFaltantes = [...(datosFaltantes ?? []), { clave, pregunta, obligatorio: true }];
      respuestasNegocio = { ...respuestasNegocio, [clave]: respuestaAnterior };
    }
    pregunta = texto;
    respuestasNegocio = { ...respuestasNegocio, pregunta_planificador: '' };
  }

  function preguntarPorContenido(mensaje: string): boolean {
    const marca = mensaje.indexOf('CONTENIDO_SIN_DEFINIR:');
    if (marca < 0) return false;
    plantearPregunta(mensaje.slice(marca + 'CONTENIDO_SIN_DEFINIR:'.length).trim());
    planificado = '';
    return true;
  }

  function clavePlan(ruta: string, texto: string, requisitos: RequisitoPlan[]) {
    return JSON.stringify([ruta, texto, huellaStackActual, proveedorPlan, cuentaConsulta, modeloPlan, proyectoPlan, requisitos]);
  }

  async function detallar(mejorar: boolean, conservarRevision = false) {
    if (cargando || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan) || (!mejorar && (faltaNegocio || !textoBase))) return;
    const texto = mejorar ? prompt.trim() : textoPlan;
    let ruta = repo.trim();
    const agenteConsultado = proveedorPlan;
    const pedido = prompt;
    const proyectoConsultado = proyectoPlan;
    if (!texto || (!ruta && !asegurarCarpeta)) return;
    cargando = true;
    etapaCarga = mejorar ? 'revisando' : 'planificando';
    if (mejorar || !porPartes) avancePorPartes = undefined;
    agenteEnCurso = agenteConsultado;
    error = null;
    try {
      if (asegurarCarpeta) {
        asegurandoCarpeta = true;
        const rutaLista = await asegurarCarpeta();
        if (!rutaLista) return;
        ruta = rutaLista;
        ultimoContextoPlan = {
          prompt: pedido,
          repo: ruta,
          proveedor: proveedor ?? '',
          proveedorPlan: agenteConsultado,
          proyectoPlan: proyectoConsultado?.trim() ?? '',
        };
        asegurandoCarpeta = false;
      }
      const contextoConsultado: ContextoPlanFases = {
        prompt: pedido,
        repo: ruta,
        proveedor: proveedor ?? '',
        proveedorPlan: agenteConsultado,
        proyectoPlan: proyectoConsultado?.trim() ?? '',
      };
      const sigueVigente = () => !debeReiniciarPlan(contextoConsultado, {
        prompt,
        repo: repo.trim() || ruta,
        proveedor: proveedor ?? '',
        proveedorPlan,
        proyectoPlan: proyectoPlan?.trim() ?? '',
      });
      if (mejorar) {
        const propuesta = await mejorarPromptFases(texto, ruta, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, proyectoConsultado);
        if (sigueVigente()) {
          original = texto;
          if (!conservarRevision || !aceptado.trim()) aceptado = !planificarConDecisiones && usaPlanPorPartes(texto) ? texto : propuesta.prompt;
          tipoProyecto = tipoProyectoInicial ?? propuesta.tipo_proyecto;
          stackSugerido = normalizarStackDelModelo(propuesta.stack);
          stackRecomendado = combinarStackRevision(stackRecomendado, stackSugerido, { conservarRevision, esApp });
          palabrasSkills = propuesta.palabras_skills;
          datosFaltantes = propuesta.datos_faltantes ?? [];
          pregunta = '';
          respuestasNegocio = Object.fromEntries(datosFaltantes.map(({ clave }) => [clave, '']));
          planificado = '';
          planificadoStack = '[]';
          fases = [];
        }
      } else {
        const vigente = () => sigueVigente() && textoPlan === texto;
        const listaActual = listaParaPedido(revisionRequisitos, texto);
        if (porPartes && !listaActual) {
          avancePorPartes = { pedido: texto, avance: { etapa: 'extraccion' } };
          const lista = await extraerRequisitosPlan(texto, ruta, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, proyectoConsultado);
          if (vigente()) {
            revisionRequisitos = { pedido: texto, lista };
            avancePorPartes = undefined;
            requisitosRetirados = [];
            await tick();
            tituloRequisitos?.focus();
          }
          return;
        }
        const revisados = porPartes && listaActual ? $state.snapshot(requisitosVigentes) : undefined;
        if (revisados) avancePorPartes = { pedido: texto, avance: { etapa: 'esqueleto' } };
        const stackEnvio = stackParaEnvio(stackRecomendado);
        const huellaEnvio = JSON.stringify(stackEnvio);
        const pedirFases = (alAvanzar?: (avance: NonNullable<AvancePlan['avancePorPartes']>['avance']) => void) =>
          planificarFases(texto, ruta, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, proyectoConsultado,
            stackEnvio, revisados && alAvanzar ? { requisitos: revisados, alAvanzar } : undefined);
        const resultado = planificarConDecisiones
          ? await planificarConDecisiones(texto, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, stackEnvio)
          : { fases: revisados
              ? await seguirPlanEnCurso(clavePlan(ruta, texto, revisados), pedirFases, avance => {
                  if (!desmontado && vigente()) avancePorPartes = { pedido: texto, avance };
                })
              : await pedirFases() };
        if (vigente()) {
          avancePorPartes = undefined;
          if (revisados && listaActual) {
            revisionRequisitos = { pedido: texto, lista: { ...listaActual, requisitos: revisados } };
            requisitosRetirados = [];
          }
          if (resultado.pregunta) {
            plantearPregunta(resultado.pregunta);
          }
          decisiones = resultado.decisiones;
          avisoDecisiones = resultado.aviso ?? '';
          fases = explicitarDependencias(resultado.fases ?? []);
          planificado = resultado.pregunta ? '' : texto;
          planificadoStack = resultado.pregunta ? '[]' : huellaEnvio;
          if (desmontado && revisados) {
            const guardado = leerAvance(ruta, original);
            if (guardado?.avancePorPartes?.pedido === texto &&
              JSON.stringify(guardado.revisionRequisitos?.lista.requisitos.filter(r => !guardado.requisitosRetirados?.includes(r.id))) === JSON.stringify(revisados)) {
              guardarAvance(ruta, original, { ...guardado, revisionRequisitos: $state.snapshot(revisionRequisitos),
                fases: $state.snapshot(fases), planificado, planificadoStack, avancePorPartes: undefined, requisitosRetirados: [], error: null });
            }
          }
        }
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      if (preguntarPorContenido(error)) error = null;
    } finally {
      asegurandoCarpeta = false;
      cargando = false;
      etapaCarga = null;
    }
  }

  async function crearObjetivo() {
    if (!puedeCrear) return;
    errorCrear = '';
    const concurrencia = Number(concurrenciaMaximaFases);
    if (!onCrear || !Number.isInteger(concurrencia) || concurrencia < 1 || concurrencia > 4) {
      errorCrear = 'Configura una concurrencia entre 1 y 4.';
      return;
    }
    creando = true;
    try {
      if (repartirCuentas && proveedor && !todasCuentas[proveedor]) await cargarCuentas(proveedor);
      if (repartirCuentas && proveedor && errorCuentas) {
        errorCrear = errorCuentas;
        return;
      }
      const stackEnvio = stackParaEnvio(stackRecomendado);
      const opciones: RevisionFases = {
        prompt: planificado,
        pedidoOriginal: original || prompt,
        fasesEditadas: $state.snapshot(fases),
        ...(listaRequisitos ? { revisionRequisitos: {
          requisitos: $state.snapshot(listaRequisitos.requisitos), retirados: $state.snapshot(requisitosRetirados),
        } } : {}),
        concurrenciaMaximaFases: concurrencia,
        repartirCuentas,
        cuentasFases: cuentasFasesParaEnvio(cuentasFases, fases.filter(f => {
          const p = proveedorDeAgente(f.agente ?? agente);
          return p && cuentasElegibles(p, todasCuentas).some(c => c.id === cuentasFases[f.id]);
        }).map(f => f.id)),
        cuentasReparto: repartirCuentas ? cuentasParaReparto(todasCuentas) : undefined,
        ...(stackEnvio.length ? { stackElegido: stackEnvio } : {}),
        ...(tipoProyecto ? { tipoProyecto } : {}),
      };
      await onCrear?.(opciones, decisiones ? $state.snapshot(decisiones) : undefined);
    } catch (e) {
      errorCrear = e instanceof Error ? e.message : String(e);
      if (preguntarPorContenido(errorCrear)) errorCrear = '';
    } finally {
      creando = false;
    }
  }

  function editarLista(requisitos: RequisitoPlan[]) {
    if (listaRequisitos) revisionRequisitos = { pedido: textoPlan, lista: { ...listaRequisitos, requisitos } };
    if (planListo) { planificado = ''; fases = []; }
  }

  function volverAPlanificar() {
    planificado = '';
    fases = [];
    void detallar(false);
  }

  function cambiarEstructura(i: number, accion: 'unir' | 'partir') {
    const actual = fases[i].id;
    const destino = accion === 'partir' ? crypto.randomUUID() : fases[i + 1]?.id;
    const nuevas = editarEstructura(fases, i, accion, destino);
    if (destino && nuevas !== fases) {
      if (accion === 'unir') alCambiarFases?.(destino, actual, accion);
      else alCambiarFases?.(actual, destino, accion);
    }
    fases = nuevas;
  }
</script>

<div class="fases-previstas">
  <div class="preparacion" hidden={vista === 'fases'}>
    <div class="pedidos">
      <label>Agente para planificar
        <select bind:value={proveedorPlan} disabled={cargando || creando}>
          {#each opcionesPlan as [id, nombre] (id)}<option value={id}>{nombre}</option>{/each}
        </select>
      </label>
      {#if proveedorCuenta}<label>Cuenta para planificar
        <select bind:value={cuentaPlanificacion} disabled={cargando || creando || cargandoCuentas} onchange={() => (confirmado = false)}>
          <option value="">Elige una cuenta de {NOMBRE_PROVEEDOR[proveedorCuenta]}</option>
          {#each elegiblesPlan as cuenta (cuenta.id)}<option value={cuenta.id}>{cuenta.nombre}</option>{/each}
        </select>
      </label>
      {:else if esDirecto}
        <label>Modelo para planificar
          <select bind:value={modeloPlan} disabled={cargandoModelos || cargando || creando} onchange={() => (confirmado = false)}>
            <option value="">{cargandoModelos ? 'Consultando modelos…' : 'Selecciona un modelo'}</option>
            {#each modelos as modelo (modelo)}<option value={modelo}>{modelo}</option>{/each}
          </select>
        </label>
      {/if}
    </div>
    {#if errorModelos}<p role="alert" class="fp-error">{errorModelos} <button type="button" class="control-vista" onclick={() => cargarModelos(proveedorPlan)}>Reintentar</button></p>{/if}
    <label><input type="checkbox" bind:checked={confirmado} disabled={cargando || creando} /> Autorizo revisar el pedido y planificar con el agente seleccionado. {proveedorPlan === 'ollama' ? 'Se ejecuta localmente.' : 'Puede consumir cuota o generar costo.'}</label>
    {#if errorCuentas}<p class="fp-error" role="alert">{errorCuentas}</p>{/if}
    {#if error}<p class="fp-error" role="alert">{error}</p>{/if}
    {#if ultimoAvance && (!accionesExternas || !cargando)}
      <p class="fp-detalle" role="status">{cargando ? ultimoAvance : `Última etapa · ${ultimoAvance}`}</p>
    {/if}
    <InstalacionStack {repo} ocupado={cargando} reintentar={() => void detallar(false)} />
    {#if !original}
      {#if !repo.trim() && !asegurarCarpeta}<p class="fp-detalle">Indica la carpeta del repositorio para preparar el plan.</p>{/if}
      {#if accionesExternas}
        <div class="fp-cab">
          <button type="button" class="control-vista"
            disabled={cargando || (!repo.trim() && !asegurarCarpeta) || !prompt.trim() || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan)}
            onclick={() => void detallar(true)}>{cargando ? 'Revisando el pedido…' : 'Revisar pedido con IA'}</button>
        </div>
      {:else}
        <button type="button" class="control-vista primaria-vista" use:relleno
          disabled={cargando || (!repo.trim() && !asegurarCarpeta) || !prompt.trim() || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan)}
          onclick={() => void detallar(true)}>{cargando ? 'Revisando el pedido…' : 'Revisar pedido con IA'}</button>
      {/if}
    {:else}
      <div class="pedidos pedidos-comparacion" use:entrar>
        <label class="pedido-col">Pedido original<CampoSugerencia value={original} readonly pista={false} maxAlto="240px" /></label>
        <label class="pedido-col">Especificación para el plan<CampoSugerencia bind:value={aceptado} disabled={cargando || creando} pista={false} maxAlto="240px" /></label>
      </div>
      {#if preguntasPlan.length}
        <fieldset disabled={cargando || creando} aria-label="Datos del negocio">
          {#each preguntasPlan as dato (dato.clave)}
            <label>
              <span>{dato.pregunta}</span>
              <textarea bind:value={respuestasNegocio[dato.clave]} required maxlength={MAX_RESPUESTA_NEGOCIO} rows="2"></textarea>
            </label>
            <button type="button" class="control-vista" aria-pressed={respuestasNegocio[dato.clave] === DECIDE_QUIMERA}
              onclick={() => (respuestasNegocio[dato.clave] = DECIDE_QUIMERA)}>Que Quimera lo decida</button>
          {/each}
          {#if faltaNegocio}<p class="fp-detalle" role="status">{faltaNegocio}</p>{/if}
        </fieldset>
      {/if}
      <div class="fp-cab">
        <button type="button" class="control-vista" disabled={cargando || creando || aceptado === original} onclick={() => (aceptado = original)}>Usar el original</button>
        {#if !accionesExternas}
          <button type="button" class="control-vista"
            disabled={!puedePlanificar}
            onclick={() => void detallar(false)}>{cargando ? 'Planificando…' : (etiquetaPlan ?? 'Aceptar pedido y planificar')}</button>
        {/if}
      </div>
    {/if}

    {#if porPartes && listaRequisitos}
      <div class="revision-requisitos" tabindex="-1" bind:this={tituloRequisitos}>
        <RequisitosPlan lista={listaRequisitos} ocupado={cargando || creando} alCambiar={editarLista} />
      </div>
    {:else if porPartes && original}
      <p class="fp-detalle">Extraer la lista de requisitos usa una consulta, sin contar correcciones.</p>
    {/if}

    <RecomendacionesProyecto
      bind:this={recRef}
      prompt={textoPlan}
      {repo}
      agentePlan={proveedorPlan}
      {cuentaConsulta}
      {confirmado}
      {modeloPlan}
      {proyectoPlan}
      {tipoProyecto}
      bind:stack={stackRecomendado}
      {stackSugerido}
      mostrarStack={esApp || (revisarAntesDePlanificar && Boolean(original))}
      {palabrasSkills}
      bind:skillsMarcadas
      deshabilitado={cargando || creando}
      {asegurarProyecto}
      alCambiarRedactando={(valor) => (redactandoSkill = valor)}
    />
  </div>

  {#if planListo}
    <div class="revision" hidden={vista === 'revision'} use:entrar>
      {#if errorCrear}<p class="fp-error" role="alert">{errorCrear}</p>{/if}
      {#if decisiones && editarDecisiones}{@render editarDecisiones(decisiones, avisoDecisiones, creando || cargando, fases)}{/if}
      <h3>Fases previstas</h3>
      {#if listaRequisitos}
        <p class="fp-detalle" role="status">{cobertura.asignados} de {cobertura.total} requisitos asignados</p>
        {#if cobertura.faltan.length}
          <p class="fp-error" role="alert">Quedaron requisitos sin fase.</p>
          <ul>
            {#each cobertura.faltan as requisito (requisito.id)}
              <li>{requisito.id} · {requisito.texto}
                <button type="button" class="control-vista" onclick={() => (requisitosRetirados = [...requisitosRetirados, requisito.id])}>Retirar {requisito.id}</button>
              </li>
            {/each}
          </ul>
          <button type="button" class="control-vista" disabled={cargando || creando || !confirmado} onclick={volverAPlanificar}>Volver a planificar</button>
        {/if}
      {/if}
      {#if fases.length === 1}<p class="fp-detalle">{fases[0].motivo_fase_unica}</p>{/if}
      <ol class="fp-lista" aria-label="Fases previstas">
        {#each fases as fase, i (fase.id)}
          {@const ejecutor = proveedorDeAgente(fase.agente ?? agente)}
          <li class="fp-item">
            <details use:plegable>
              <summary class="fp-tit"><strong>{i + 1}. {fase.titulo}</strong><PastillaAreaFase area={fase.area} /></summary>
              {#if fase.requisitos?.length}
                <ul aria-label="Requisitos asignados a esta fase">
                  {#each requisitosVigentes.filter(r => fase.requisitos?.includes(r.id)) as requisito (requisito.id)}
                    <li>{requisito.id} · {requisito.texto}</li>
                  {/each}
                </ul>
              {/if}
              <fieldset disabled={creando || cargando}>
                <label>Título<input bind:value={fase.titulo} /></label>
                <label>Área<select bind:value={fase.area}>{#each Object.entries(AREAS_FASE) as [area, etiqueta] (area)}<option value={area}>{etiqueta}</option>{/each}</select></label>
                <label>Objetivo<input bind:value={fase.objetivo} /></label>
                <label>Detalle<textarea rows="2" bind:value={fase.detalle}></textarea></label>
                {#each [['pasos', 'Pasos'], ['archivos', 'Archivos previstos'], ['criterios', 'Criterios de aceptación'], ['pruebas', 'Pruebas'], ['endpoints', 'Rutas de la API (GET)'], ['depende_de', 'Dependencias (ID)']] as [campo, etiqueta] (campo)}
                  {@const clave = campo as 'pasos' | 'archivos' | 'criterios' | 'pruebas' | 'endpoints' | 'depende_de'}
                  <label>{etiqueta}<textarea rows="2" value={fase[clave]?.join('\n') ?? ''} onchange={(e) => (fase[clave] = lineas(e.currentTarget.value))}></textarea></label>
                {/each}
                <label>Ruta de captura<input value={fase.ruta_captura ?? ''} onchange={e => (fase.ruta_captura = e.currentTarget.value.trim() || undefined)} /></label>
                {#if !decisiones}<label>Comando de pruebas<input value={fase.comando_pruebas ?? ''} onchange={e => (fase.comando_pruebas = e.currentTarget.value.trim() || undefined)} /></label>{/if}
                <small>ID de fase: {fase.id}</small>
                <label>Implementador
                  <select value={fase.agente ?? ''} onchange={(e) => {
                    const elegido = e.currentTarget.value as FasePrevista['agente'] | '';
                    fase.agente = elegido || undefined;
                    delete cuentasFases[fase.id];
                    const p = proveedorDeAgente(elegido || agente);
                    if (p && !todasCuentas[p]) void cargarCuentas(p);
                  }}>
                    <option value="">Según roles de ejecución ({proveedor ? NOMBRE_PROVEEDOR[proveedor] : agente})</option>
                    <option value="codex">Codex</option>
                    <option value="claude">Claude Code</option>
                    <option value="antigravity">Gravity</option>
                  </select>
                </label>
                {#if ejecutor}
                  <SelectorCuentaFase fase={String(i + 1)} proveedor={NOMBRE_PROVEEDOR[ejecutor]}
                    cuentas={cuentasElegibles(ejecutor, todasCuentas)}
                    bind:cuenta={() => cuentasFases[fase.id] ?? '', (v) => { if (v) cuentasFases[fase.id] = v; else delete cuentasFases[fase.id]; }}
                    deshabilitado={cargandoCuentas} />
                {/if}
              </fieldset>
            </details>
            <p class="fp-detalle">{fase.objetivo || fase.detalle}</p>
            {#if fase.requisitos?.length}<p class="fp-detalle">Requisitos · {fase.requisitos.join(', ')}</p>{/if}
            <div class="edicion-fase" aria-label={'Editar orden de ' + fase.titulo}>
              <button type="button" class="control-vista" disabled={creando || !puedeEditarEstructura(fases, i, 'subir')} onclick={() => (fases = editarEstructura(fases, i, 'subir'))}>Subir</button>
              <button type="button" class="control-vista" disabled={creando || !puedeEditarEstructura(fases, i, 'bajar')} onclick={() => (fases = editarEstructura(fases, i, 'bajar'))}>Bajar</button>
              <button type="button" class="control-vista" disabled={creando || !puedeEditarEstructura(fases, i, 'unir')} onclick={() => cambiarEstructura(i, 'unir')}>Unir con la siguiente</button>
              <button type="button" class="control-vista" disabled={creando || !puedeEditarEstructura(fases, i, 'partir')} onclick={() => cambiarEstructura(i, 'partir')}>Partir</button>
              {#if listaRequisitos}<button type="button" class="control-vista" disabled={creando || !puedeEditarEstructura(fases, i, 'quitar')}
                onclick={() => (fases = editarEstructura(fases, i, 'quitar'))}>Quitar fase</button>{/if}
            </div>
          </li>
        {/each}
      </ol>
      <p class="fp-detalle">{accionesExternas ? 'Al crear se autoriza' : 'Empezar autoriza'} el primer intento de cada fase revisada y consume cuota según las cuentas de ejecución y los límites configurados.</p>
      {#if !accionesExternas}
        <button type="button" class="control-vista primaria-vista" use:relleno disabled={!puedeCrear} onclick={() => void crearObjetivo()}>
          <Icono nombre={creando ? 'girando' : 'nodo'} clase={creando ? 'gira' : ''} />
          {creando ? 'Guardando…' : 'Empezar'}
        </button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .revision-requisitos { min-inline-size: 0; overflow-wrap: anywhere; }
  .revision-requisitos:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 3px; }
  .fases-previstas, .preparacion, .revision, fieldset {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    min-width: 0;
  }
  .preparacion[hidden], .revision[hidden] { display: none; }
  .fases-previstas {
    padding: 12px;
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    background: var(--panel);
    max-width: 100%;
    box-sizing: border-box;
    overflow-x: clip;
    container-type: inline-size;
  }
  .pedidos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(215px, 100%), 1fr));
    gap: 10px;
    min-width: 0;
    align-items: start;
  }
  .pedidos > * { min-width: 0; }
  .pedidos-comparacion {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: stretch;
  }
  .pedido-col {
    display: grid;
    grid-template-rows: auto 1fr;
    align-content: start;
    align-items: start;
    min-width: 0;
  }
  label {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 4px;
    font-size: .8125rem;
    min-width: 0;
    align-content: start;
  }
  h3 { margin: 0; font-size: .875rem; }
  label:has(input[type="checkbox"]) {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  label:has(input[type="checkbox"]) input[type="checkbox"] {
    flex: none;
    margin-top: 2px;
  }
  textarea, select, input:not([type="checkbox"]) {
    width: 100%;
    min-width: 0;
    max-width: 100%;
    box-sizing: border-box;
    font: inherit;
    color: var(--txt);
    background: var(--campo);
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    padding: 6px 8px;
  }
  textarea { resize: vertical; overflow-wrap: anywhere; }
  .fp-cab, .edicion-fase { display: flex; gap: 6px; flex-wrap: wrap; min-width: 0; }
  .fp-error { margin: 0; padding: 8px; color: var(--rojo); background: var(--rojof); min-width: 0; overflow-wrap: anywhere; }
  .fp-lista { list-style: none; margin: 0; padding: 0; min-width: 0; }
  .fp-item { display: grid; grid-template-columns: minmax(0, 1fr); gap: 5px; padding: 6px 0; border-bottom: 1px solid var(--linea); min-width: 0; }
  .fp-tit { cursor: default; min-height: 30px; padding-block: 5px; font-size: .8125rem; overflow-wrap: anywhere; }
  .fp-detalle { margin: 0; font-size: .8125rem; color: var(--txt2); min-width: 0; overflow-wrap: anywhere; }
  fieldset { border: 0; margin: 0; padding: 6px 0; min-inline-size: 0; }
  small { min-width: 0; overflow-wrap: anywhere; }
  @container (max-width: 460px) {
    .pedidos-comparacion { grid-template-columns: minmax(0, 1fr); }
  }
  @media (max-width: 560px) {
    .pedidos-comparacion { grid-template-columns: minmax(0, 1fr); }
  }
</style>
