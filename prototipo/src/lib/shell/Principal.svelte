<script lang="ts">
  import { contarCriterios, resumirObjetivo } from './resumenFaseModelo';
  import { alternarMovimiento, contar, relleno, scrollSuave } from '$lib/ui/movimiento';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { usarCambioVista } from '$lib/ui/movimiento/vista.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
  import { actividadConAnalisis, textoAgentes, textoVerificadas } from './contadorEstadoModelo';
  import { abrirTareaTablero, abrirTerminal } from './accionesSeccion';
  import { terminalesUI } from '$lib/modulos/terminal/estado.svelte';
  import { onMount, setContext, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { abrirPaletaDesde, chats, proyectos, tareasUI, tareasVisibles, usarNavegacion } from '$lib/estado';
  import type { PestanaProyecto } from '$lib/estado/navegacion.svelte';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { actividadImportacion } from '$lib/estado/chats.svelte';
  import { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { observarAgentes } from '$lib/modulos/hoy/agentesActivos.svelte';
  import { agruparTareas, progresoProyecto, faseActual } from '$lib/modulos/hoy/hoyModelo';
  import { ladosDeTareas } from '$lib/modulos/hoy/portadaHoyModelo';
  import { atencionHoy } from '$lib/modulos/hoy/panoramaHoyModelo';
  import { etiquetaEstadoTarea, servicioObjetivos } from '$lib/servicios/objetivos';
  import { usarBitacora } from './bitacora.svelte';
  import { verificacionesDesdeBitacora } from './actividadModelo';
  import { cargarSeccion } from './cargadoresSecciones';
  import { esVistaAsistente, grupoDe, gruposNavegacion, pestanaDeAjustes, seccionDeHoy, type VistaNavegacion } from './navegacionModelo';
  import { preferenciasNavegacion } from './preferenciasNavegacion.svelte';
  import { actividadDeFases, agentesVisibles, agruparActividad, aliasAgente, anchoInspector, comandoTeclado, comandosEscritorio, estadoAgente, fuenteAgenteSeleccionada, modeloDeFase, motivosAgentes, proyectoVisible } from './armazonModelo';
  import { buscarEnVista, enEscritorio, esMac, guardarLocal, informar, interfaz, leerLocal, type DestinoPrincipal } from './escritorio.svelte';
  import { accionesMenuFase, menuEntidad } from './menuEntidad';
  import { iniciarRecorrido } from './estadoRecorrido.svelte';
  import { usarDatosArmazon } from './datosArmazon.svelte';

  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import ListaFuentes from './ListaFuentes.svelte';
  import SuperficieSeccion from './SuperficieSeccion.svelte';
  import SeccionDiferida, { precargarSeccion } from './SeccionDiferida.svelte';
  import LimiteVista from './LimiteVista.svelte';
  import { abrirVistaDiferida } from './cargaVistaModelo';
  import Paleta from './Paleta.svelte';
  import Hoy from '$lib/modulos/hoy/Hoy.svelte';
  import Lienzo from '$lib/modulos/lienzo/Lienzo.svelte';

  const cargarProyecto = () => import('$lib/modulos/proyecto/Proyecto.svelte');
  const { nav, resolverFases, irSeccion, irProyecto, irTarea, irPestana, retroceder } = usarNavegacion();
  const tareas = $derived(tareasVisibles());
  const grupos = $derived(agruparTareas(tareas));
  $effect.pre(() => { resolverFases(); });
  const avances = $derived(new Map([...grupos].map(([id, tareas]) => [id, progresoProyecto(tareas)])));
  const pendientes = $derived(tareas.filter(t => t.estado === 'necesita'));
  const datos = usarDatosArmazon();
  const mostrarHoy = $derived(!nav.proyecto && (nav.seccion === 'hoy' || !!seccionDeHoy(nav.seccion)));
  // Las pantallas con el estilo de Hoy comparten su fondo hasta el borde de la ventana.
  const fondoHoy = $derived(mostrarHoy || (!nav.proyecto && ['fases-proyecto', 'lista-proyectos', 'proyectos'].includes(nav.seccion)));
  const cierres = usarBitacora(() => tareas.filter(t => mostrarHoy || t.objetivo.tareas.some(f => f.estado === 'verificada')), verificacionesDesdeBitacora, servicioObjetivos.historial);
  const atencionHoyActual = $derived(atencionHoy(tareas, cierres.datos, datos.ahora));
  const siguiente = $derived(siguienteQueNecesita(mostrarHoy ? atencionHoyActual.decisiones : tareas, nav.tarea));
  const verificadasHoy = $derived(cierres.cargando || cierres.fallos.length || !tareasUI.cargado || !!tareasUI.error || !enEscritorio ? undefined
    : tareas.reduce((total, t) => total + t.objetivo.tareas.filter(f => f.estado === 'verificada' && datos.esHoy(cierres.datos[t.id]?.fases[f.id])).length, 0));

  const misiones = $derived([...new Set(tareas.flatMap(t => t.objetivo.tareas.flatMap(f => f.estado === 'en_curso' && f.mision ? [f.mision] : [])))].sort().join('\n'));
  const agentes = observarAgentes(() => misiones ? misiones.split('\n') : []);
  setContext('quimera:corridas', agentes);
  setContext('quimera:crear-proyecto', crearProyecto);
  const tareasVigentes = $derived(tareasUI.cargado && !tareasUI.error);
  const actividadFases = $derived(tareasVigentes ? actividadDeFases(tareas, agentes.porMision) : []);
  const actividadVigente = $derived(tareasVigentes && !agentes.cargando && !agentes.sinActualizar);
  const requierenAtencion = $derived(motivosAgentes(tareas));
  const actividadAnalisis = $derived(proyectos.lista.flatMap(p => {
    const analisis = actividadImportacion[p.id];
    if (!analisis?.agente) return [];
    const nombre = datos.registro?.find(a => aliasAgente(a.id) === aliasAgente(analisis.agente))?.nombre ?? analisis.agente;
    return [{ nombre, proyecto: p.nombre }];
  }));
  const actividad = $derived(agruparActividad(actividadConAnalisis(actividadFases, actividadAnalisis)));
  const registro = $derived((datos.registro ?? []).map(a => ({
    id: a.id, nombre: a.nombre, disponible: a.instalado || a.api, ...estadoAgente(a, actividad, requierenAtencion, tareasVigentes, datos.llaves,
      datos.cuotaAgotada(aliasAgente(a.id)), actividadVigente),
  })));
  const registrados = $derived(registro.filter(a => a.disponible || a.estado === 'Trabajando'));
  const visibles = $derived(new Set(agentesVisibles(registrados)));
  const agentesFuentes = $derived(registro.filter(a => (nav.seccion === 'agentes' && a.id === interfaz.agente) ||
    (a.disponible && a.estado === 'En reposo') || visibles.has(a)));
  const agente = $derived(nav.seccion === 'agentes' && registro.find(a => a.id === interfaz.agente) || undefined);
  const proyecto = $derived(proyectos.lista.find(p => p.id === nav.proyecto));
  const importacion = $derived(proyecto && chats.contextos[proyecto.id]?.importacion);
  const estadoImportacion = { pendiente: 'Informe pendiente', analizando: 'Analizando', listo: 'Informe listo', error: 'Requiere atención', aceptado: 'Plan aceptado' };
  const tarea = $derived(tareas.find(t => t.id === nav.tarea));
  const fases = $derived(tarea?.objetivo.tareas ?? (proyecto ? (grupos.get(proyecto.id) ?? []).flatMap(t => t.objetivo.tareas) : []));
  const faseSeleccionada = $derived(nav.pestana === 'fases' && tarea ? fases.find(f => f.id === (nav.fase ?? interfaz.fase)) : undefined);
  const indiceActual = $derived(proyecto ? faseActual(tarea ? [tarea] : grupos.get(proyecto.id) ?? []) : -1);
  const fase = $derived(faseSeleccionada ?? fases[indiceActual]);
  const modelo = $derived(fase ? modeloDeFase(fase) : undefined);
  const evidencia = $derived(faseSeleccionada ? interfaz.evidencia : undefined);
  const repositorio = $derived(proyecto?.repo || (proyecto ? chats.contextos[proyecto.id]?.repo : undefined));
  let rutasFase = $state<{ clave: string; ruta: string | null }>();
  let ramaRepo = $state<{ repo: string; rama: string }>();
  const ramaFase = $derived(fase?.rama_fase
    ?? fase?.checkpoint?.base_rama?.match(/^refs\/heads\/(castor\/fase\/.+)$/)?.[1]
    ?? (fase?.estado === 'en_curso' && fase.mision ? `castor/fase/${fase.mision}` : null));
  const claveRuta = $derived(JSON.stringify([repositorio, ramaFase]));
  const worktree = $derived(rutasFase?.clave === claveRuta ? rutasFase.ruta : undefined);
  const ruta = $derived(worktree || repositorio);
  const ramaProyecto = $derived(ramaRepo?.repo === repositorio ? ramaRepo?.rama : undefined);

  $effect(() => {
    if (!interfaz.inspector || !enEscritorio || !repositorio) return;
    const repo = repositorio;
    if (proyecto && gitProyecto[proyecto.id]?.rama) return;
    let vigente = true;
    void invoke<{ rama: string }>('estado_git', { repo }).then(({ rama }) => {
      if (vigente) ramaRepo = { repo, rama };
    }).catch(() => { if (vigente) ramaRepo = undefined; });
    return () => { vigente = false; };
  });

  $effect(() => {
    if (!interfaz.inspector || !enEscritorio || !repositorio || (faseSeleccionada && !ramaFase)) return;
    const repo = repositorio;
    const clave = claveRuta;
    let vigente = true;
    void invoke<string | null>('escritorio_worktree', { repo, rama: ramaFase }).then(ruta => {
      if (vigente) rutasFase = { clave, ruta };
    }).catch(() => { if (vigente) rutasFase = { clave, ruta: null }; });
    return () => { vigente = false; };
  });

  const fuentes = $derived([
    { filas: [
      { id: 'hoy', nombre: 'Hoy', icono: 'sol' as const, cantidad: tareasUI.cargado && !tareasUI.error ? atencionHoyActual.decisiones.length : undefined, detalle: tareasUI.cargado && !tareasUI.error ? undefined : 'Sin dato' },
      { id: 'fases-proyecto', nombre: 'Proyectos', icono: 'maletin' as const },
      { id: 'bot-quimera', nombre: 'Conversar', icono: 'chat' as const },
      { id: 'apps', nombre: 'Apps', icono: 'ventanas' as const },
    ] },
    { titulo: 'Abiertos', filas: proyectos.lista.flatMap(p => {
        const trabajo = grupos.get(p.id) ?? [];
        const importado = chats.contextos[p.id]?.importacion;
        const analizando = !!actividadImportacion[p.id];
        const trabajando = trabajo.some(t => t.estado === 'trabajando');
        if (!importado && p.id !== nav.proyecto && !proyectoVisible(p.estado, trabajo, preferenciasNavegacion.fijados.includes(p.id))) return [];
        return [{ id: `proyecto:${p.id}`, nombre: p.nombre, ruta: importado?.repo || p.repo,
          urlGithub: importado?.url, lados: ladosDeTareas(trabajo) ?? [],
          subdetalle: importado ? `${importado.origen.tipo === 'github' ? 'GitHub' : 'Carpeta'} · ${importado.rama}` : undefined,
          trabajando: trabajando || analizando,
          detalle: analizando ? 'Analizando' : trabajo.some(t => t.estado === 'necesita' || t.estado === 'error')
          ? 'Requiere atención' : trabajando ? 'Trabajando'
          : importado?.estado === 'analizando' ? 'Informe pendiente'
          : importado ? (trabajo.length && trabajo.every(t => t.estado === 'hecha') ? 'Verificado' : estadoImportacion[importado.estado])
          : p.estadoTexto || 'Sin dato' }];
      }) },
  ].filter(grupo => grupo.filas.length));
  // Lo que salió del menú corto. Se despliega desde «Más herramientas» con los mismos grupos de siempre.
  const herramientas = $derived([
    { filas: [{ id: 'coordinar', nombre: 'Coordinar', icono: 'nodo' as const }] },
    { titulo: 'Agentes', destino: 'agentes', filas: agentesFuentes.map(a => ({
      id: `agente:${a.id}`, nombre: a.nombre, detalle: a.estado, subdetalle: a.subtitulo, error: a.motivo, trabajando: a.estado === 'Trabajando',
    })) },
    { titulo: 'Capacidades', plegable: true, filas: [
      { id: 'skills', nombre: 'Skills', icono: 'herramienta' as const }, { id: 'automatizaciones', nombre: 'Automatizaciones', icono: 'reloj' as const },
    ] },
    { titulo: 'Herramientas', filas: [
      { id: 'terminal', nombre: 'Terminal', icono: 'portatil' as const },
      { id: 'navegador', nombre: 'Navegador', icono: 'globo' as const },
      { id: 'notas', nombre: 'Notas', icono: 'notas' as const },
      { id: 'complementos', nombre: 'Complementos', icono: 'herramienta' as const },
    ] },
    ...gruposNavegacion.filter(g => g.id === 'conocimiento' || g.id === 'reuniones').map(g => ({
      titulo: g.titulo, plegable: true, filas: g.pestanas.map(p => ({ id: p.id, nombre: p.titulo, icono: p.icono })),
    })),
  ]);
  const activa = $derived(nav.proyecto ? `proyecto:${nav.proyecto}` : fuenteAgenteSeleccionada(nav.seccion === 'agentes', interfaz.agente, agentesFuentes) ?? (
    !nav.proyecto && pestanaDeAjustes(nav.seccion) ? 'ajustes' :
    ['lista-proyectos', 'lienzo', 'fases-proyecto', 'integracion', 'proyectos'].includes(nav.seccion) ? 'fases-proyecto' :
      seccionDeHoy(nav.seccion) || nav.seccion === 'actividad' ? 'hoy' : nav.seccion));

  let creando = $state(false), creandoApp = $state(false);
  let importando = $state(false);
  function agregarProyecto() { if (enEscritorio) importando = true; }
  setContext('quimera:agregar-proyecto', enEscritorio ? agregarProyecto : undefined);
  let origenHoja = $state<{ x: number; y: number }>();
  let cabecera = $state<HTMLElement>();
  let contenido = $state<HTMLElement>();
  let contenidoInspector = $state<HTMLElement>();
  let medicionAgentes: { id: string; inicio: number } | undefined;
  function medirAgente(id: string) {
    if (nav.seccion !== 'agentes' || interfaz.agente !== id || medicionAgentes?.id !== id) return;
    console.debug(`[Quimera] Conversar → ${id} · primera vista ${(performance.now() - medicionAgentes.inicio).toFixed(1)} ms`);
    medicionAgentes = undefined;
  }
  function medirPrevia(_: HTMLElement, id: string) {
    if (import.meta.env.DEV) return { destroy: despuesDePintar(() => medirAgente(id)) };
  }
  function abrirInspectorAgentes() {
    if (interfaz.inspector) return;
    interfaz.inspector = true;
    guardarLocal('quimera:inspector', 'true');
  }
  setContext('quimera:agentes', {
    registro: () => datos.registro,
    accesos: () => datos.accesos,
    actividadVigente: () => actividadVigente,
    actividad: (id: string) => registro.find(a => a.id === id),
    ahora: () => datos.ahora,
    tareas: () => tareas,
    consumo: () => datos.usoHoy?.listado.filas,
    inicio: (tarea: string, fase: string, mision: string) => cierres.datos[tarea]?.hitos
      .filter(h => h.tipo === 'iniciada' && h.fase === fase && h.mision === mision).at(-1)?.fecha,
    corridas: agentes,
    medir: medirAgente,
    actualizar: datos.actualizarAgentes,
    inspector: () => mostrarInspector ? contenidoInspector : undefined,
    abrirInspector: abrirInspectorAgentes,
  });
  let botonInspector = $state<HTMLButtonElement>();
  let habilitadas = $state<string[]>([]);
  let origenArrastre: { x: number; ancho: number } | undefined;
  let inspectorAncho = $state(anchoInspector(Number(leerLocal('quimera:inspector-ancho') ?? 300)));
  interfaz.fuentes = leerLocal('quimera:fuentes') !== 'false';
  interfaz.inspector = leerLocal('quimera:inspector') !== 'false';

  const grupo = $derived(grupoDe(nav.seccion));
  const enAjustes = $derived(!nav.proyecto && !!pestanaDeAjustes(nav.seccion));
  const admiteInspector = $derived((!enAjustes && nav.seccion !== 'consumo') || nav.seccion === 'ajustes-agentes');
  // Hoy abre con un solo foco: su inspector arranca cerrado y recuerda su propia elección.
  let inspectorHoy = $state(leerLocal('quimera:inspector-hoy') === 'true');
  const inspectorPedido = $derived(fondoHoy ? inspectorHoy : interfaz.inspector);
  const mostrarInspector = $derived(admiteInspector && inspectorPedido);
  const enAsistente = $derived(esVistaAsistente(nav.seccion));
  const vistaActiva = $derived(nav.proyecto ? `${nav.proyecto}:${nav.tarea ?? ''}` : mostrarHoy ? 'hoy' : enAsistente ? 'bot-quimera' : nav.seccion);
  const vistaConTarjetas = () => ['lista-proyectos', 'proyectos', 'agentes', 'terminal', 'navegador', 'automatizaciones'].some(id => id === vistaActiva);
  usarCambioVista(() => contenido, () => `${vistaActiva}:${mostrarInspector}`, 'Ventana principal',
    { activa: () => !nav.proyecto || nav.pestana !== 'diseno', copiar: () => !vistaConTarjetas(), quietaAlReducir: true });
  usarCambioVista(() => contenidoInspector, () => JSON.stringify([agente?.id, proyecto?.id, tarea?.id, faseSeleccionada?.id]),
    'Objeto del inspector', { desplazar: false, activa: () => mostrarInspector && nav.seccion !== 'agentes' && nav.pestana !== 'diseno', fondo: 'var(--panel)', quietaAlReducir: true });
  const verProyectos = $derived(!nav.proyecto && grupo.id === 'proyectos');
  const titulo = $derived(faseSeleccionada ? `Fase ${fases.indexOf(faseSeleccionada) + 1}` : proyecto?.nombre ??
    (mostrarHoy ? 'Hoy' : grupo.pestanas.find(p => p.id === nav.seccion)?.titulo ?? grupo.mas.find(p => p.id === nav.seccion)?.titulo ?? grupo.titulo));
  let botVisitado = $state(false);
  let navegadorVisitado = $state(false);
  $effect(() => {
    if (enAsistente) botVisitado = true;
    if (nav.seccion === 'navegador') navegadorVisitado = true;
  });
  $effect(() => {
    const destino = vistaActiva;
    let vigente = true;
    void tick().then(() => {
      if (vigente && destino && document.activeElement === document.body && !tareasUI.buscarAbierto) contenido?.focus({ preventScroll: true });
    });
    return () => { vigente = false; };
  });
  $effect(() => {
    const tareaId = nav.tarea;
    if (!tareaId || nav.pestana !== 'fases') untrack(() => { interfaz.fase = ''; interfaz.evidencia = undefined; });
  });

  function seleccionar(id: string) {
    if (id === 'terminal' && !terminalesUI.activa) { abrirTerminal(); return; }
    if (id.startsWith('proyecto:')) irProyecto(id.slice(9));
    else if (id.startsWith('agente:')) {
      if (import.meta.env.DEV) medicionAgentes = enAsistente && !nav.proyecto && actividad.has(aliasAgente(id.slice(7))) ? { id: id.slice(7), inicio: performance.now() } : undefined;
      interfaz.agente = id.slice(7);
      irSeccion('agentes');
    } else {
      if (id === 'agentes') interfaz.agente = '';
      irSeccion(id as VistaNavegacion);
    }
  }

  function prepararAgentes() {
    const vista = cargarSeccion('agentes');
    if (nav.seccion !== 'agentes' && vista) void precargarSeccion(vista.cargar).catch(() => {});
  }

  function abrirDecision(t: NonNullable<typeof siguiente>) {
    irTarea(t.proyecto.id, t.id, 'fases');
    nav.fase = decisionTarea(t.objetivo)?.id ?? t.objetivo.tareas.find(f => f.estado === 'auditoria_incompleta')?.id ?? null;
  }

  function alternarInspector() {
    const foco = document.activeElement;
    if (inspectorPedido && (contenidoInspector?.parentElement?.contains(foco) || foco?.matches('.redimensionar'))) botonInspector?.focus();
    if (fondoHoy) {
      inspectorHoy = !inspectorHoy;
      guardarLocal('quimera:inspector-hoy', String(inspectorHoy));
      return;
    }
    interfaz.inspector = !interfaz.inspector;
    guardarLocal('quimera:inspector', String(interfaz.inspector));
  }

  function enEdicion() {
    return document.activeElement?.closest('textarea,input,select,[contenteditable="true"],[role="textbox"]');
  }

  function crearProyecto(evento?: MouseEvent) {
    const boton = evento?.currentTarget;
    const caja = boton instanceof HTMLElement ? boton.getBoundingClientRect() : undefined;
    origenHoja = caja && { x: caja.left + caja.width / 2, y: caja.bottom };
    creando = true;
  }

  function ejecutar(id: string, desdeAtajo = false) {
    if (desdeAtajo && enEdicion() && !['buscar', 'buscar-vista', 'ajustes', 'atras'].includes(id)) return;
    if (desdeAtajo && document.querySelector('[aria-modal="true"],dialog[open]') && id !== 'buscar') return;
    if (id.startsWith('agente:')) { seleccionar(id); return; }
    if (['terminal', 'navegador', 'notas'].includes(id)) { seleccionar(id); return; }
    switch (id) {
      case 'atras': retroceder(); break;
      case 'panel-inspector': if (admiteInspector) alternarInspector(); break;
      case 'fuentes': interfaz.fuentes = !interfaz.fuentes; guardarLocal('quimera:fuentes', String(interfaz.fuentes)); break;
      case 'nuevo-proyecto': crearProyecto(); break;
      case 'agregar-proyecto': agregarProyecto(); break;
      case 'nueva-conversacion': interfaz.conversacion = 'nueva'; irSeccion('bot-quimera'); break;
      case 'siguiente': if (siguiente) abrirDecision(siguiente); break;
      case 'agentes-detectar':
      case 'agentes-agregar':
        if (nav.seccion !== 'agentes' || nav.proyecto) irSeccion('agentes');
        interfaz.accionAgentes = id;
        break;
      case 'buscar-vista': if (buscarEnVista()) break;
      // La paleta permite buscar en destinos sin control de búsqueda propio.
      case 'buscar': tareasUI.buscarAbierto = id === 'buscar' ? !tareasUI.buscarAbierto : true; tareasUI.origenPaleta = null; break;
      case 'proyectos': irSeccion('lista-proyectos'); break;
      case 'recorrido': iniciarRecorrido(); break;
      case 'fase-ajustar':
        if (tarea && faseSeleccionada) {
          interfaz.ajuste = { tarea: tarea.id, fase: fases.indexOf(faseSeleccionada) + 1 };
          irPestana('chat');
        }
        break;
      case 'fase-aprobar':
      case 'fase-auditar':
      case 'fase-descartar':
        accionesMenuFase(contenido ?? document.body).find(c => c.id === id)?.action();
        break;
      default: if (comandosEscritorio.some(c => c.id === id)) seleccionar(id);
    }
  }

  function teclas(evento: KeyboardEvent) {
    if (evento.defaultPrevented || evento.repeat || evento.isComposing || enEscritorio) return;
    const id = comandoTeclado(evento, esMac);
    if (!id || enEdicion() && !['buscar', 'buscar-vista', 'ajustes', 'atras'].includes(id)) return;
    evento.preventDefault();
    ejecutar(id, true);
  }

  function observarFase(elemento: HTMLElement) {
    const actualizar = () => {
      const siguientes = accionesMenuFase(elemento).map(c => c.id);
      if (elemento.querySelector('[data-fase-id][aria-current="true"][data-admite-ajuste="true"]')) siguientes.push('fase-ajustar');
      if (siguientes.length === habilitadas.length && siguientes.every((id, i) => id === habilitadas[i])) return;
      habilitadas = siguientes;
      if (enEscritorio) void invoke('escritorio_fases', { habilitadas }).catch(informar);
    };
    const observador = new MutationObserver(actualizar);
    observador.observe(elemento, { subtree: true, childList: true, attributes: true, attributeFilter: ['aria-current', 'disabled', 'aria-disabled', 'data-admite-ajuste'] });
    actualizar();
    return { destroy: () => observador.disconnect() };
  }

  function iniciarArrastre(evento: PointerEvent) {
    if (evento.button !== 0) return;
    const divisor = evento.currentTarget as HTMLElement;
    origenArrastre = { x: evento.clientX, ancho: inspectorAncho };
    divisor.setPointerCapture(evento.pointerId);
  }

  function moverInspector(evento: PointerEvent) {
    if (!origenArrastre || !(evento.currentTarget as HTMLElement).hasPointerCapture(evento.pointerId)) return;
    inspectorAncho = anchoInspector(origenArrastre.ancho + origenArrastre.x - evento.clientX);
  }

  function guardarInspector() {
    if (!origenArrastre) return;
    origenArrastre = undefined;
    guardarLocal('quimera:inspector-ancho', String(inspectorAncho));
  }

  function ajustarInspector(evento: KeyboardEvent) {
    if (!['ArrowLeft', 'ArrowRight'].includes(evento.key)) return;
    evento.preventDefault();
    inspectorAncho = anchoInspector(inspectorAncho + (evento.key === 'ArrowLeft' ? 16 : -16));
    guardarLocal('quimera:inspector-ancho', String(inspectorAncho));
  }

  const movimientoInspector = () => ({
    habilitado: () => nav.seccion !== 'agentes' || !document.activeElement?.matches(':focus-visible'),
    vars: { x: 8, opacidad: .65 },
    dur: .14, durSalida: .14, durReducida: 0,
  });

  let verEstadoMotor = $state(false);
  const motor = $derived(datos.motor == null ? 'Motor sin dato' : datos.motor ? 'Motor en línea' : 'Motor desconectado');
  const cuota = $derived(datos.cuota);
  const destinoCuota = () => irSeccion('cuotas');
  const destinoConsumo = () => irSeccion('consumo');
  function contextoEstado(evento: MouseEvent, text: string, action: () => void) {
    void menuEntidad(evento, { tipo: 'herramienta', acciones: [{ id: 'abrir', text, action }] });
  }
  const consumo = $derived(datos.consumo ?? 'Sin dato');
  $effect(() => {
    if (!enEscritorio || !esMac) return;
    const cantidad = actividadVigente ? actividad.size : null;
    const filas = pendientes.map(t => ({ id: t.id, nombre: t.titulo, proyecto: t.proyecto.nombre }));
    const activos = actividadVigente ? [...actividad.values()].map(grupo => ({
      nombre: grupo[0].nombre, proyecto: [...new Set(grupo.map(a => a.proyecto))].join(' · '),
    })) : null;
    void invoke('escritorio_tray', { pendientes: tareasUI.cargado && !tareasUI.error ? filas.length : null, agentes: cantidad,
      resumen: { filas, activos, consumo, disponible: tareasUI.cargado && !tareasUI.error } }).catch(informar);
  });

  onMount(() => {
    if (!enEscritorio) return;
    let editando = false;
    let vigente = true;
    function informarEdicion(estado: boolean) {
      if (!vigente || estado === editando) return;
      editando = estado;
      void invoke('escritorio_edicion', { editando }).catch(informar);
    }
    const alEnfocar = () => queueMicrotask(() => informarEdicion(!!enEdicion() && document.hasFocus()));
    window.addEventListener('focusin', alEnfocar);
    window.addEventListener('focusout', alEnfocar);
    window.addEventListener('focus', alEnfocar);
    window.addEventListener('blur', alEnfocar);
    const comandos = listen<string>('escritorio:comando', ({ payload }) => ejecutar(payload, true));
    const navegacion = listen<DestinoPrincipal>('escritorio:ir', ({ payload }) => {
      if ('proyecto' in payload) {
        if (!proyectos.lista.some(p => p.id === payload.proyecto)) return;
        const pestana = payload.pestana as PestanaProyecto;
        if (payload.tarea) irTarea(payload.proyecto, payload.tarea, pestana);
        else irProyecto(payload.proyecto, pestana);
      } else if (grupoDe(payload.seccion as VistaNavegacion)) seleccionar(payload.seccion);
    });
    const decisiones = listen<string>('escritorio:decision', ({ payload }) => {
      const t = pendientes.find(t => t.id === payload);
      if (t) abrirDecision(t);
      else informar('La decisión ya no está pendiente. Revisa Hoy.');
    });
    return () => {
      informarEdicion(false);
      vigente = false;
      window.removeEventListener('focusin', alEnfocar);
      window.removeEventListener('focusout', alEnfocar);
      window.removeEventListener('focus', alEnfocar);
      window.removeEventListener('blur', alEnfocar);
      void comandos.then(cancelar => cancelar());
      void decisiones.then(cancelar => cancelar());
      void navegacion.then(cancelar => cancelar());
      void invoke('escritorio_tray', { pendientes: null, agentes: null, resumen: null }).catch(() => {});
    };
  });
</script>

<svelte:window onkeydown={teclas} />

{#snippet previaAgentes()}
  {@const activos = registrados.filter(a => a.estado === 'Trabajando')}
  {@const filas = agente ? [agente] : [...activos, ...registrados.filter(a => a.estado !== 'Trabajando')]}
  <div class="previa-agentes vista-escritorio" use:scrollSuave>
    {#each filas as fila (fila.id)}
      <section use:medirPrevia={fila.id} aria-label={fila.nombre}>
        <header><PuntoAgente estado={fila.estado} animar={false} /><strong>{fila.nombre}</strong><small>{fila.estado}</small></header>
        {#if fila.motivo}<p class="seleccionable">{fila.motivo}</p>{/if}
        {#each fila.actividad ?? [] as trabajo}
          <div class="trabajo-previo">
            <span>{[trabajo.proyecto, trabajo.fase?.texto, trabajo.etapa].filter(Boolean).join(' · ')}</span>
            {#if trabajo.fase}
              {@const destino = trabajo.fase.destino}
              <button class="control-vista" onclick={() => abrirTareaTablero(...destino)}>Ir a la fase</button>
            {/if}
          </div>
        {/each}
      </section>
    {:else}
      {#if !datos.registro}<p role="status">Consultando el registro local…</p>{/if}
    {/each}
  </div>
{/snippet}

{#snippet seccion(id: VistaNavegacion | 'proyectos', visible: boolean)}
  {@const vista = cargarSeccion(id)}
  {#if vista}
    <SuperficieSeccion {visible} animar={() => false} {cabecera} {titulo}>
      {#if vista.soloFde && !authFde.usuario?.esFde}
        <p role="status" class="estado-escritorio">{AVISO_CONSULTOR}</p>
      {:else}
        <SeccionDiferida cargar={vista.cargar} mensajes={vista.mensajes} {visible}
          ocultarCarga={id === 'agentes' || id === 'automatizaciones'} previa={id === 'agentes' ? previaAgentes : undefined} />
      {/if}
    </SuperficieSeccion>
  {/if}
{/snippet}

<div class="armazon" class:de-hoy={fondoHoy}>
  <div class="cuerpos">
    {#if interfaz.fuentes}<ListaFuentes grupos={fuentes} {herramientas} {activa} {seleccionar} {prepararAgentes} nuevaApp={() => creandoApp = true} />{/if}
    <div class="centro">
      <header class="barra vista-escritorio" class:plegada={!interfaz.fuentes && esMac && enEscritorio} class:de-hoy={fondoHoy} class:sin-titulo={mostrarHoy} data-tauri-drag-region>
        <h1 data-tauri-drag-region>{titulo}</h1>
        {#if proyecto}<span class="meta" data-tauri-drag-region>{proyecto.estadoTexto}</span>{/if}
        <div class="espacio" data-tauri-drag-region></div>
        <div class="controles-vista vista-escritorio" bind:this={cabecera}></div>
        {#if proyecto && nav.pestana === 'fases' && (grupos.get(proyecto.id)?.length ?? 0) > 1}
          <select class="control-vista selector-tarea-fases" aria-label="Elegir tarea en Fases" value={nav.tarea ?? ''}
            onchange={e => irTarea(proyecto.id, e.currentTarget.value, 'fases')}>
            {#each grupos.get(proyecto.id) ?? [] as opcion (opcion.id)}<option value={opcion.id}>{opcion.titulo}</option>{/each}
          </select>
        {/if}
        {#if verProyectos}
          <button class="control-vista primaria-vista" use:relleno onclick={crearProyecto}>Crear proyecto</button>
        {/if}
        <button class="control-vista buscar" title="Buscar o ir a…" data-recorrido="buscar" onclick={abrirPaletaDesde}><Icono nombre="buscar" tamano={14} /><span>Buscar o ir a…</span><kbd>{esMac ? '⌘K' : 'Ctrl+K'}</kbd></button>
        {#if !enEscritorio}<button class="control-vista icono-vista" aria-label="Lista de fuentes" aria-pressed={interfaz.fuentes} title="Mostrar u ocultar lista de fuentes" onclick={() => ejecutar('fuentes')}><Icono nombre="menu" /></button>{/if}
        {#if admiteInspector}<button class="control-vista icono-vista" bind:this={botonInspector} aria-label="Inspector" aria-pressed={mostrarInspector} title="Mostrar u ocultar inspector" onclick={alternarInspector}><Icono nombre="panel" /></button>{/if}
      </header>
      <div class="trabajo" style:--ancho-inspector={`${inspectorAncho}px`}>
        <main id="seccion-activa" class:ajustes-integrados={enAjustes} tabindex="-1" bind:this={contenido} use:observarFase use:scrollSuave={{ delegar: true }}>
          <LimiteVista mensaje="No se pudo mostrar el área de trabajo.">
          {#if terminalesUI.solicitudes.length}
            {@const vista = cargarSeccion('terminal')!}
            {#each terminalesUI.solicitudes as sesion (sesion.clave)}
              {@const visible = nav.seccion === 'terminal' && !proyecto && sesion.clave === terminalesUI.activa}
              <SuperficieSeccion {visible} animar={() => false}>
                <SeccionDiferida cargar={vista.cargar} mensajes={vista.mensajes} {visible} id={sesion.clave} />
              </SuperficieSeccion>
            {/each}
          {/if}
          {#if botVisitado || enAsistente}{@render seccion('bot-quimera', enAsistente)}{/if}
          {#if navegadorVisitado || nav.seccion === 'navegador'}{@render seccion('navegador', !proyecto && nav.seccion === 'navegador')}{/if}
          {#if proyecto || nav.proyecto}
            {#key `${nav.proyecto}:${nav.tarea ?? ''}`}
              <SuperficieSeccion visible animar={() => false}>
                <SeccionDiferida cargar={cargarProyecto}
                  mensajes={['Abriendo proyecto…', 'No se pudo abrir el proyecto.']} visible />
              </SuperficieSeccion>
            {/key}
          {:else if mostrarHoy}
            <SuperficieSeccion visible animar={() => false}>
              <LimiteVista mensaje="No se pudo abrir Hoy.">
                <Hoy {tareas} bitacora={cierres} {agentes} {datos} activos={actividadVigente ? actividad.size : undefined}
                  necesitan={atencionHoyActual.decisiones}
                  antiguas={atencionHoyActual.antiguas} nuevo={crearProyecto} importar={enEscritorio ? agregarProyecto : undefined} />
              </LimiteVista>
            </SuperficieSeccion>
          {:else if nav.seccion === 'lienzo'}
              <SuperficieSeccion visible animar={() => false} {cabecera} {titulo}>
              <LimiteVista mensaje="No se pudo abrir el lienzo.">
                <Lienzo {grupos} {avances} agentes={agentes.porMision} nuevo={() => crearProyecto()} nuevaApp={() => creandoApp = true} />
              </LimiteVista>
            </SuperficieSeccion>
          {:else if enAjustes}
            {@render seccion('ajustes', true)}
          {:else if nav.seccion === 'terminal' && !terminalesUI.activa}
            <p class="estado-escritorio">No hay terminales abiertas. <button class="control-vista" onclick={() => abrirTerminal()}>Abrir terminal</button></p>
          {:else if nav.seccion === 'lista-proyectos' || nav.seccion === 'proyectos'}
            {@render seccion('fases-proyecto', true)}
          {:else if !enAsistente && nav.seccion !== 'navegador' && !(nav.seccion === 'terminal' && terminalesUI.activa)}
            {#key nav.seccion}{@render seccion(nav.seccion, true)}{/key}
          {/if}
          </LimiteVista>
        </main>
        {#if mostrarInspector}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (El separador ajustable acepta teclado y puntero) -->
          <div class="redimensionar" role="separator" tabindex="0" aria-label="Ancho del inspector" aria-orientation="vertical"
            aria-valuemin={230} aria-valuemax={420} aria-valuenow={inspectorAncho} onkeydown={ajustarInspector}
            onpointerdown={iniciarArrastre} onpointermove={moverInspector} onlostpointercapture={guardarInspector}></div>
          <div class="reserva-inspector" aria-hidden="true"></div>
        {/if}
        {#if mostrarInspector}
          <div class="inspector" inert={!mostrarInspector} use:scrollSuave transition:alternarMovimiento={movimientoInspector()}>
            <div bind:this={contenidoInspector}>
            <LimiteVista mensaje="No se pudo abrir el inspector.">
            {#if nav.seccion !== 'agentes' && nav.seccion !== 'ajustes-agentes'}
            {#await abrirVistaDiferida(() => import('./InspectorComun.svelte'))}
              <CargaEscritorio forma="inspector" mensaje="Cargando inspector…" />
            {:then modulo}
              <modulo.default titulo={faseSeleccionada ? titulo : proyecto?.nombre ?? (mostrarHoy ? 'Agentes de Quimera' : undefined)}
                subtitulo={faseSeleccionada ? proyecto?.nombre : proyecto?.subtitulo}
                propiedades={proyecto ? [
                  ['Estado', faseSeleccionada ? etiquetaEstadoTarea(faseSeleccionada.estado) : proyecto.estadoTexto],
                  ['Rama', faseSeleccionada ? faseSeleccionada.rama_fase ?? (worktree ? ramaFase : null) ?? faseSeleccionada.rama_integracion
                    : gitProyecto[proyecto.id]?.rama ?? ramaProyecto ?? importacion?.rama],
                  ...(importacion ? [
                    ['Origen', importacion.origen.tipo === 'github' ? 'GitHub' : importacion.origen.valor],
                    ['Rama de trabajo', importacion.rama], ['Importación', estadoImportacion[importacion.estado]],
                    ...(importacion.url ? [['URL de GitHub', importacion.url]] : []),
                  ] as [string, string][] : []),
                  ['Repositorio', repositorio], ['Worktree', faseSeleccionada && !ramaFase ? undefined : worktree], ['Base', proyecto.base_commit], ['Modelo', modelo],
                  ['Fase', fase ? `${fases.indexOf(fase) + 1} de ${fases.length}` : undefined],
                  ...(faseSeleccionada ? [
                    ['Objetivo', resumirObjetivo(faseSeleccionada.objetivo_agente || faseSeleccionada.criterio)],
                    ['Criterios', contarCriterios(faseSeleccionada.plan_fase?.criterios)],
                    ['Motivo', textoHumano(faseSeleccionada.motivo).mensaje], ['Veredicto del auditor', textoHumano(evidencia?.audit_verdict).mensaje],
                  ] as [string, string | undefined][] : []),
                ] : mostrarHoy ? (registro.length ? registro.map(a => [a.nombre, a.estado]) : [['Actividad', 'Sin registro disponible']]) : []}
                {ruta} urlGithub={importacion?.url ?? undefined} archivos={evidencia?.changed_files} error={[faseSeleccionada?.motivo, evidencia?.extra?.test_output].filter(Boolean).join('\n')}
                principal={faseSeleccionada ? (
                  habilitadas.includes('fase-aprobar') ? { texto: 'Revisar y aprobar', accion: () => ejecutar('fase-aprobar') }
                  : habilitadas.includes('fase-auditar') ? { texto: 'Enviar al auditor', accion: () => ejecutar('fase-auditar') }
                  : evidencia?.changed_files?.length ? { texto: 'Ver cambios', accion: () => irPestana('diff') } : undefined
                ) : undefined} />
              {#if proyecto && importacion && !faseSeleccionada}
                {#key proyecto.id}
                  {#await import('$lib/modulos/importacion/InformeImportacion.svelte') then moduloInforme}
                    <moduloInforme.default {proyecto} {importacion} inspector alRevisar={() => {
                      if (nav.tarea || nav.pestana !== 'lienzo') irProyecto(proyecto.id);
                      interfaz.informeImportacion = { id: proyecto.id, visible: true };
                    }} />
                  {/await}
                {/key}
              {/if}
            {/await}
            {/if}
            </LimiteVista>
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>

  {#if verEstadoMotor && (!mostrarHoy || datos.motor === false)}
    <div class="fallo detalle-motor" role="status">
      <span>{datos.motor ? 'Fiber responde a las consultas de Quimera.' : datos.motor === false ? 'Fiber no responde. Revisa la conexión con el motor antes de iniciar una fase.' : 'Todavía no hay una lectura del motor.'}</span>
      <button class="control-vista" onclick={() => verEstadoMotor = false}>Cerrar detalle</button>
    </div>
  {/if}
  {#if interfaz.error}<div class="fallo" role="alert"><span class="seleccionable">{interfaz.error}</span><button class="control-vista" onclick={() => interfaz.error = ''}>Cerrar aviso</button></div>{/if}
  <footer class="estado" aria-label="Estado de Quimera">
    {#snippet indicadorMotor()}<Icono nombre="onda" tamano={14} /><span class="etiqueta-estado">{motor}</span>{/snippet}
    {#if mostrarHoy && datos.motor !== false}
      <span class="estado-motor" class:en-linea={datos.motor} title={motor}>{@render indicadorMotor()}</span>
    {:else}
      <button class:en-linea={datos.motor} class:desconectado={datos.motor === false} title={motor}
        aria-expanded={verEstadoMotor} onclick={() => { verEstadoMotor = !verEstadoMotor; }}>{@render indicadorMotor()}</button>
    {/if}
    <button class="estado-agentes" data-recorrido="trabajando" onclick={() => seleccionar('agentes')}
      oncontextmenu={e => contextoEstado(e, 'Ver agentes', () => seleccionar('agentes'))}
      title={actividadVigente ? textoAgentes(actividad.size) : 'Actividad sin dato'} aria-label={actividadVigente ? textoAgentes(actividad.size) : 'Ver agentes'}>
      <Icono nombre="agente" tamano={14} />{#if actividadVigente && actividad.size > 0}<PuntoAgente estado="Trabajando" />{/if}<span class="etiqueta-estado" aria-hidden="true">
        {#if actividadVigente}<span use:contar={{ valor: actividad.size, entrada: false, cambios: true }}></span> {actividad.size === 1 ? 'agente trabajando' : 'agentes trabajando'}
        {:else}Actividad sin dato{/if}
      </span>
    </button>
    <button class="estado-verificadas" onclick={() => irSeccion('terminadas-hoy')} aria-label={verificadasHoy === undefined ? 'Ver verificaciones' : textoVerificadas(verificadasHoy)}>
      <Icono nombre="check" tamano={14} /><span class="etiqueta-estado" aria-hidden="true">
        {#if verificadasHoy !== undefined}<span use:contar={{ valor: verificadasHoy, entrada: false, cambios: true }}></span> {verificadasHoy === 1 ? 'verificada hoy' : 'verificadas hoy'}
        {:else}Verificaciones sin dato{/if}
      </span>
    </button>
    <button class="estado-consumo" aria-label={'Ver consumo de hoy · ' + consumo} title={'Consumo de hoy · ' + consumo} onclick={destinoConsumo}
      oncontextmenu={e => contextoEstado(e, 'Ver consumo', destinoConsumo)}>
      <Icono nombre="modelo" tamano={14} /><span class="etiqueta-estado">Consumo hoy · {consumo}</span>
    </button>
    <button class="estado-cuota" class:cuota-agotada={cuota.agotada} aria-label={`Ver cuotas por cuenta · ${cuota.texto}`} title={cuota.detalle} onclick={destinoCuota}
      oncontextmenu={e => contextoEstado(e, 'Ver cuotas por cuenta', destinoCuota)}>
      <Icono nombre="reloj" tamano={14} /><span class="etiqueta-estado">{cuota.texto}</span>
    </button>
  </footer>
</div>

<Paleta {ejecutar} registro={registrados} {habilitadas} />
{#if creando}
  {#await import('$lib/layout/ModalCrearProyecto.svelte') then modulo}
    <modulo.default abierto origenMovimiento={origenHoja} alCerrar={() => creando = false} />
  {/await}
{/if}
{#if importando}
  {#await import('$lib/modulos/importacion/HojaImportacion.svelte') then modulo}
    <modulo.default alCerrar={() => importando = false} />
  {/await}
{/if}
{#if creandoApp}
  {#await import('$lib/layout/NuevaTarea.svelte') then modulo}
    <modulo.default abierto appEscritorio alCerrar={() => creandoApp = false} />
  {/await}
{/if}

<style>
  .previa-agentes { height:100%; overflow:auto; padding:12px 16px; }
  .previa-agentes section { padding:8px; margin-bottom:6px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--panel); }
  .previa-agentes header, .trabajo-previo { display:flex; align-items:center; gap:8px; }
  .previa-agentes small, .previa-agentes p { color:var(--txt2); font-size:var(--f-sec); }
  .previa-agentes small { margin-inline-start:auto; }
  .previa-agentes section p { margin:5px 0 0 12px; }
  .trabajo-previo { flex-wrap:wrap; justify-content:space-between; padding:6px 0 0 12px; }

  .armazon,.centro { display:flex; flex-direction:column; flex:1; min-width:0; min-height:0; background:transparent; }
  .cuerpos,.trabajo { display:flex; flex:1; min-height:0; min-width:0; }
  .barra { display:flex; align-items:center; gap:8px; height:52px; flex:none; padding:0 12px; border-bottom:1px solid var(--linea); background:var(--lado); }
  :global(:root[data-translucida]:not([data-solido], [data-solido-sistema])) .barra { background:var(--lado-translucido); }
  /* En claro, el menú y el pie toman el tono de Hoy; las demás vistas conservan su base cálida. */
  :global(:root:is([data-theme='light'], [data-tema='claro'])) .armazon.de-hoy { --menu-fondo:var(--hoy-fila); --menu-activo:var(--hoy-suave-hover); --control-suave:var(--hoy-suave); }
  :global(:root:is([data-theme='light'], [data-tema='claro'])) .armazon.de-hoy > footer.estado { background:var(--hoy-fila); }
  .barra.de-hoy { border-bottom-color:transparent; background:var(--hoy-fondo) !important; }
  /* La portada ya dice de qué trata la pantalla; el título queda para lectores de pantalla. */
  .barra.sin-titulo h1 { width:1px; height:1px; clip-path:inset(50%); }
  .barra.plegada { padding-inline-start:78px; }
  .barra h1 { font-size:16px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; margin:0; }
  .meta { color:var(--txt3); font-size:12px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .espacio { flex:1 0 20px; align-self:stretch; }
  .barra :is(button,select) { height:28px; min-height:28px; flex:none; }
  .barra .selector-tarea-fases { min-width:0; max-width: min(32vw, 280px); }
  .barra .buscar { display:inline-flex; align-items:center; gap:6px; flex:none; white-space:nowrap; }
  kbd { color:var(--txt3); font-size:11px; }
  .controles-vista { min-width:0; background:transparent; }
  .controles-vista:empty { display:none; }
  .controles-vista :global(.herramientas-escritorio) { height:auto; min-height:0; padding:0; border:0; background:transparent; }
  .controles-vista :global(.titulo-seccion) { display:none; }
  main { min-width:0; min-height:0; flex:1; overflow:hidden; background:var(--centro); container:ventana / inline-size; }
  :global(:root[data-translucida]:not([data-solido], [data-solido-sistema])) main.ajustes-integrados:has(:global(.barra-ajustes)) { background:transparent; }
  .trabajo { position:relative; overflow:clip; }
  .inspector,.reserva-inspector { width:min(var(--ancho-inspector),40%); flex:none; }
  .inspector { position:absolute; inset:0 0 0 auto; z-index:9; min-height:0; overflow:auto; background:var(--panel); box-shadow:var(--sombra-flotante); }
  .redimensionar { position:relative; z-index:9; width:5px; margin:0; flex:none; touch-action:none; background:linear-gradient(90deg,var(--centro) 2px,var(--linea) 2px 3px,var(--panel) 3px); cursor:col-resize; }
  .estado { height:32px; display:flex; align-items:stretch; flex:none; min-width:0; overflow:clip; white-space:nowrap; font-size:12px; border-top:1px solid var(--linea); background:var(--lado); color:var(--txt2); font-variant-numeric:tabular-nums; }
  .estado :is(button,.estado-motor) { position:relative; display:flex; min-width:0; align-items:center; gap:5px; padding:0 9px; border-inline-end:1px solid var(--linea); }
  .estado :is(button,.estado-motor) :global(svg) { flex:none; }
  .estado button:focus-visible { outline-offset:-2px; }
  .etiqueta-estado { min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .estado .estado-consumo { flex:0 8 auto; max-width:38%; }
  .estado .estado-cuota { flex:0 2 auto; }
  .estado button:hover { background:var(--hover); color:var(--txt); }
  .estado button:active { background:var(--sel); }
  .cuota-agotada { color:var(--atn); }
  @media (max-width:1120px) { .estado .estado-verificadas { display:none; } }
  @media (max-width:640px) { .estado .estado-consumo { display:none; } }
  @media (max-width:420px) { .estado .estado-agentes { display:none; } }
  .detalle-motor { color:var(--txt); }
  .en-linea { color:var(--txt2); }
  .desconectado { color:var(--atn); }
  .fallo { display:flex; align-items:center; justify-content:space-between; gap:10px; padding:4px 12px; background:var(--panel); color:var(--rojo); border-top:1px solid var(--linea); }
</style>
