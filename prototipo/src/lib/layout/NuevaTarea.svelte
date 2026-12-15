<script lang="ts">
  import { untrack } from 'svelte';
  import { barridoCarga, caja, alternarMovimiento, pantalla, relleno, velo } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { irTarea } = usarNavegacion();

  import { leerAlcance } from '$lib/modulos/persistente/alcance';
  import Portal from '$lib/ui/Portal.svelte';
  import CampoSugerencia from '$lib/ui/CampoSugerencia.svelte';
  import {
    buscarSugerenciaHistorial,
    leerHistorialPedidos,
    registrarPedidoHistorial,
  } from '$lib/ui/campoSugerenciaModelo';
  import SelectorPermisos from '$lib/modulos/permisos/SelectorPermisos.svelte';
  import { leerModoPredeterminado } from '$lib/modulos/permisos/servicio';
  import { proyectos, chats, agregarMensajeChat, cargarTareas, tareasUI } from '$lib/estado';
  import { normalizarErrorServidor } from '$lib/estado/servidor';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { guardarContextoLocal, obtenerContextoLocal } from '$lib/estado/chats.svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { homeDir } from '@tauri-apps/api/path';
  import { apps } from '$lib/servicios/apps';
  import { detectarRoles } from '$lib/modulos/persistente/detectarRoles';
  import { NOMBRE_AGENTE } from '$lib/util/rolesAgentes';
  import SelectorRoles from '$lib/modulos/persistente/SelectorRoles.svelte';
  import FasesPrevistas from '$lib/modulos/persistente/FasesPrevistas.svelte';
  import {
    BORRADOR_PLAN_VACIO,
    ESTADO_FASES_VACIO,
    type BorradorPlanFases,
    type EstadoFasesPrevistas,
  } from '$lib/modulos/persistente/planFasesModelo';
  import {
    aplicarDatosInicialesSobreBorrador,
    claveBorradorNuevaTarea,
    datosListosParaPlan,
    guardarBorradorNuevoProyecto,
    leerBorradorNuevoProyecto,
    limpiarBorradorNuevoProyecto,
    PASOS_NUEVA_TAREA,
    pasoVisibleNuevaTarea,
    pieNuevaTarea,
    textoCargaPlanificacion,
    type EstadoCarpeta,
    type EstadoDeteccion,
    type PasoNuevaTarea,
  } from './nuevaTareaModelo';
  import { crearObjetivoPorFases, type RevisionFases } from '$lib/servicios/vistaFases';
  import { servicioInstalacion } from '$lib/modulos/skills/instalacionServicio';
  import { crearProyectoPropio } from '$lib/estado/proyectos.svelte';
  import { dependenciasProyecto } from '$lib/servicios/dependencias';
  import DatosNuevaApp from '$lib/modulos/apps/DatosNuevaApp.svelte';
  import {
    pedidoApp,
    resolverCarpetaLibre,
    rutaVisibleApp,
    tipoAppATipoProyecto,
    type TipoApp,
  } from '$lib/modulos/apps/nuevaAppModelo';
  import type { Proyecto } from '$lib/tipos';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import {
    aplicarRolesAManifiesto,
    crearConfigRolesPorDefecto,
    validarConfigRolesMision,
    type AgenteRol,
    type ConfigRolesMision,
  } from '$lib/util/rolesAgentes';

  let { abierto, proyectoInicial = '', tituloInicial = '', repoInicial = '', criterioInicial = '', appEscritorio = false, tipoAppInicial = 'auto', nuevoProyecto = false, alCerrar, origenMovimiento }: {
    abierto: boolean; proyectoInicial?: string; tituloInicial?: string; repoInicial?: string; criterioInicial?: string;
    appEscritorio?: boolean; tipoAppInicial?: TipoApp; nuevoProyecto?: boolean; alCerrar: () => void; origenMovimiento?: { x: number; y: number };
  } = $props();
  const efectoHoja = {
    ...caja, vars: { escala: .96, y: 12, opacidad: 0 }, dur: .26, durSalida: .18, durReducida: .07,
    curva: 'power4.out' as const, pivote: () => origenMovimiento,
  };
  const crearProyecto = $derived(appEscritorio || nuevoProyecto);
  const claveBorrador = $derived(claveBorradorNuevaTarea(appEscritorio));
  let proyectoCreado = $state.raw<Proyecto>();
  let proyectoCreadoId = $state<string>();
  let solicitudApp: string | undefined;
  let proyectoId = $state('');
  let titulo = $state('');
  let permisos = $state(leerModoPredeterminado());
  let roles = $state<ConfigRolesMision>(crearConfigRolesPorDefecto());
  let deteccion = $state<EstadoDeteccion>('cargando');
  let agentes = $state<ConfigRolesMision['implementador']['agente'][]>([]);
  let revisores = $state<import('$lib/util/rolesAgentes').AgenteRol[]>([]);
  let borradorRecuperado = $state(false);
  let borradorPlan = $state<BorradorPlanFases>({ ...BORRADOR_PLAN_VACIO });
  let borradorListo = $state(false);
  let estabaAbierto = false;
  let rolesDesdeBorrador = false;
  let cuentasDesdeBorrador = false;
  let ultimoProyectoId = '';

  function cargarAgentes() {
    deteccion = 'cargando';
    return detectarRoles().then(resultado => {
      agentes = resultado.agentes;
      revisores = resultado.revisores;
      if (!resultado.roles) { deteccion = 'vacia'; return; }
      const revisoresDisponibles: readonly AgenteRol[] = [...resultado.agentes, ...resultado.revisores];
      const rolesRestauradosValidos =
        rolesDesdeBorrador &&
        resultado.agentes.includes(roles.implementador.agente) &&
        revisoresDisponibles.includes(roles.supervisor.agente) &&
        revisoresDisponibles.includes(roles.auditor.agente);
      if (!rolesRestauradosValidos) roles = resultado.roles;
      if (!cuentasDesdeBorrador || !cuentaCodex) cuentaCodex = resultado.cuentas.codex ?? '';
      if (!cuentasDesdeBorrador || !cuentaClaude) cuentaClaude = resultado.cuentas.claude ?? '';
      if (!cuentasDesdeBorrador || !cuentaAgy) cuentaAgy = resultado.cuentas.agy ?? '';
      deteccion = 'lista';
    }).catch(() => { deteccion = 'error'; });
  }
  $effect(() => { if (abierto) void cargarAgentes(); });
  let cuentaCodex = $state('');
  let cuentaClaude = $state('');
  let cuentaAgy = $state('');
  let criterio = $state('');
  let historialPedidos = $state<string[]>([]);
  let sugerenciaPedidoVisible = $state(false);
  const sugerenciaPedido = $derived(
    crearProyecto ? buscarSugerenciaHistorial(criterio, historialPedidos) : undefined,
  );
  let repo = $state('');
  let tipoApp = $state<TipoApp>('auto');
  let permitirDependencias = $state(true);
  let homeUsuario = $state('');
  let carpetaPersonalizada = $state(false);
  let carpetaAutoLista = $state('');
  const pedido = $derived(appEscritorio ? pedidoApp(titulo.trim(), criterio, tipoApp) : criterio.trim() || titulo.trim());
  const tipoProyectoApp = $derived(appEscritorio ? tipoAppATipoProyecto(tipoApp) : undefined);
  const rutaVisible = $derived(rutaVisibleApp(carpetaPersonalizada ? repo : carpetaAutoLista, homeUsuario, titulo, carpetaPersonalizada));
  let base = $state('');
  let archivos = $state('');
  let pruebas = $state('');
  let comando = $state('');
  let error = $state('');
  const proyectoParaPlan = $derived(crearProyecto ? proyectoCreado : proyectos.lista.find(p => p.id === proyectoId));
  const repoDelProyecto = $derived.by(() => { const p = proyectos.lista.find((x) => x.id === proyectoId); return !!(p?.repo || (p && chats.contextos[p.id]?.repo)); });
  let ocupado = $state(false);
  let estadoPlan = $state<EstadoFasesPrevistas>(ESTADO_FASES_VACIO);
  let fasesRef = $state<ReturnType<typeof FasesPrevistas>>();
  let segundosCarga = $state(0);
  const reducido = $derived(movimientoReducido());
  const cargandoPlan = $derived(Boolean(estadoPlan.cargando && estadoPlan.etapaCarga));
  const cargaPlan = $derived(
    estadoPlan.cargando && estadoPlan.etapaCarga
      ? textoCargaPlanificacion({
          etapa: estadoPlan.etapaCarga,
          agente: estadoPlan.agentePlan,
          reintentando: estadoPlan.reintentando,
          segundos: segundosCarga,
        })
      : null,
  );

  let estadoCarpeta = $state<EstadoCarpeta>('');
  let preparando = $state(false);
  const estaOcupado = $derived(ocupado || preparando || estadoPlan.cargando || estadoPlan.creando);
  const datosEstado = $derived({
    crearProyecto,
    carpetaAutomatica: appEscritorio,
    proyectoId,
    titulo,
    repo,
    criterio,
    estadoCarpeta,
    deteccion,
    faltaPlan: estadoPlan.faltaPlan,
    planListo: estadoPlan.planListo,
    planificando: estadoPlan.cargando,
    creando: ocupado || estadoPlan.creando,
    puedePlanificar: estadoPlan.puedePlanificar,
    puedeCrear: estadoPlan.puedeCrear && !ocupado,
  });
  const mostrarPlan = $derived(datosListosParaPlan(datosEstado));
  let pasoSolicitado = $state<PasoNuevaTarea>(1);
  const paso = $derived(pasoVisibleNuevaTarea(pasoSolicitado, datosEstado));
  const pie = $derived(pieNuevaTarea(paso, datosEstado));

  // La revisión queda montada (oculta) para no perder su resultado al cambiar de pantalla.
  let planMontado = $state(false);
  $effect(() => {
    if (!abierto) planMontado = false;
    else if (mostrarPlan && (paso > 1 || borradorPlan.original)) planMontado = true;
  });
  // Lo que recibe la revisión se congela en Datos: deshacer un cambio no la reinicia.
  let entradaPlan = $state.raw<{ pedido: string; repo: string; proyecto?: string }>({ pedido: '', repo: '' });
  $effect.pre(() => {
    if (planMontado && paso === 1) return;
    entradaPlan = { pedido, repo, proyecto: proyectoParaPlan?.trabajo_id ?? proyectoParaPlan?.id };
  });

  $effect(() => {
    if (!abierto || !planMontado) estadoPlan = ESTADO_FASES_VACIO;
  });

  let planListoPrevio = false;
  $effect(() => {
    const listo = estadoPlan.planListo;
    if (listo && !planListoPrevio && untrack(() => pasoSolicitado) === 2) pasoSolicitado = 3;
    planListoPrevio = listo;
  });

  $effect(() => {
    if (!abierto || !estadoPlan.cargando || !estadoPlan.etapaCarga) {
      segundosCarga = 0;
      return;
    }
    const inicio = Date.now();
    segundosCarga = 0;
    const intervalo = setInterval(() => {
      segundosCarga = Math.floor((Date.now() - inicio) / 1000);
    }, 500);
    return () => clearInterval(intervalo);
  });

  function datosBorradorActual() {
    return {
      proyectoCreadoId: proyectoCreado?.id ?? proyectoCreadoId,
      titulo,
      repo,
      criterio,
      permisos,
      base,
      archivos,
      pruebas,
      comando,
      ...(appEscritorio ? { permitirDependencias } : {}),
      roles: $state.snapshot(roles),
      cuentaCodex,
      cuentaClaude,
      cuentaAgy,
      proveedorPlan: borradorPlan.proveedorPlan,
      cuentaPlanificacion: borradorPlan.cuentaPlanificacion,
      modeloPlan: borradorPlan.modeloPlan,
      pedidoOriginal: borradorPlan.original,
      especificacion: borradorPlan.aceptado,
      autorizado: borradorPlan.confirmado,
      tipoProyecto: borradorPlan.tipoProyecto,
      stackEditado: borradorPlan.stackEditado,
      palabrasSkills: borradorPlan.palabrasSkills,
      skillsMarcadas: borradorPlan.skillsMarcadas,
    };
  }

  function cerrar() {
    if (estaOcupado) return;
    if (borradorListo) guardarBorradorNuevoProyecto(datosBorradorActual(), undefined, claveBorrador);
    alCerrar();
  }

  function empezarDeCero() {
    if (estaOcupado) return;
    limpiarBorradorNuevoProyecto(undefined, claveBorrador);
    proyectoCreado = undefined;
    proyectoCreadoId = undefined;
    borradorRecuperado = false;
    rolesDesdeBorrador = false;
    cuentasDesdeBorrador = false;
    titulo = '';
    criterio = '';
    repo = crearProyecto ? repoInicial : '';
    tipoApp = tipoAppInicial;
    permitirDependencias = true;
    carpetaPersonalizada = Boolean(repoInicial.trim());
    carpetaAutoLista = '';
    base = '';
    archivos = '';
    pruebas = '';
    comando = '';
    permisos = leerModoPredeterminado();
    cuentaCodex = '';
    cuentaClaude = '';
    cuentaAgy = '';
    borradorPlan = { ...BORRADOR_PLAN_VACIO };
    estadoPlan = ESTADO_FASES_VACIO;
    pasoSolicitado = 1;
    planMontado = false;
    error = '';
    fasesRef?.reiniciar();
    if (!crearProyecto) {
      const p = proyectos.lista.find((item) => item.id === proyectoId);
      if (p) {
        const contexto = chats.contextos[p.id];
        repo = p.repo || contexto?.repo || '';
        base = p.base_commit || contexto?.base_commit || 'HEAD';
        comando = contexto?.test_command || '';
      }
    }
    void cargarAgentes();
  }

  function evitarEnvioConEnter(evento: KeyboardEvent) {
    if (evento.key === 'Enter' && evento.target instanceof HTMLInputElement && evento.target.type !== 'checkbox') {
      evento.preventDefault();
    }
  }

  function accionPrincipal() {
    if (pie.deshabilitado) return;
    if (paso === 1) pasoSolicitado = 2;
    else if (paso === 3) void fasesRef?.crear();
    else if (estadoPlan.planListo) pasoSolicitado = 3;
    else void fasesRef?.planificar();
  }

  function volver() {
    if (!estaOcupado && paso > 1) pasoSolicitado = (paso - 1) as PasoNuevaTarea;
  }
  $effect(() => {
    const ruta = repo.trim();
    estadoCarpeta = '';
    if (!abierto || !ruta) return;
    const t = setTimeout(() => {
      servicioObjetivos.estadoCarpeta(ruta).then((r) => { if (repo.trim() === ruta) estadoCarpeta = r.estado; }).catch(() => {});
    }, 300);
    return () => clearTimeout(t);
  });

  /** Con permiso del usuario: crea el repositorio Git y un primer commit con lo que ya hay. */
  async function prepararCarpeta() {
    preparando = true; error = '';
    try { await servicioObjetivos.prepararCarpeta(repo.trim()); estadoCarpeta = 'repositorio'; }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { preparando = false; }
  }

  /** Crea o prepara automáticamente la carpeta y Git para Nueva app. */
  async function asegurarCarpetaApp(): Promise<string | null> {
    if (!appEscritorio) return repo.trim() || null;
    preparando = true;
    error = '';
    try {
      if (carpetaPersonalizada) {
        const ruta = repo.trim();
        if (!ruta) {
          error = 'Elige una carpeta con «Cambiar».';
          return null;
        }
        const actual = await servicioObjetivos.estadoCarpeta(ruta);
        estadoCarpeta = actual.estado;
        if (actual.estado === 'repositorio') return ruta;
        if (actual.estado === 'no_existe') {
          error = 'La carpeta elegida no existe. Elige otra con «Cambiar».';
          return null;
        }
        await servicioObjetivos.prepararCarpeta(ruta);
        estadoCarpeta = 'repositorio';
        return ruta;
      }
      if (carpetaAutoLista && repo.trim() === carpetaAutoLista && estadoCarpeta === 'repositorio') {
        return carpetaAutoLista;
      }
      const home = homeUsuario || await homeDir();
      homeUsuario = home;
      const destino = await resolverCarpetaLibre(home, titulo, async (ruta) => (await servicioObjetivos.estadoCarpeta(ruta)).estado);
      const creada = await apps<{ destino?: string }>('carpeta_nueva', { destino });
      const rutaFinal = creada?.destino?.trim() || destino;
      await servicioObjetivos.prepararCarpeta(rutaFinal);
      repo = rutaFinal;
      carpetaAutoLista = rutaFinal;
      estadoCarpeta = 'repositorio';
      return rutaFinal;
    } catch (e) {
      error = normalizarErrorServidor(e).mensaje;
      return null;
    } finally {
      preparando = false;
    }
  }

  /** Abre el explorador del sistema para elegir la carpeta del repositorio. */
  async function elegirCarpeta() {
    try {
      const elegida = await open({ directory: true, multiple: false, title: 'Carpeta del repositorio', defaultPath: repo.trim() || undefined });
      if (typeof elegida === 'string') {
        repo = elegida;
        if (appEscritorio) {
          carpetaPersonalizada = true;
          carpetaAutoLista = '';
        }
      }
    } catch (e) { error = `No se pudo abrir el explorador de archivos: ${e instanceof Error ? e.message : String(e)}`; }
  }

  $effect(() => {
    if (!abierto) {
      estabaAbierto = false;
      borradorListo = false;
      sugerenciaPedidoVisible = false;
      return;
    }
    if (estabaAbierto) return;
    estabaAbierto = true;
    borradorListo = false;
    pasoSolicitado = 1;
    tipoApp = tipoAppInicial;
    permitirDependencias = true;
    carpetaAutoLista = '';
    if (appEscritorio && !homeUsuario) {
      void homeDir().then((dir) => { homeUsuario = dir; }).catch(() => {});
    }
    historialPedidos = leerHistorialPedidos();
    const guardado = leerBorradorNuevoProyecto(undefined, claveBorrador);
    if (guardado) {
      const aplicado = aplicarDatosInicialesSobreBorrador(guardado, { tituloInicial, repoInicial, criterioInicial });
      titulo = aplicado.titulo;
      proyectoCreadoId = aplicado.proyectoCreadoId;
      proyectoCreado = proyectos.lista.find(p => p.id === proyectoCreadoId);
      repo = aplicado.repo;
      carpetaPersonalizada = Boolean(aplicado.repo.trim());
      criterio = aplicado.criterio;
      permisos = aplicado.permisos;
      base = aplicado.base;
      archivos = aplicado.archivos;
      pruebas = aplicado.pruebas;
      comando = aplicado.comando;
      permitirDependencias = aplicado.permitirDependencias ?? true;
      cuentaCodex = aplicado.cuentaCodex;
      cuentaClaude = aplicado.cuentaClaude;
      cuentaAgy = aplicado.cuentaAgy;
      if (aplicado.roles) roles = aplicado.roles;
      rolesDesdeBorrador = Boolean(aplicado.roles);
      cuentasDesdeBorrador = Boolean(aplicado.cuentaCodex || aplicado.cuentaClaude || aplicado.cuentaAgy);
      borradorPlan = {
        proveedorPlan: aplicado.proveedorPlan,
        cuentaPlanificacion: aplicado.cuentaPlanificacion,
        modeloPlan: aplicado.modeloPlan,
        original: aplicado.pedidoOriginal,
        aceptado: aplicado.especificacion,
        confirmado: aplicado.autorizado,
        tipoProyecto: aplicado.tipoProyecto,
        stackEditado: aplicado.stackEditado,
        palabrasSkills: aplicado.palabrasSkills,
        skillsMarcadas: aplicado.skillsMarcadas,
      };
      borradorRecuperado = true;
      if (!crearProyecto) {
        proyectoId = proyectoInicial || proyectos.lista[0]?.id || '';
        ultimoProyectoId = proyectoId;
      }
    } else {
      proyectoCreadoId = undefined;
      proyectoCreado = undefined;
      borradorRecuperado = false;
      rolesDesdeBorrador = false;
      cuentasDesdeBorrador = false;
      borradorPlan = { ...BORRADOR_PLAN_VACIO };
      permisos = leerModoPredeterminado();
      if (crearProyecto) {
        repo = repoInicial;
        carpetaPersonalizada = Boolean(repoInicial.trim());
      } else {
        proyectoId = proyectoInicial || proyectos.lista[0]?.id || '';
        ultimoProyectoId = '';
      }
      if (tituloInicial || criterioInicial) { titulo = tituloInicial; criterio = criterioInicial; }
    }
    borradorListo = true;
  });

  $effect(() => {
    if (!abierto || !borradorListo) return;
    const instantanea = datosBorradorActual();
    const clave = claveBorrador;
    const temporizador = setTimeout(() => {
      guardarBorradorNuevoProyecto(instantanea, undefined, clave);
    }, 400);
    return () => clearTimeout(temporizador);
  });

  $effect(() => {
    if (!abierto) return;
    const clave = claveBorrador;
    const alSalir = () => {
      if (borradorListo) guardarBorradorNuevoProyecto(datosBorradorActual(), undefined, clave);
    };
    window.addEventListener('pagehide', alSalir);
    window.addEventListener('beforeunload', alSalir);
    return () => {
      window.removeEventListener('pagehide', alSalir);
      window.removeEventListener('beforeunload', alSalir);
    };
  });

  $effect(() => {
    const p = proyectos.lista.find((item) => item.id === proyectoId);
    if (!p) return;
    if (borradorRecuperado && proyectoId === ultimoProyectoId) return;
    ultimoProyectoId = proyectoId;
    const contexto = chats.contextos[p.id];
    repo = p.repo || contexto?.repo || '';
    base = p.base_commit || contexto?.base_commit || 'HEAD';
    archivos = '';
    pruebas = '';
    comando = contexto?.test_command || '';
  });

  async function asegurarProyectoParaBiblioteca(): Promise<{ id: string; nombre: string } | null> {
    const existente = crearProyecto ? undefined : proyectos.lista.find((p) => p.id === proyectoId);
    if (existente) return { id: existente.trabajo_id ?? existente.id, nombre: existente.nombre };
    if (!crearProyecto) return null;
    const nombre = titulo.trim();
    if (appEscritorio && estadoCarpeta !== 'repositorio') {
      const lista = await asegurarCarpetaApp();
      if (!lista) return null;
    }
    const ruta = repo.trim();
    const partida = base.trim() || 'HEAD';
    if (!nombre || !ruta) {
      error = 'Escribe el nombre y elige la carpeta antes de instalar o guardar una skill.';
      return null;
    }
    const carpeta = await servicioObjetivos.estadoCarpeta(ruta);
    estadoCarpeta = carpeta.estado;
    if (carpeta.estado !== 'repositorio') {
      error = carpeta.estado === 'no_existe'
        ? 'La carpeta no existe. Elige otra con «Elegir…».'
        : 'Prepara la carpeta como repositorio Git antes de instalar o guardar una skill.';
      return null;
    }
    const nuevo = await guardarProyectoDelBorrador(nombre, ruta, partida);
    return { id: nuevo.trabajo_id ?? nuevo.id, nombre: nuevo.nombre };
  }

  async function guardarProyectoDelBorrador(nombre: string, ruta: string, partida: string): Promise<Proyecto> {
    const proyecto = await crearProyectoPropio({ nombre, repo: ruta, base_commit: partida }, false, undefined, proyectoCreadoId);
    proyectoCreado = proyecto;
    proyectoCreadoId = proyecto.id;
    if (appEscritorio) guardarContextoLocal(proyecto.id, { ...obtenerContextoLocal(proyecto.id), app: true });
    guardarBorradorNuevoProyecto(datosBorradorActual(), undefined, claveBorrador);
    return proyecto;
  }

  async function crear(revision: RevisionFases) {
    const nombre = titulo.trim();
    let proyecto = crearProyecto ? proyectoCreado : proyectos.lista.find((p) => p.id === proyectoId);
    const ruta = repo.trim();
    const partida = base.trim() || 'HEAD';
    const alcance = leerAlcance(archivos);
    const aceptacion = pruebas.split('\n').map((x) => x.trim()).filter(Boolean);
    if ((!proyecto && !crearProyecto) || !nombre) { error = 'Escribe qué debe resolver la tarea.'; return; }
    if (crearProyecto && !criterio.trim()) { error = 'Describe qué debe hacer el proyecto.'; return; }
    if (!ruta) { error = 'Indica la carpeta del repositorio de este proyecto. Se guarda y no se vuelve a pedir.'; return; }
    if (estadoCarpeta === 'sin_git' || estadoCarpeta === 'vacia') { error = 'La carpeta todavía no usa Git. Pulsa «Preparar carpeta» para que Quimera la deje lista.'; return; }
    if (estadoCarpeta === 'no_existe') { error = 'La carpeta no existe. Elige otra con «Elegir…».'; return; }
    if (!alcance.length) { error = 'Indica al menos una carpeta o archivo que el agente pueda modificar.'; return; }
    if (aceptacion.some((x) => alcance.includes(x))) { error = 'Los archivos de pruebas no pueden estar en el alcance de escritura.'; return; }
    const valRoles = validarConfigRolesMision(roles);
    if (!valRoles.ok) { error = valRoles.error ?? 'Configuración de roles inválida.'; return; }
    ocupado = true;
    error = '';
    try {
      if (crearProyecto) {
        const carpeta = await servicioObjetivos.estadoCarpeta(ruta);
        estadoCarpeta = carpeta.estado;
        if (carpeta.estado !== 'repositorio') {
          error = carpeta.estado === 'no_existe' ? 'La carpeta no existe. Elige otra con «Elegir…».'
            : 'Prepara la carpeta como repositorio Git antes de crear el proyecto.';
          return;
        }
        proyecto = await guardarProyectoDelBorrador(nombre, ruta, partida);
      }
      if (!proyecto) return;
      const idProyecto = proyecto.id;
      const idMotorProyecto = proyecto.trabajo_id ?? proyecto.id;
      const cambiosSkills = fasesRef?.cambiosSkillsLocalesParaActivar() ?? [];
      if (cambiosSkills.length > 0) {
        await servicioInstalacion().consultarSkillsLocales(idMotorProyecto, ruta, cambiosSkills);
      }
      if (appEscritorio) await dependenciasProyecto.nuevaApp(ruta, permitirDependencias);
      tareasUI.creando = { proyectoId: idProyecto, titulo: nombre };
      const manifiesto = aplicarRolesAManifiesto({
        schema: 'orchestor.mission/v1', name: nombre,
        project: { id: proyecto.trabajo_id ?? proyecto.id, repo: ruta, base_commit: partida, test_command: comando.trim() || undefined },
        objective: revision.prompt.slice(0, 1200), authorized_files: alcance,
        assignments: [{ id: 'principal', agent: roles.implementador.agente, write_scope: alcance }],
        budget: { max_provider_invocations: 3, max_repairs: 0 },
      }, roles);
      const objetivo = await crearObjetivoPorFases(revision.prompt, ruta, {
        permisos_confirmados: permisos === 'completo',
        solicitud_id: (solicitudApp ??= crypto.randomUUID()), titulo: nombre,
        ...(cuentaCodex ? { cuenta_codex: cuentaCodex } : {}),
        ...(cuentaClaude ? { cuenta_claude: cuentaClaude } : {}),
        ...(cuentaAgy ? { cuenta_agy: cuentaAgy } : {}),
        politica: { permisos, modo: permisos === 'estricto' ? 'supervisado' : 'autonomo_controlado', intentos_por_agente: 10, intentos_totales: 10, sustituciones: 0, estancamiento: 3 },
        tareas: [{ id: 'principal', criterio: revision.prompt.slice(0, 600), depende_de: [], revision_manual: false, archivos_aceptacion: aceptacion,
          variantes: [{ agente: roles.implementador.agente, manifiesto }],
        }],
      }, revision);
      if (!crearProyecto && !repoDelProyecto) guardarContextoLocal(idProyecto, { ...obtenerContextoLocal(idProyecto), repo: ruta });
      let mensaje = `Tarea «${nombre}» creada con ${objetivo.tareas.length} fases.`;
      try { await servicioObjetivos.continuar(objetivo.id, true, true); }
      catch (e) { mensaje += ` Quedó en pausa. ${normalizarErrorServidor(e).mensaje}`; }
      agregarMensajeChat(idProyecto, { rol: 'sistema', texto: mensaje, objetivoId: objetivo.id });
      await cargarTareas(true);
      if (!tareasUI.objetivos.some((o) => o.id === objetivo.id)) {
        tareasUI.objetivos = [objetivo, ...tareasUI.objetivos];
      }
      irTarea(idProyecto, objetivo.id, 'fases');
      if (crearProyecto && criterio.trim()) {
        historialPedidos = registrarPedidoHistorial(criterio);
      }
      limpiarBorradorNuevoProyecto(undefined, claveBorrador);
      borradorRecuperado = false;
      borradorListo = false;
      rolesDesdeBorrador = false;
      cuentasDesdeBorrador = false;
      borradorPlan = { ...BORRADOR_PLAN_VACIO };
      solicitudApp = undefined;
      proyectoCreado = undefined;
      proyectoCreadoId = undefined;
      carpetaPersonalizada = false;
      carpetaAutoLista = '';
      tipoApp = tipoAppInicial;
      permitirDependencias = true;
      titulo = ''; criterio = ''; repo = ''; base = ''; archivos = ''; pruebas = ''; comando = '';
      alCerrar();
    } catch (e) { error = normalizarErrorServidor(e).mensaje; }
    finally { ocupado = false; tareasUI.creando = null; }
  }
</script>

{#if abierto}
<Portal>
  <div class="velo"><button class="fondo" transition:alternarMovimiento|global={{ ...velo, dur: .16, durReducida: .06 }} aria-label="Cerrar nueva tarea" onclick={cerrar}></button>
    <div role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="nueva-tarea-titulo" class="dialogo vista-escritorio" transition:alternarMovimiento|global={efectoHoja} use:focoDialogo={cerrar}>
      <header class="cabecera">
        <div class="cabecera-fila">
          <h2 id="nueva-tarea-titulo">{appEscritorio ? 'Nueva app' : nuevoProyecto ? 'Nuevo proyecto' : 'Nueva tarea'}</h2>
          <button type="button" class="control-vista icono-vista" aria-label="Cerrar" onclick={cerrar} disabled={estaOcupado}>×</button>
        </div>
        <ol class="pasos" aria-label="Pasos">
          {#each PASOS_NUEVA_TAREA as item (item.numero)}
            <li class="paso" class:activo={paso === item.numero} class:listo={paso > item.numero} aria-current={paso === item.numero ? 'step' : undefined}>
              <span class="paso-num">{item.numero}</span>
              <span>{item.etiqueta}</span>
            </li>
          {/each}
        </ol>
      </header>
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Evita el envío implícito desde los campos del asistente) -->
      <form class="cuerpo" onsubmit={(evento) => evento.preventDefault()} onkeydown={evitarEnvioConEnter}>
        <div class="pantalla" hidden={paso !== 1} use:pantalla={{ numero: 1, visible: paso }}>
          {#if borradorRecuperado}
            <div class="aviso-borrador" role="status">
              <span>Se recuperó lo que habías escrito</span>
              <button type="button" class="control-vista" onclick={empezarDeCero} disabled={estaOcupado}>Empezar de cero</button>
            </div>
          {/if}
          {#if appEscritorio}
            <DatosNuevaApp
              bind:titulo
              bind:criterio
              bind:tipo={tipoApp}
              {sugerenciaPedido}
              bind:sugerenciaPedidoVisible
              {rutaVisible}
              deshabilitado={estaOcupado}
              bloquearNombre={!!proyectoCreado}
              bloquearCarpeta={!!proyectoCreado}
              alCambiarCarpeta={elegirCarpeta}
            />
          {:else}
            {#if !crearProyecto}<label>Proyecto<select bind:value={proyectoId} required disabled={estaOcupado}>{#each proyectos.lista as p}<option value={p.id}>{p.nombre}</option>{/each}</select></label>{/if}
            <label>{nuevoProyecto ? 'Nombre del proyecto' : 'Nombre de la tarea'}<input name="titulo" bind:value={titulo} maxlength="200" required autocomplete="off" placeholder="Nombre" disabled={estaOcupado || !!proyectoCreado} /></label>
            {#if crearProyecto || !repoDelProyecto}<label>Carpeta del repositorio<span class="carpeta"><input bind:value={repo} autocomplete="off" disabled={estaOcupado || !!proyectoCreado} /><button type="button" class="control-vista" onclick={elegirCarpeta} disabled={estaOcupado || !!proyectoCreado}>Elegir…</button></span><small class="ayuda">{crearProyecto ? 'Este repositorio se guarda con el proyecto.' : 'Este proyecto todavía no tiene carpeta. Se guarda para las próximas tareas.'}</small></label>{/if}
            {#if estadoCarpeta === 'sin_git' || estadoCarpeta === 'vacia'}<div class="aviso" role="status"><p>{#if estadoCarpeta === 'vacia'}Esta carpeta no tiene archivos. Si la preparas, Quimera crea un README.md y el primer commit para que los agentes tengan desde dónde partir.{:else}Esta carpeta todavía no usa Git. Quimera lo necesita para que cada agente trabaje en una copia aparte y para revisar y deshacer sus cambios. Si la preparas, se crea el repositorio y un primer commit con lo que ya tiene; tus archivos no cambian.{/if}</p><button type="button" use:relleno class="control-vista primaria-vista" onclick={prepararCarpeta} disabled={estaOcupado}>{preparando ? 'Preparando…' : 'Preparar carpeta'}</button></div>
            {:else if estadoCarpeta === 'no_existe'}<p class="ayuda">Esa carpeta no existe.</p>{/if}
            {#if crearProyecto}
              <label>¿Qué debe hacer el proyecto?<CampoSugerencia
                id="nuevo-proyecto-pedido"
                bind:value={criterio}
                sugerencia={sugerenciaPedido}
                required
                disabled={estaOcupado}
                maxAlto="220px"
                aria-describedby={sugerenciaPedidoVisible ? 'nuevo-proyecto-pedido-pista' : undefined}
                alCambiarVisible={(visible) => (sugerenciaPedidoVisible = visible)}
              />{#if sugerenciaPedidoVisible}<small id="nuevo-proyecto-pedido-pista" class="ayuda">Tab acepta · Esc descarta</small>{/if}</label>
            {:else if criterioInicial}{@render campoCriterio()}{/if}
            <SelectorPermisos valor={permisos} deshabilitado={estaOcupado} alCambiar={valor => { permisos = valor; }} />
          {/if}
          {#snippet campoCriterio()}
            <label>Criterio de aceptación<CampoSugerencia bind:value={criterio} placeholder="Si lo dejas vacío, se usa el nombre de la tarea" disabled={estaOcupado} pista={false} maxAlto="220px" /></label>
          {/snippet}
          <details use:plegable><summary>Opciones avanzadas</summary>
            <div class="avanzado">
              <p class="ayuda">Quimera usa el último commit y el alcance del proyecto si dejas esos campos vacíos.</p>
              {#if appEscritorio}
                <label class="permiso-dependencias"><input type="checkbox" bind:checked={permitirDependencias} disabled={estaOcupado} /> Quimera puede instalar las dependencias que necesite esta app</label>
                <SelectorPermisos valor={permisos} deshabilitado={estaOcupado} alCambiar={valor => { permisos = valor; }} />
              {/if}
              <SelectorRoles bind:roles bind:cuentaCodex bind:cuentaClaude bind:cuentaAgy deshabilitado={estaOcupado || deteccion !== 'lista'} opciones={agentes} {revisores} compacto />
              {#if !criterioInicial && !crearProyecto}{@render campoCriterio()}{/if}
              <label>Partir de (rama o commit)<input bind:value={base} autocomplete="off" placeholder="HEAD" disabled={estaOcupado} /></label>
              <label>Archivos que puede modificar<textarea bind:value={archivos} rows="3" placeholder="Vacío: todo el proyecto. Para restringir: src/**, un patrón por línea" disabled={estaOcupado}></textarea></label>
              <label>Archivos de prueba<textarea bind:value={pruebas} rows="2" placeholder="Opcional, uno por línea" disabled={estaOcupado}></textarea></label>
              <label>Comando de pruebas<input bind:value={comando} autocomplete="off" placeholder="{comando ? 'Detectado automáticamente' : 'No se detectó; escribe el comando'}" disabled={estaOcupado} /></label>
              {#if !comando.trim()}<p class="ayuda" role="status">Este proyecto no tiene un comando de pruebas detectado. Escribe uno para ejecutar pruebas; si lo dejas vacío, el auditor verá que no se ejecutaron.</p>{/if}
            </div>
          </details>
          {#if deteccion === 'cargando'}<p role="status" class="ayuda">Detectando agentes…</p>
          {:else if deteccion === 'lista'}
            <p class="ayuda">{NOMBRE_AGENTE[roles.implementador.agente]} implementa · {NOMBRE_AGENTE[roles.supervisor.agente]} supervisa</p>
            {#if roles.auditor.agente === roles.implementador.agente}<p class="ayuda">Auditoría con el mismo proveedor (sesión aislada)</p>{/if}
          {:else}
            <p role="status" class="ayuda">{deteccion === 'vacia' ? 'Inicia sesión en un agente para continuar.' : 'No se pudieron consultar los agentes.'} <button type="button" class="control-vista" onclick={cargarAgentes}>Reintentar</button></p>
          {/if}
        </div>
        {#if planMontado}
          <div class="pantalla" hidden={paso === 1} use:pantalla={{ numero: paso === 1 ? 2 : paso, visible: paso }}>
            <FasesPrevistas bind:this={fasesRef} prompt={entradaPlan.pedido} repo={entradaPlan.repo} agente={roles.implementador.agente}
              proveedoresPermitidos={agentes} proyectoPlan={entradaPlan.proyecto} vista={paso === 3 ? 'fases' : 'revision'}
              concurrenciaMaximaFases={2} onCrear={crear} accionesExternas revisarAntesDePlanificar={crearProyecto}
              esApp={appEscritorio} tipoProyectoInicial={tipoProyectoApp}
              asegurarCarpeta={appEscritorio ? asegurarCarpetaApp : undefined}
              {borradorPlan} alCambiarBorradorPlan={(siguiente) => (borradorPlan = siguiente)}
              asegurarProyecto={asegurarProyectoParaBiblioteca}
              alCambiarEstado={(estado) => (estadoPlan = estado)} />
          </div>
        {/if}
        {#if error}<p role="alert" class="error">{error}</p>{/if}
        {#if proyectoCreado && error}<p class="ayuda">El proyecto «{proyectoCreado.nombre}» quedó guardado. Puedes reintentar la creación de la tarea aquí.</p>{/if}
      </form>
      {#if cargaPlan}
        <section class="carga-plan" aria-label="Progreso de planificación">
          <div class="carga-plan-texto">
            <span class="carga-plan-mensaje" aria-live="polite">{cargaPlan.mensaje}</span>
            <span class="carga-plan-tiempo tiempo">{cargaPlan.tiempo}</span>
          </div>
          <div class="carga-plan-barra" role="progressbar" aria-label={cargaPlan.etiquetaBarra}>
            <span class="carga-plan-indicador" class:estatica={reducido} use:barridoCarga={{ activo: cargandoPlan && !reducido, segundos: 1.5, recorrido: 330 }}></span>
          </div>
        </section>
      {/if}
      <footer class="pie">
        <p class="pie-estado" role="status">{pie.falta}</p>
        <div class="pie-acciones">
          {#if paso > 1}<button type="button" class="control-vista" onclick={volver} disabled={estaOcupado}>Atrás</button>{/if}
          <button type="button" class="control-vista" onclick={cerrar} disabled={estaOcupado}>Cancelar</button>
          <button type="button" use:relleno class="control-vista primaria-vista" onclick={accionPrincipal} disabled={pie.deshabilitado}>{pie.etiqueta}</button>
        </div>
      </footer>
    </div>
  </div>
</Portal>
{/if}

<style>
  label.permiso-dependencias { display: flex; align-items: center; gap: 6px; }
  .permiso-dependencias input { width: auto; }
  .velo { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: var(--s4); }
  .fondo { background: var(--velo-escritorio); position: absolute; inset: 0; width: 100%; height: 100%; cursor: default; }
  .dialogo {
    position: relative;
    display: flex;
    flex-direction: column;
    width: min(640px, 100%);
    max-height: min(88vh, 760px);
    overflow: hidden;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-dialogo);
    box-shadow: var(--shadow-raised);
  }
  .cabecera {
    flex: none;
    display: grid;
    gap: 10px;
    padding: 16px 20px 12px;
    border-bottom: 1px solid var(--linea);
    background: var(--panel);
  }
  .cabecera-fila { display: flex; align-items: center; justify-content: space-between; gap: var(--s3); }
  h2 { margin: 0; font-size: var(--f-dialogo); font-weight: 700; }
  .pasos {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
  }
  .paso { display: inline-flex; align-items: center; gap: 6px; }
  .paso-num {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    display: inline-grid;
    place-items: center;
    font-size: var(--f-etiqueta);
    font-weight: 600;
    border: 1px solid var(--linea2);
    color: var(--txt3);
  }
  .paso.activo { color: var(--txt); font-weight: 600; }
  .paso.activo .paso-num { background: var(--pri); border-color: var(--pri); color: var(--sobre-pri); }
  .paso.listo { color: var(--txt2); }
  .paso.listo .paso-num { background: var(--okf); border-color: var(--ok); color: var(--ok); }
  .cuerpo {
    flex: 1;
    min-height: 0;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 16px 20px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 14px;
    align-content: start;
    grid-auto-rows: max-content;
  }
  .cuerpo > * { min-width: 0; }
  .pantalla { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; }
  .pantalla > :global(*) { min-width: 0; }
  .pantalla[hidden] { display: none; }
  .aviso-borrador {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    border: 1px solid var(--linea);
    border-radius: var(--r-control);
    background: var(--campo);
    font-size: var(--f-sec);
    color: var(--txt2);
    min-width: 0;
  }
  .aviso-borrador span { min-width: 0; overflow-wrap: anywhere; }
  .aviso-borrador .control-vista { flex: none; padding-inline: 10px; font-size: var(--f-sec); }
  .avanzado { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; padding-top: 12px; min-width: 0; }
  .avanzado > * { min-width: 0; }
  label { display: grid; grid-template-columns: minmax(0, 1fr); gap: 5px; font-size: var(--f-base); font-weight: 600; min-width: 0; }
  input, select, textarea {
    width: 100%;
    min-width: 0;
    max-width: 100%;
    box-sizing: border-box;
    padding: 8px 10px;
    background: var(--campo);
    border: 1px solid var(--linea2);
    border-radius: var(--r-control);
    color: var(--txt);
    font: inherit;
  }
  textarea { resize: vertical; overflow-wrap: anywhere; }
  details { border-top: 1px solid var(--linea); padding-top: 12px; min-width: 0; }
  summary { cursor: default; color: var(--txt2); font-size: var(--f-base); }
  .carpeta { display: flex; gap: var(--s2); align-items: stretch; min-width: 0; }
  .carpeta input { flex: 1; min-width: 0; }
  .carpeta .control-vista { flex: none; padding-inline: 12px; font-size: var(--f-base); font-weight: 600; }
  .aviso {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--linea2);
    border-radius: var(--r-tarjeta);
    background: var(--campo);
    min-width: 0;
  }
  .aviso p { margin: 0; font-size: var(--f-sec); line-height: 1.45; color: var(--txt2); overflow-wrap: anywhere; }
  .aviso .control-vista { justify-self: start; padding-inline: 12px; font-weight: 600; }
  .carga-plan {
    flex: none;
    display: grid;
    gap: 6px;
    padding: 10px 20px;
    border-top: 1px solid var(--linea);
    background: var(--panel);
  }
  .carga-plan-texto {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--s3);
    font-size: var(--f-sec);
    color: var(--txt2);
    min-width: 0;
  }
  .carga-plan-mensaje { min-width: 0; overflow-wrap: anywhere; }
  .carga-plan-tiempo {
    flex: none;
    font-family: var(--mono);
    color: var(--txt3);
    font-variant-numeric: tabular-nums;
  }
  .carga-plan-barra {
    height: 6px;
    overflow: hidden;
    border: 1px solid var(--linea);
    border-radius: var(--r-capsula);
    background: var(--campo);
  }
  .carga-plan-indicador {
    display: block;
    width: 32%;
    height: 100%;
    border-radius: inherit;
    background: var(--pri);
  }
  .carga-plan-indicador.estatica { width: 100%; opacity: .55; }
  @media (prefers-reduced-motion: reduce) { .carga-plan-indicador { width: 100%; opacity: .55; } }
  .pie {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: 12px 20px;
    border-top: 1px solid var(--linea);
    background: var(--panel);
  }
  .pie-estado {
    margin: 0;
    min-width: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  .pie-acciones { display: flex; align-items: center; gap: var(--s2); flex: none; }
  .pie-acciones .control-vista { min-height: var(--h-control); padding: 0 14px; font-size: var(--f-base); font-weight: 600; }
  .error { margin: 0; color: var(--rojo); font-size: var(--f-sec); overflow-wrap: anywhere; }
  .ayuda { margin: 0; font-size: var(--f-sec); font-weight: 400; color: var(--txt3); line-height: 1.45; overflow-wrap: anywhere; }
  button:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, summary:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }
</style>
