<script lang="ts">
  import { esMac, interfaz } from '$lib/shell/escritorio.svelte';
  import { copiar, menuEntidad } from '$lib/shell/menuEntidad';
  import LimiteVista from '$lib/shell/LimiteVista.svelte';
  import { agruparConversaciones, fechaRelativa, sugerenciasConversar } from './conversarPaginaModelo';
  import { estadoOrbe } from '$lib/ui/orbe/orbeModelo';
  import { onMount, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { nav, proyectos, tareasVisibles, irProyecto, irTarea, irSeccion, abrirPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import { elegirProveedor, proveedoresValidos, validarRespuesta, describir, resumirContexto, type Proveedor, type Respuesta, type Contexto, type Accion, type Estado } from './modelo';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { entrarFilas, usarCambioVista } from '$lib/ui/movimiento/vista.svelte';
  import {
    agregarMensaje,
    formatearConversacion,
    mensajesPrevios,
    leerConversaciones,
    MAX_TITULO_CONVERSACION,
    recuperarConversaciones,
    renombrarConversacion,
    tituloConversacion,
    type ConversacionBot,
    type MensajeBot,
  } from './conversacionModelo';
  import { aplicarAcciones } from './orbe';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { CLAVE_CUENTA_CONVERSAR, cuentaParaGuardar, opcionesCuenta, type OpcionCuenta } from './cuentasConversar';
  import { herramientasAsistente } from '$lib/modulos/registro';
  import Hilo from './hilo/Hilo.svelte';
  import CompositorConversar from './compositor/CompositorConversar.svelte';
  import VacioConversar from './compositor/VacioConversar.svelte';
  import { esErrorSesion, estadoAvisoSesion } from './compositor/compositorModelo';

  let { cerrar, alEstado = () => {}, mensajeInicial = '', historial = 'local', visible = true, solicitud = '', alRecibirSolicitud }: {
    cerrar?: () => void; alEstado?: (estado: Estado, texto: string, respuesta?: string) => void;
    mensajeInicial?: string; historial?: string; visible?: boolean; solicitud?: string; alRecibirSolicitud?: () => void;
  } = $props();
  const claveHistorial = untrack(() => `quimera-bot-historial-v1:${historial}`);
  let conversaciones = $state.raw<ConversacionBot[]>([]);
  let seleccion = $state<string>(crypto.randomUUID()), nuevoId = $state('');
  // usarCambioVista necesita este destino desde el montaje inicial.
  const coordinando = $derived(nav.seccion === 'coordinar');
  let coordinadorVisitado = $state(false);
  $effect(() => { if (coordinando) coordinadorVisitado = true; });
  let cargandoHistorial = $state(true), errorLectura = $state(''), errorGuardado = $state(false), pendiente = false;
  let sugerenciaProyecto: { proyecto: string; texto: string } | undefined;
  let dictando = $state(false), vozOcupada = $state(false);
  let ahora = $state(Date.now());
  let avisoFoco = $state(false);
  let detalle = $state<HTMLElement>();
  const inicioHistorial = performance.now();
  let esperaHistorial = $state(0);
  let buscarCampo = $state<HTMLInputElement>();
  let barraConversaciones = $state<HTMLElement>();
  let renombrandoId = $state<string | null>(null), tituloEditado = $state(''), campoTitulo = $state<HTMLInputElement>();
  let mostrarBusqueda = $state(false), mostrarBorrador = $state(false);
  const mensajes = $derived(conversaciones.find(chat => chat.id === seleccion)?.mensajes ?? []);
  const sugerencias = $derived(sugerenciasConversar(proyectos.lista, tareasVisibles(), nav.proyecto ?? undefined));
  const gruposConversaciones = $derived(agruparConversaciones(conversaciones, ahora));
  const mostrarLateral = $derived(conversaciones.length > 0 || cargandoHistorial);
  usarCambioVista(() => detalle, () => coordinando ? 'coordinar' : seleccion, 'Conversar', { activa: () => visible });
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });

  function cargarHistorial() {
    try {
      const guardadas = leerConversaciones(localStorage.getItem(claveHistorial) ?? '[]');
      conversaciones = recuperarConversaciones(guardadas, conversaciones);
      errorLectura = '';
      if (!mensaje && !mensajes.length && !pendiente && guardadas.length) seleccion = guardadas[0].id;
      if (pendiente) guardarHistorial();
    } catch { errorLectura = 'No se pudo leer el historial guardado en este equipo.'; }
    finally { esperaHistorial = performance.now() - inicioHistorial; cargandoHistorial = false; }
  }
  function guardarHistorial() {
    if (errorLectura) return;
    try {
      localStorage.setItem(claveHistorial, JSON.stringify(conversaciones));
      errorGuardado = false; pendiente = false;
    } catch { errorGuardado = true; }
  }
  function agregar(rol: MensajeBot['rol'], texto: string) {
    nuevoId = crypto.randomUUID();
    ahora = Date.now();
    const proyecto = sugerenciaProyecto?.texto === texto ? sugerenciaProyecto.proyecto : undefined;
    conversaciones = agregarMensaje(conversaciones, seleccion, { id: nuevoId, rol, texto, fecha: ahora }, proyecto);
    pendiente = true; guardarHistorial();
  }
  function seleccionar(id: string) {
    if (listaBloqueada || id === seleccion) return;
    renombrandoId = null;
    seleccion = id; nuevoId = '';
    if (coordinando) irSeccion('bot-quimera');
    mensaje = ''; sugerenciaProyecto = undefined; respuesta = null; accionesRecientes = []; aplicada = false; interrumpida = false; descartada = false; pasos = [];
    resumen = ''; busqueda = ''; mostrarBusqueda = false; mostrarBorrador = false; borrador = null; error = ''; avisoFoco = false;
  }
  function abrirConversacion(id: string) {
    if (listaBloqueada) return;
    if (id === seleccion) {
      if (coordinando) irSeccion('bot-quimera');
    } else seleccionar(id);
  }
  async function elegirConversacion(id: string, evento: MouseEvent) {
    const recuperarFoco = coordinando && evento.detail === 0;
    abrirConversacion(id);
    if (recuperarFoco) {
      await tick();
      barraConversaciones?.querySelector<HTMLButtonElement>('[aria-current="true"]')?.focus();
    }
  }
  async function enfocarFilaConversacion(id: string) {
    await tick();
    for (const boton of barraConversaciones?.querySelectorAll<HTMLButtonElement>('button[data-chat-id]') ?? []) {
      if (boton.dataset.chatId === id) { boton.focus(); return; }
    }
  }
  function iniciarRenombrar(chat: ConversacionBot) {
    if (listaBloqueada || errorLectura) return;
    renombrandoId = chat.id;
    tituloEditado = tituloConversacion(chat);
    void tick().then(() => { campoTitulo?.focus(); campoTitulo?.select(); });
  }
  function guardarRenombrar(devolverFoco = false) {
    const objetivo = renombrandoId;
    if (!objetivo) return;
    renombrandoId = null;
    if (!listaBloqueada && !errorLectura) {
      const antes = conversaciones;
      conversaciones = renombrarConversacion(conversaciones, objetivo, tituloEditado);
      pendiente = true; guardarHistorial();
      if (errorGuardado) conversaciones = antes;
    }
    if (devolverFoco) void enfocarFilaConversacion(objetivo);
  }
  function cancelarRenombrar(devolverFoco = false) {
    const objetivo = renombrandoId;
    if (!objetivo) return;
    renombrandoId = null;
    if (devolverFoco) void enfocarFilaConversacion(objetivo);
  }
  function teclaTitulo(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); guardarRenombrar(true); return; }
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); cancelarRenombrar(true); return; }
    if (!e.metaKey && !e.ctrlKey && !e.altKey) e.stopPropagation();
  }
  function teclaFila(e: KeyboardEvent, chat: ConversacionBot) {
    if (e.defaultPrevented || e.isComposing || listaBloqueada || errorLectura) return;
    if (e.key === 'F2' && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      iniciarRenombrar(chat);
    } else if (e.key === 'Backspace' && (esMac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey) && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      borrarConversacion(chat.id);
    }
  }
  function menuConversacion(e: MouseEvent, chat: ConversacionBot) {
    if (listaBloqueada) {
      void menuEntidad(e, { tipo: 'conversación', acciones: [] });
      return;
    }
    void menuEntidad(e, {
      tipo: 'conversación',
      abrir: () => abrirConversacion(chat.id),
      acciones: [
        ...(!errorLectura ? [{ id: 'renombrar', text: 'Renombrar…', action: () => iniciarRenombrar(chat) }] : []),
        { id: 'copiar', text: 'Copiar conversación', action: () => void copiar(formatearConversacion(chat)) },
        ...(!errorLectura ? [
          { item: 'Separator' as const },
          { id: 'borrar', text: 'Borrar conversación', action: () => borrarConversacion(chat.id) },
        ] : []),
      ],
    });
  }
  function nuevo() {
    seleccionar(crypto.randomUUID());
    void tick().then(() => campo?.focus());
  }
  $effect(() => {
    if (!visible || coordinando || !solicitud || listaBloqueada || formulario || cargandoHistorial) return;
    const texto = solicitud;
    untrack(() => {
      nuevo();
      mensaje = texto;
      alRecibirSolicitud?.();
    });
  });
  $effect(() => {
    if (cerrar || !visible || coordinando || cargandoHistorial || listaBloqueada || formulario || interfaz.conversacion === null) return;
    const solicitada = interfaz.conversacion;
    untrack(() => {
      if (solicitada === 'nueva') nuevo();
      else if (conversaciones.some(c => c.id === solicitada)) seleccionar(solicitada);
      interfaz.conversacion = null;
    });
  });

  function borrarConversacion(objetivo = seleccion) {
    const indice = conversaciones.findIndex(chat => chat.id === objetivo && chat.mensajes.length > 0);
    if (indice < 0 || listaBloqueada || errorLectura || !window.confirm('¿Borrar esta conversación de este equipo?')) return;
    const focoEnLista = !!barraConversaciones?.contains(document.activeElement);
    const antes = conversaciones;
    if (renombrandoId === objetivo) renombrandoId = null;
    conversaciones = conversaciones.filter(chat => chat.id !== objetivo);
    pendiente = true; guardarHistorial();
    if (errorGuardado) { conversaciones = antes; return; }
    if (objetivo === seleccion) {
      seleccionar(conversaciones[0]?.id ?? crypto.randomUUID());
      void tick().then(() => campo?.focus());
    } else if (focoEnLista) {
      const siguiente = conversaciones[indice]?.id ?? conversaciones[indice - 1]?.id;
      if (siguiente) void enfocarFilaConversacion(siguiente);
    }
  }
  function sugerirBusqueda() {
    mostrarBusqueda = true;
    void tick().then(() => buscarCampo?.focus());
  }
  function sugerirBorrador() { mostrarBorrador = true; }
  function tecla(e: KeyboardEvent) {
    if (!visible || e.defaultPrevented || e.isComposing || formulario) return;
    if (e.key === 'Escape' && !(e.target as HTMLElement)?.closest('details[open]')) {
      if (cerrar) { e.preventDefault(); cerrar(); }
    }
  }
  let aplicando = $state(false), interrumpida = $state(false), descartada = $state(false), turno = 0;
  const clave = 'quimera-asistente-proveedor-v1';
  let proveedores = $state<Proveedor[]>([]), proveedor = $state<Proveedor | ''>('');
  let version = $state('');
  // La cuenta propia de Conversar no cambia la que usan los demás agentes.
  const servicioCuentas = crearServicioCuentasAgente('claude');
  let cuentaPropia = leerCuentaPropia(), nombreCuenta = $state(''), alternativas = $state.raw<OpcionCuenta[]>([]);
  // El borrador se copia una vez; abrir el asistente nunca lo envía.
  let comprobando = $state(false), ocupado = $state(false), error = $state(''), mensaje = $state(untrack(() => mensajeInicial));
  let respuesta = $state<Respuesta | null>(null), accionesRecientes = $state<Accion[]>([]), aplicada = $state(false), campo = $state<HTMLTextAreaElement>();
  let captura = $state.raw(capturar());
  let borrador = $state<{ proyecto: string; titulo: string; criterio: string } | null>(null);
  let formulario = $state(false), busqueda = $state(''), resumen = $state('');
  const portada = $derived(!mensajes.length && !cargandoHistorial && !errorLectura && !errorGuardado && !error &&
    !resumen && !mostrarBusqueda && !mostrarBorrador && !borrador);
  let id = '', vigente = true;
  let escucha: Promise<UnlistenFn | null>;
  let validandoSesion = $state(false);
  let accionActual = $state(''), editando = $state(false);
  let pasos = $state<string[]>([]);
  const listaBloqueada = $derived(ocupado || aplicando || vozOcupada || dictando);
  $effect(() => { if (listaBloqueada && renombrandoId) renombrandoId = null; });
  let estadoCoordinador = $state<Estado>('reposo'), textoCoordinador = $state('Coordinador disponible');
  const estado: Estado = $derived(error ? 'error' : comprobando || (ocupado && validandoSesion) ? 'comprobando' : ocupado ? 'pensando' : aplicando ? 'ejecutando' : editando && mensaje.trim() ? 'leyendo' : respuesta?.acciones.length && !aplicada ? 'esperando' : respuesta ? 'listo' : 'reposo');
  const etiqueta = $derived(error ? error : estado === 'comprobando' ? 'Comprobando sesión…' : ocupado ? 'Pensando…' : aplicando ? accionActual : estado === 'leyendo' ? 'Leyendo tu mensaje' : estado === 'esperando' ? 'Revisa la propuesta' : aplicada ? 'Acciones aplicadas' : respuesta ? 'Respuesta lista' : 'Disponible');
  const estadoPanda = $derived(coordinando ? estadoCoordinador : estado);
  const etiquetaPanda = $derived(coordinando ? textoCoordinador : etiqueta);
  const orbe = $derived(estadoOrbe({
    estado: estadoPanda, ultimaActividad: dictando ? 'dictado' : !coordinando && aplicando ? 'herramienta' : undefined,
    hayBorrador: !coordinando && !!borrador && !formulario,
    yaRespondio: !coordinando && mensajes.at(-1)?.rol === 'asistente',
  }));
  const ultimoUsuario = $derived.by(() => {
    for (let i = mensajes.length - 1; i >= 0; i--) {
      if (mensajes[i].rol === 'usuario') return mensajes[i].texto;
    }
    return '';
  });
  const estadoPropuesta = $derived({
    aplicando,
    aplicada,
    interrumpida,
    descartada,
    pasosCompletados: pasos.length,
  });
  const avisoSesion = $derived(estadoAvisoSesion({ comprobando, ocupado, hayProveedor: !!proveedor, error, avisoFoco }));
  $effect(() => {
    const actual = estadoPanda, texto = etiquetaPanda, contenido = coordinando ? undefined : respuesta?.texto;
    untrack(() => alEstado(actual, texto, contenido));
  });
  const resultados = $derived(busqueda ? [
    ...proyectos.lista.filter(p => p.nombre.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(p => ({ nombre: p.nombre, abrir: () => irProyecto(p.id) })),
    ...tareasVisibles().filter(t => t.titulo.toLocaleLowerCase('es').includes(busqueda.toLocaleLowerCase('es'))).slice(0, 20).map(t => ({ nombre: t.titulo, abrir: () => irTarea(t.proyecto.id, t.id) })),
  ] : []);

  function capturar() {
    const ps = proyectos.lista.slice(0, 100).map(p => ({ id: p.id, nombre: p.nombre.slice(0, 70) }));
    const ts = tareasVisibles().slice(0, 100).map(t => ({ id: t.id, proyecto: t.proyecto.id, nombre: t.titulo.slice(0, 70), estado: t.estado }));
    const contexto: Contexto = { proyectos: ps.map(p => p.nombre), tareas: ts.map(t => ({ nombre: t.nombre, estado: t.estado })), ventanas: [] };
    return { ps, ts, contexto };
  }
  function leerCuentaPropia() {
    try { return localStorage.getItem(CLAVE_CUENTA_CONVERSAR) ?? ''; } catch { return ''; }
  }
  async function cargarCuentas() {
    return opcionesCuenta(await servicioCuentas.listar(), cuentaPropia);
  }
  async function buscarAlternativas(motivo: string) {
    try {
      const opciones = (await cargarCuentas()).filter(c => !c.enUso);
      if (vigente && error === motivo) alternativas = opciones;
    } catch { /* El motivo original sigue visible; la lista solo agrega opciones. */ }
  }
  async function elegirCuenta(elegida: string) {
    if (comprobando || ocupado || aplicando) return;
    try {
      cuentaPropia = cuentaParaGuardar(await servicioCuentas.listar(), elegida);
      if (cuentaPropia) localStorage.setItem(CLAVE_CUENTA_CONVERSAR, cuentaPropia);
      else localStorage.removeItem(CLAVE_CUENTA_CONVERSAR);
    } catch { cuentaPropia = elegida; }
    if (vigente) await comprobar();
  }
  async function comprobar() {
    if (comprobando || ocupado) return;
    if (document.hidden || !document.hasFocus()) {
      avisoFoco = true;
      return;
    }
    avisoFoco = false;
    const consulta = crypto.randomUUID(); id = consulta;
    comprobando = true; error = ''; alternativas = [];
    try {
      const estado = await invoke<{ proveedores: unknown; version: string; cuenta: string }>('asistente_proveedores', { id: consulta, cuenta: cuentaPropia || null });
      const lista = proveedoresValidos(estado.proveedores);
      if (!vigente || id !== consulta) return;
      proveedores = lista; version = /^[0-9.]{1,40}$/.test(estado.version) ? estado.version : ''; nombreCuenta = estado.cuenta;
      let guardado: string | null = proveedor;
      try { guardado = localStorage.getItem(clave); } catch {}
      proveedor = elegirProveedor(lista, guardado);
    } catch (e) { if (vigente && id === consulta) { proveedores = []; proveedor = ''; error = String(e); void buscarAlternativas(error); } }
    finally { if (vigente && id === consulta) { comprobando = false; id = ''; } }
  }
  function recordar() {
    try { localStorage.setItem(clave, proveedor); }
    catch { error = 'La elección se usará en esta sesión; no se pudo guardar en este equipo.'; }
  }
  function elegirHerramienta(elegido: Proveedor) {
    proveedor = elegido;
    recordar();
  }
  function cancelar() {
    if (aplicando) { interrumpida = true; error = 'Acciones pendientes canceladas. Las ya aplicadas se conservan; envía otra consulta para continuar.'; }
    turno++; aplicando = false;
    const anterior = id;
    id = ''; ocupado = false; comprobando = false;
    if (anterior && vigente) error = 'Consulta cancelada. Puedes enviar otro mensaje.';
    if (anterior) void invoke('asistente_cancelar', { id: anterior }).catch(() => { if (vigente) error = 'No se pudo cancelar la herramienta; se detendrá al vencer sus plazos locales y de consulta.'; });
  }
  async function enviarConsulta(texto: string, omitirAgregarUsuario = false) {
    if (ocupado || aplicando || comprobando || vozOcupada || !proveedor || !texto || texto.length > 1000 || document.hidden) return;
    editando = false; error = ''; alternativas = []; avisoFoco = false; respuesta = null; accionesRecientes = []; aplicada = false; interrumpida = false; descartada = false;
    borrador = null; busqueda = ''; resumen = ''; mostrarBusqueda = false; mostrarBorrador = false; pasos = [];
    captura = capturar();
    mensaje = '';
    if (!omitirAgregarUsuario) agregar('usuario', texto);
    const consulta = crypto.randomUUID(); id = consulta; ocupado = true; validandoSesion = true;
    try {
      if (!await escucha) validandoSesion = false;
      if (!vigente || id !== consulta) return;
      const valor = await invoke('asistente_consultar', { id: consulta, proveedor, cuenta: cuentaPropia || null, mensaje: texto, contexto: captura.contexto,
        objetivos: captura.ts.map(t => ({ id: t.id, proyecto: captura.ps.find(p => p.id === t.proyecto)?.nombre ?? '' })), previos: mensajesPrevios(mensajes) });
      if (vigente && id === consulta) {
        respuesta = validarRespuesta(valor, captura.contexto);
        accionesRecientes = respuesta.acciones;
        agregar('asistente', respuesta.texto);
        sugerenciaProyecto = undefined;
      }
    } catch (e) { if (vigente && id === consulta) { error = String(e); mensaje = texto; if (esErrorSesion(error)) void buscarAlternativas(error); } }
    finally { if (vigente && id === consulta) { ocupado = false; id = ''; } }
  }
  async function consultar(e?: SubmitEvent) {
    e?.preventDefault();
    if (mensaje.length > 1000) return;
    await enviarConsulta(mensaje.trim(), false);
  }
  function reintentar() {
    const texto = ultimoUsuario || mensaje.trim();
    if (!texto) return;
    const yaAgregado = mensajes.at(-1)?.rol === 'usuario' && mensajes.at(-1)?.texto === texto;
    void enviarConsulta(texto, yaAgregado);
  }
  function descartar() {
    if (!respuesta || aplicando || aplicada || interrumpida) return;
    descartada = true;
    respuesta = { ...respuesta, acciones: [] };
  }
  function destinoVigente(a: Accion) {
    if (a.tipo === 'proyecto' || a.tipo === 'borrador') return proyectos.lista.some(p => p.id === captura.ps[a.proyecto]?.id);
    if (a.tipo === 'tarea') return tareasVisibles().some(t => t.id === captura.ts[a.tarea]?.id && t.proyecto.id === captura.ts[a.tarea]?.proyecto);
    return true;
  }
  async function aplicar() {
    if (!respuesta || aplicada || aplicando || interrumpida) return;
    const actual = ++turno;
    const disponible = () => vigente && turno === actual;
    aplicando = true; error = ''; accionActual = '';
    try {
      validarRespuesta(respuesta, captura.contexto);
      if (respuesta.acciones.some(a => !destinoVigente(a))) throw new Error('La app cambió desde la consulta. Envía el mensaje de nuevo para actualizar los destinos.');
      aplicada = await aplicarAcciones(respuesta.acciones, disponible, a => {
        if (!destinoVigente(a)) throw new Error('Un destino se cerró durante la propuesta. Envía el mensaje de nuevo.');
        ejecutar(a);
        pasos = [...pasos, describir(a, captura.contexto)];
      }, (a, i) => { accionActual = `${i + 1}/${respuesta!.acciones.length} · ${describir(a, captura.contexto)}`; });
      if (!aplicada && actual === turno) { interrumpida = true; error = 'Se detuvieron las acciones pendientes. Las ya aplicadas se conservan; envía otra consulta.'; }
    } catch (e) { interrumpida = true; error = String(e); }
    finally { if (actual === turno) aplicando = false; }
  }
  function ejecutar(a: Accion) {
    switch (a.tipo) {
      case 'vista': irSeccion(a.vista === 'entradas' ? 'reuniones' : a.vista); break;
      case 'panel': irSeccion(a.panel); break;
      case 'proyecto': irProyecto(captura.ps[a.proyecto].id); break;
      case 'tarea': { const t = captura.ts[a.tarea]; abrirPestanaTarea(t.id); irTarea(t.proyecto, t.id); break; }
      case 'buscar': mostrarBusqueda = true; busqueda = a.texto; break;
      case 'tema': if (tema.actual !== (a.tema === 'claro' ? 'light' : 'dark')) cambiarTema(); break;
      case 'borrador': borrador = { proyecto: captura.ps[a.proyecto].id, titulo: a.titulo, criterio: a.criterio }; break;
      case 'resumir': resumen = resumirContexto(captura.contexto); break;
    }
  }
  onMount(() => {
    escucha = listen<{ id: string }>('asistente:pensando', e => {
      if (vigente && e.payload.id === id) validandoSesion = false;
    }).catch(() => { validandoSesion = false; return null; });
    cargarHistorial();
    const actualizarFecha = window.setInterval(() => { ahora = Date.now(); }, 60_000);
    void tick().then(() => { if (mensajeInicial) campo?.focus(); });
    void comprobar();
    return () => { window.clearInterval(actualizarFecha); vigente = false; cancelar(); void escucha.then(parar => parar?.()); };
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="panel-aplicacion vista-escritorio conversar-raiz" aria-label="Bot Quimera" onkeydown={tecla}>
  <div class="barra-conversar">
    <BarraHerramientas titulo={coordinando ? 'Coordinar' : 'Conversar'}>
      <BotonPagina
        variante="suave"
        tamano="fila"
        title={esMac ? 'Crear conversación (⌥⌘N)' : 'Crear conversación (Ctrl+Alt+N)'}
        onclick={nuevo}
        disabled={listaBloqueada}
      >Crear conversación</BotonPagina>
      {#if cerrar}<BotonPagina variante="discreto" tamano="fila" onclick={cerrar}>Cerrar</BotonPagina>{/if}
    </BarraHerramientas>
  </div>

  {#snippet listaConversaciones()}
    {#if cargandoHistorial}<CargaEscritorio mensaje="Cargando conversaciones…" desde={inicioHistorial} />
    {:else}
      <nav class="lista-chat" aria-label="Historial local" use:navegarFilas use:entrarFilas={esperaHistorial}>
        {#each gruposConversaciones as grupo (grupo.etiqueta)}
          <div class="grupo-chat">
            <SeccionPagina titulo={grupo.etiqueta}>
              <div class="filas-grupo">
                {#each grupo.chats as chat (chat.id)}
                  {@const ultimo = chat.mensajes.at(-1)!}
                  {@const proyecto = proyectos.lista.find(p => p.id === chat.proyecto)}
                  {@const titulo = tituloConversacion(chat)}
                  {@const seleccionada = chat.id === seleccion && !coordinando}
                  {#if renombrandoId === chat.id}
                    <div class="ficha-chat editando-titulo" aria-current={seleccionada ? 'true' : undefined}>
                      <span class="fila-principal">
                        <span class="resumen-ficha">
                          <input
                            class="campo-titulo"
                            type="text"
                            maxlength={MAX_TITULO_CONVERSACION}
                            aria-label="Renombrar conversación"
                            bind:this={campoTitulo}
                            bind:value={tituloEditado}
                            onkeydown={teclaTitulo}
                            onblur={() => guardarRenombrar(false)}
                          />
                        </span>
                        <small class="proyecto-chat">{#if proyecto && !coordinando}<span class="nombre-proyecto" title={proyecto.nombre}>{proyecto.nombre}</span><span aria-hidden="true">·</span>{/if}<time datetime={new Date(ultimo.fecha).toISOString()} title={fecha.format(ultimo.fecha)}>{fechaRelativa(ultimo.fecha, ahora)}</time></small>
                      </span>
                    </div>
                  {:else}
                    <button class="ficha-chat" data-fila data-chat-id={chat.id}
                      aria-current={seleccionada ? 'true' : undefined}
                      disabled={listaBloqueada}
                      onclick={evento => elegirConversacion(chat.id, evento)}
                      ondblclick={e => { if ((e.target as HTMLElement)?.closest('strong')) iniciarRenombrar(chat); }}
                      onkeydown={e => teclaFila(e, chat)}
                      oncontextmenu={e => menuConversacion(e, chat)}>
                      <span class="fila-principal">
                        <span class="resumen-ficha">
                          <strong title={titulo}>{titulo}</strong>
                        </span>
                        <small class="proyecto-chat">{#if proyecto && !coordinando}<span class="nombre-proyecto" title={proyecto.nombre}>{proyecto.nombre}</span><span aria-hidden="true">·</span>{/if}<time datetime={new Date(ultimo.fecha).toISOString()} title={fecha.format(ultimo.fecha)}>{fechaRelativa(ultimo.fecha, ahora)}</time></small>
                      </span>
                    </button>
                  {/if}
                {/each}
              </div>
            </SeccionPagina>
          </div>
        {/each}
      </nav>
    {/if}
  {/snippet}
  <div class="division-conversar" class:con-lateral={mostrarLateral} data-momento-contenido>
    {#if mostrarLateral}
      <aside class="lateral-conversar" aria-label="Conversaciones guardadas" bind:this={barraConversaciones}>
        {@render listaConversaciones()}
      </aside>
    {/if}
    <div class="detalle" bind:this={detalle} class:portada={!coordinando && portada}>
      {#if coordinadorVisitado || coordinando}
        <div class="inspector-escritorio coordinador" hidden={!coordinando}>
          <LimiteVista mensaje="No se pudo abrir el coordinador.">
            {#await herramientasAsistente[0].cargar()}
              <CargaEscritorio mensaje="Cargando coordinador…" />
            {:then modulo}
              <modulo.default visible={visible && coordinando} alEscuchar={activo => { dictando = activo; }}
                alOcuparVoz={activo => { vozOcupada = activo; }}
                alEstado={(e, t) => { estadoCoordinador = e; textoCoordinador = t; }} />
            {/await}
          </LimiteVista>
        </div>
      {/if}
      {#if !coordinando}
        <Hilo
          {seleccion}
          {mensajes}
          {nuevoId}
          {portada}
          {ocupado}
          {validandoSesion}
          {orbe}
          accionesPropuesta={accionesRecientes}
          contexto={captura.contexto}
          {estadoPropuesta}
          {error}
          hayProveedor={!!proveedor}
          puedeReintentar={!!(ultimoUsuario || mensaje.trim())}
          deshabilitarAcciones={ocupado || aplicando || comprobando || vozOcupada}
          alAplicar={aplicar}
          alDescartar={descartar}
          alReintentar={reintentar}
          alComprobarSesion={comprobar}
          cuentas={alternativas}
          alElegirCuenta={elegirCuenta}
        >
          {#snippet encabezado()}
            {#if errorLectura || errorGuardado}
              <EstadoVacio tipo="error" titulo={errorLectura || 'Hay mensajes sin guardar'}>
                <button class="control-vista" onclick={errorLectura ? cargarHistorial : guardarHistorial}>Reintentar</button>
              </EstadoVacio>
            {/if}
          {/snippet}
          {#snippet vacio()}
            {#if portada}
              <VacioConversar {orbe} />
            {/if}
          {/snippet}
          {#snippet complemento()}
            {#if resumen}<p class="resultado" role="status">{resumen}</p>{/if}
            {#if mostrarBusqueda}
              <div class="resultado">
                <label>Buscar por nombre <input type="search" class="control-vista" bind:this={buscarCampo} bind:value={busqueda} /></label>
                {#if busqueda.trim()}
                  <nav aria-label="Resultados de búsqueda" use:navegarFilas>
                    {#each resultados as r}<button class="fila-escritorio" data-fila type="button" onclick={r.abrir}>{r.nombre}</button>
                    {:else}<p>No hay coincidencias en los proyectos y tareas cargados.</p>{/each}
                  </nav>
                {/if}
              </div>
            {/if}
            {#if mostrarBorrador}
              <div class="resultado">
                <h3>Proyecto de la tarea</h3>
                <nav aria-label="Proyectos para la tarea" use:navegarFilas>
                  {#each proyectos.lista as p (p.id)}
                    <button class="fila-escritorio" data-fila onclick={() => { borrador = { proyecto: p.id, titulo: '', criterio: '' }; mostrarBorrador = false; formulario = true; }}>{p.nombre}</button>
                  {/each}
                </nav>
              </div>
            {/if}
            {#if borrador && !formulario && borrador.titulo}
              <div class="resultado">
                <h3>Borrador de tarea</h3>
                <label>Título<input class="control-vista" bind:value={borrador.titulo} maxlength="200" /></label>
                <label>Criterio<textarea bind:value={borrador.criterio} maxlength="3000" rows="3"></textarea></label>
                <button class="control-vista" type="button" onclick={() => formulario = true} disabled={!borrador.titulo.trim()}>Revisar en Nueva tarea</button>
              </div>
            {/if}
          {/snippet}
        </Hilo>
        <CompositorConversar
          bind:mensaje
          bind:campo
          {visible}
          {portada}
          {ocupado}
          {aplicando}
          {comprobando}
          {vozOcupada}
          {proveedores}
          {proveedor}
          {version}
          {nombreCuenta}
          {cargarCuentas}
          alElegirCuenta={elegirCuenta}
          {avisoSesion}
          {sugerencias}
          hayProyectos={proyectos.lista.length > 0}
          alEnviar={consultar}
          alCancelar={cancelar}
          alElegirProveedor={elegirHerramienta}
          alComprobar={comprobar}
          alEditando={activo => { editando = activo; }}
          alEscuchar={activo => { dictando = activo; }}
          alOcuparVoz={activo => { vozOcupada = activo; }}
          alElegirSugerencia={sugerencia => {
            mensaje = sugerencia.texto;
            sugerenciaProyecto = sugerencia.proyecto ? { proyecto: sugerencia.proyecto, texto: sugerencia.texto } : undefined;
            campo?.focus();
          }}
          alBuscar={sugerirBusqueda}
          alResumir={() => { captura = capturar(); ejecutar({ tipo: 'resumir' }); }}
          alPreparar={sugerirBorrador}
        />
      {/if}
    </div>
  </div>
</section>

{#if formulario && borrador}
  {#await import('$lib/layout/NuevaTarea.svelte')}
    <span class="estado-escritorio" role="status">Abriendo Nueva tarea…</span>
  {:then modulo}
    <modulo.default abierto={true} proyectoInicial={borrador.proyecto} tituloInicial={borrador.titulo} criterioInicial={borrador.criterio} alCerrar={() => { formulario = false; campo?.focus(); }} />
  {:catch}
    <EstadoVacio tipo="error" titulo="No se pudo abrir Nueva tarea"><button class="control-vista" onclick={() => formulario = false}>Volver</button></EstadoVacio>
  {/await}
{/if}

<style>
  .conversar-raiz {
    background: var(--hoy-fondo);
    color: var(--txt);
    container-type: inline-size;
  }
  .barra-conversar :global(.barra-herramientas),
  .barra-conversar :global(header) {
    background: var(--hoy-fondo);
    border-bottom: 0;
  }
  .division-conversar {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    min-width: 0;
    min-height: 0;
  }
  .division-conversar.con-lateral {
    grid-template-columns: clamp(220px, 24%, 290px) minmax(0, 1fr);
  }
  @container (max-width: 720px) {
    .division-conversar.con-lateral {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto minmax(0, 1fr);
    }
    .lateral-conversar {
      max-height: 11rem;
      padding-block-end: 8px;
    }
  }
  .lateral-conversar {
    overflow: auto;
    min-width: 0;
    min-height: 0;
    padding: 8px 10px 20px 14px;
    border: 0;
    background: transparent;
  }
  .lista-chat {
    display: grid;
    gap: 18px;
  }
  .grupo-chat :global(header) {
    margin-bottom: 4px;
    padding-inline: 10px;
  }
  .grupo-chat :global(h2) {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--txt3);
    font-family: var(--sans);
  }
  .filas-grupo {
    display: grid;
    gap: 2px;
  }
  .detalle {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    container-type: inline-size;
  }
  .portada {
    justify-content: safe center;
    overflow: auto;
    padding-bottom: clamp(12px, 5vh, 52px);
  }
  .coordinador { flex: 1; }
  .fila-principal { display: grid; gap: 3px; width: 100%; min-width: 0; }
  .ficha-chat {
    display: flex;
    width: 100%;
    border: 0;
    border-radius: 10px;
    padding: 8px 10px;
    background: transparent !important;
    color: var(--txt);
    text-align: start;
    cursor: pointer;
  }
  .ficha-chat:hover:not(:disabled) {
    background: var(--hoy-fila) !important;
  }
  .ficha-chat[aria-current='true'] {
    background: var(--hoy-suave) !important;
    color: var(--hoy-titulo);
  }
  .ficha-chat:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: -2px;
  }
  .ficha-chat:disabled { opacity: 0.6; cursor: default; }
  :global(:root[data-ventana-inactiva]) .ficha-chat[aria-current='true'] {
    background: var(--hoy-fila) !important;
    color: var(--txt2);
  }
  .editando-titulo { background: var(--hoy-fila); }
  .editando-titulo[aria-current='true'] { background: var(--hoy-suave); }
  .campo-titulo {
    flex: 1;
    min-width: 0;
    width: 100%;
    height: 24px;
    padding: 0 6px;
    border: 0;
    border-radius: 6px;
    background: var(--hoy-fondo);
    color: var(--hoy-titulo);
    font-weight: 600;
    outline: 2px solid var(--hoy-titulo);
  }
  .resumen-ficha { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; min-width: 0; }
  .resumen-ficha strong {
    font-size: 14px;
    font-weight: 500;
    line-height: 1.3;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ficha-chat[aria-current='true'] .resumen-ficha strong { font-weight: 600; }
  .proyecto-chat time { flex: none; font-variant-numeric: tabular-nums; }
  .nombre-proyecto { overflow: hidden; text-overflow: ellipsis; }
  .proyecto-chat {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    color: var(--txt3);
    font-size: 12px;
    white-space: nowrap;
  }
  p { margin: 0; line-height: 1.5; overflow-wrap: anywhere; }
  .resultado h3 { margin: 0; font: 700 17px var(--titulo); color: var(--hoy-titulo); }
  .resultado {
    display: grid;
    justify-items: start;
    gap: 8px;
    width: 100%;
    max-width: 72ch;
    margin: 16px auto;
    padding: 12px 0;
    border: 0;
  }
  textarea {
    width: 100%;
    min-width: 0;
    min-height: 36px;
    padding: 8px 10px;
    border: 0;
    border-radius: 10px;
    background: var(--hoy-fila);
    color: var(--txt);
    font: inherit;
    line-height: 1.5;
    resize: vertical;
  }
  label { display: grid; gap: 4px; width: 100%; font-size: 14px; color: var(--txt2); }
</style>
