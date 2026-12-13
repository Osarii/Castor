<script lang="ts">
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import { fechaRelativa, sugerenciasConversar } from './conversarPaginaModelo';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import { estadoOrbe } from '$lib/ui/orbe/orbeModelo';
  import ControlDictado from '$lib/ui/voz/ControlDictado.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { onMount, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { nav, proyectos, tareasVisibles, irProyecto, irTarea, irSeccion, abrirPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import { elegirProveedor, proveedoresValidos, validarRespuesta, describir, resumirContexto, type Proveedor, type Respuesta, type Contexto, type Accion, type Estado } from './modelo';
  import Icono from '$lib/ui/Icono.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { navegarFilas, navegarPestanas } from '$lib/ui/listaEscritorio';
  import { alternarMovimiento, aparecer, duraciones, relleno, segmentado } from '$lib/ui/movimiento';
  import { agregarMensaje, leerConversaciones, recuperarConversaciones, tituloConversacion, type ConversacionBot, type MensajeBot } from './conversacionModelo';
  import TextoRespuesta from './TextoRespuesta.svelte';
  import { aplicarAcciones } from './orbe';
  import { herramientasAsistente } from '$lib/modulos/registro';

  let { cerrar, alEstado = () => {}, mensajeInicial = '', historial = 'local', visible = true, solicitud = '', alRecibirSolicitud }: {
    cerrar?: () => void; alEstado?: (estado: Estado, texto: string, respuesta?: string) => void;
    mensajeInicial?: string; historial?: string; visible?: boolean; solicitud?: string; alRecibirSolicitud?: () => void;
  } = $props();
  const claveHistorial = untrack(() => `quimera-bot-historial-v1:${historial}`);
  let conversaciones = $state.raw<ConversacionBot[]>([]);
  let seleccion = $state<string>(crypto.randomUUID()), nuevoId = '';
  let cargandoHistorial = $state(true), errorLectura = $state(''), errorGuardado = $state(false), pendiente = false;
  let sugerenciaProyecto: { proyecto: string; texto: string } | undefined;
  let dictando = $state(false), vozOcupada = $state(false);
  let ahora = $state(Date.now());
  let proveedorComprobado = $state(false);
  let conPuntero = $state(false);
  let zona = $state<HTMLDivElement>(), buscarCampo = $state<HTMLInputElement>();
  let barraConversaciones = $state<HTMLElement>();
  let mostrarBusqueda = $state(false), mostrarBorrador = $state(false);
  const mensajes = $derived(conversaciones.find(chat => chat.id === seleccion)?.mensajes ?? []);
  const sugerencias = $derived(sugerenciasConversar(proyectos.lista, tareasVisibles(), nav.proyecto ?? undefined));
  const fundido = { vars: { opacidad: 0 }, dur: duraciones.control, habilitado: () => conPuntero };
  const hora = new Intl.DateTimeFormat('es-CR', { timeStyle: 'short' });
  const fecha = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });

  function cargarHistorial() {
    try {
      const guardadas = leerConversaciones(localStorage.getItem(claveHistorial) ?? '[]');
      conversaciones = recuperarConversaciones(guardadas, conversaciones);
      errorLectura = '';
      if (!mensaje && !mensajes.length && !pendiente && guardadas.length) seleccion = guardadas[0].id;
      if (pendiente) guardarHistorial();
    } catch { errorLectura = 'No se pudo leer el historial guardado en este equipo.'; }
    finally { cargandoHistorial = false; }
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
    void tick().then(bajar);
  }
  function bajar() { if (zona) zona.scrollTop = zona.scrollHeight; }
  function entrarMensaje(nodo: HTMLElement, id: string) {
    if (id !== nuevoId) return;
    nuevoId = '';
    return aparecer(nodo, { vars: { opacidad: 0, y: 4 }, dur: .18, fundirReducido: true });
  }
  function seleccionar(id: string, puntero = false) {
    if (ocupado || aplicando || vozOcupada || id === seleccion) return;
    conPuntero = puntero; seleccion = id; nuevoId = ''; coordinando = false;
    mensaje = ''; sugerenciaProyecto = undefined; respuesta = null; aplicada = false; interrumpida = false; pasos = [];
    resumen = ''; busqueda = ''; mostrarBusqueda = false; mostrarBorrador = false; borrador = null; error = '';
    void tick().then(bajar);
  }
  async function elegirConversacion(id: string, evento: MouseEvent) {
    const recuperarFoco = coordinando && evento.detail === 0;
    if (id === seleccion) {
      conPuntero = evento.detail > 0;
      coordinando = false;
    } else seleccionar(id, evento.detail > 0);
    if (recuperarFoco) {
      await tick();
      barraConversaciones?.querySelector<HTMLButtonElement>('[aria-current="true"]')?.focus();
    }
  }
  function nuevo() {
    seleccionar(crypto.randomUUID());
    void tick().then(() => campo?.focus());
  }
  $effect(() => {
    if (!visible || !solicitud || ocupado || aplicando || vozOcupada || formulario || cargandoHistorial) return;
    const texto = solicitud;
    untrack(() => {
      nuevo();
      mensaje = texto;
      alRecibirSolicitud?.();
    });
  });
  function borrarConversacion() {
    if (!mensajes.length || ocupado || aplicando || vozOcupada || errorLectura || !window.confirm('¿Borrar esta conversación de este equipo?')) return;
    const antes = conversaciones;
    conversaciones = conversaciones.filter(chat => chat.id !== seleccion);
    pendiente = true; guardarHistorial();
    if (errorGuardado) { conversaciones = antes; return; }
    seleccionar(conversaciones[0]?.id ?? crypto.randomUUID());
    void tick().then(() => campo?.focus());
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
    } else if (e.metaKey && !e.altKey && !e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === 'n' && !ocupado && !aplicando && !vozOcupada) {
      e.preventDefault(); nuevo();
    }
  }
  let aplicando = $state(false), interrumpida = $state(false), turno = 0;
  const clave = 'quimera-asistente-proveedor-v1';
  let proveedores = $state<Proveedor[]>([]), proveedor = $state<Proveedor | ''>('');
  let version = $state('');
  // El borrador se copia una vez; abrir el asistente nunca lo envía.
  let comprobando = $state(false), ocupado = $state(false), error = $state(''), mensaje = $state(untrack(() => mensajeInicial));
  let respuesta = $state<Respuesta | null>(null), aplicada = $state(false), campo = $state<HTMLTextAreaElement>();
  let captura = $state.raw(capturar());
  let borrador = $state<{ proyecto: string; titulo: string; criterio: string } | null>(null);
  let formulario = $state(false), busqueda = $state(''), resumen = $state('');
  const portada = $derived(!mensajes.length && !cargandoHistorial && !errorLectura && !errorGuardado &&
    !resumen && !mostrarBusqueda && !mostrarBorrador && !borrador);
  let id = '', vigente = true;
  let escucha: Promise<UnlistenFn | null>;
  let validandoSesion = $state(false);
  let accionActual = $state(''), editando = $state(false);
  let pasos = $state<string[]>([]);
  let coordinando = $state(false);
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
  async function comprobar() {
    if (comprobando || ocupado || document.hidden || !document.hasFocus()) return;
    const consulta = crypto.randomUUID(); id = consulta;
    comprobando = true; proveedorComprobado = false; error = '';
    try {
      const estado = await invoke<{ proveedores: unknown; version: string }>('asistente_proveedores', { id: consulta });
      const lista = proveedoresValidos(estado.proveedores);
      if (!vigente || id !== consulta) return;
      proveedores = lista; version = /^[0-9.]{1,40}$/.test(estado.version) ? estado.version : '';
      let guardado: string | null = proveedor;
      try { guardado = localStorage.getItem(clave); } catch {}
      proveedor = elegirProveedor(lista, guardado);
    } catch (e) { if (vigente && id === consulta) { proveedores = []; proveedor = ''; error = String(e); } }
    finally { if (vigente && id === consulta) { comprobando = false; proveedorComprobado = true; id = ''; } }
  }
  function recordar() {
    try { localStorage.setItem(clave, proveedor); }
    catch { error = 'La elección se usará en esta sesión; no se pudo guardar en este equipo.'; }
  }
  function cancelar() {
    if (aplicando) { interrumpida = true; error = 'Acciones pendientes canceladas. Las ya aplicadas se conservan; envía otra consulta para continuar.'; }
    turno++; aplicando = false;
    const anterior = id;
    id = ''; ocupado = false; comprobando = false;
    if (anterior && vigente) error = 'Consulta cancelada. Puedes enviar otro mensaje.';
    if (anterior) void invoke('asistente_cancelar', { id: anterior }).catch(() => { if (vigente) error = 'No se pudo cancelar la herramienta; se detendrá al vencer sus plazos locales y de consulta.'; });
  }
  async function consultar(e?: SubmitEvent) {
    e?.preventDefault();
    if (ocupado || aplicando || comprobando || vozOcupada || !proveedor || !mensaje.trim() || mensaje.length > 1000 || document.hidden) return;
    editando = false; error = ''; respuesta = null; aplicada = false; interrumpida = false; borrador = null; busqueda = ''; resumen = ''; mostrarBusqueda = false; mostrarBorrador = false;
    pasos = [];
    captura = capturar();
    const texto = mensaje.trim();
    mensaje = '';
    agregar('usuario', texto);
    const consulta = crypto.randomUUID(); id = consulta; ocupado = true; validandoSesion = true;
    try {
      if (!await escucha) validandoSesion = false;
      if (!vigente || id !== consulta) return;
      const valor = await invoke('asistente_consultar', { id: consulta, proveedor, mensaje: texto, contexto: captura.contexto });
      if (vigente && id === consulta) {
        respuesta = validarRespuesta(valor, captura.contexto);
        agregar('asistente', respuesta.texto);
        sugerenciaProyecto = undefined;
      }
    } catch (e) { if (vigente && id === consulta) { error = String(e); mensaje = texto; } }
    finally { if (vigente && id === consulta) { ocupado = false; id = ''; } }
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
    void tick().then(() => { bajar(); if (mensajeInicial) campo?.focus(); });
    void comprobar();
    return () => { window.clearInterval(actualizarFecha); vigente = false; cancelar(); void escucha.then(parar => parar?.()); };
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="panel-aplicacion vista-escritorio" aria-label="Bot Quimera" onkeydown={tecla}>
  <BarraHerramientas titulo="Bot Quimera">
    <span class="estado-orbe" title={etiquetaPanda}><Orbe estado={orbe} tamano={32} /></span>
    <nav class="segmentado-vista modos-bot" aria-label="Modo de Bot Quimera" use:navegarPestanas use:segmentado={coordinando}>
      <button type="button" data-fila aria-pressed={!coordinando} disabled={ocupado || aplicando || comprobando || vozOcupada}
        onclick={e => { conPuntero = e.detail > 0; coordinando = false; }}>Conversar</button>
      <button type="button" data-fila aria-pressed={coordinando} disabled={ocupado || aplicando || comprobando || vozOcupada}
        onclick={e => { conPuntero = e.detail > 0; coordinando = true; }}>Coordinar</button>
    </nav>
    <button class="control-vista" type="button" onclick={nuevo} disabled={ocupado || aplicando || vozOcupada}
      aria-keyshortcuts="Meta+N" title="Nueva conversación (⌘N)"><Icono nombre="mas" />Nueva conversación</button>
    <details class="popover-vista" use:plegable={{ popover: true }}>
      <summary class="control-vista icono-vista" aria-label="Opciones del asistente" title="Opciones del asistente"><Icono nombre="menu" /></summary>
      <div class="contenido-popover-vista">
        <label>Herramienta de IA
          <select class="control-vista" bind:value={proveedor} onchange={recordar} disabled={ocupado || aplicando || comprobando || !proveedores.length}>
            {#if !proveedores.length}<option value="">{comprobando ? 'Comprobando sesiones…' : 'No disponible'}</option>{/if}
            {#each proveedores as p}<option value={p}>{p === 'claude' ? `Claude Code ${version}`.trim() : 'Codex'}</option>{/each}
          </select>
        </label>
        <button class="control-vista" type="button" onclick={comprobar} disabled={comprobando || ocupado || aplicando}>Comprobar sesión</button>
        <button class="control-vista" type="button" disabled={!mensajes.length || ocupado || aplicando || !!errorLectura}
          onclick={borrarConversacion}>Borrar conversación</button>
      </div>
    </details>
    {#if !coordinando && !mensajes.length}
      <details class="popover-vista" use:plegable={{ popover: true }}>
        <summary class="control-vista">Acciones rápidas</summary>
        <div class="contenido-popover-vista">
                  <nav aria-label="Acciones rápidas" use:navegarFilas>
                    <button class="control-vista" data-fila data-cierra-popover onclick={() => ejecutar({ tipo: 'vista', vista: 'proyectos' })}><Icono nombre="maletin" />Abrir proyectos</button>
                    <button class="control-vista" data-fila onclick={e => { e.currentTarget.closest("details")?.removeAttribute("open"); sugerirBusqueda(); }}><Icono nombre="buscar" />Buscar proyectos y tareas</button>
                    <button class="control-vista" data-fila data-cierra-popover onclick={() => { captura = capturar(); ejecutar({ tipo: 'resumir' }); }}><Icono nombre="panel" />Resumir el trabajo visible</button>
                    {#if proyectos.lista.length}
                      <button class="control-vista" data-fila onclick={e => { e.currentTarget.closest("details")?.removeAttribute("open"); sugerirBorrador(); }}><Icono nombre="mas" />Preparar una tarea</button>
                    {/if}
                  </nav>
        </div>
      </details>
    {/if}
    {#if cerrar}<button class="control-vista" onclick={cerrar}>Cerrar</button>{/if}
  </BarraHerramientas>



  {#snippet listaConversaciones()}
      {#if cargandoHistorial}<CargaEscritorio mensaje="Cargando conversaciones…" />{/if}
      <nav class="tarjetas-chat" aria-label="Historial local" use:navegarFilas>
        {#each conversaciones as chat (chat.id)}
          {@const ultimo = chat.mensajes.at(-1)!}
          {@const proyecto = proyectos.lista.find(p => p.id === chat.proyecto)}
          <button class="fila-escritorio ficha-chat" data-fila aria-current={chat.id === seleccion && !coordinando ? 'true' : undefined}
            disabled={ocupado || aplicando || vozOcupada}
            onclick={evento => elegirConversacion(chat.id, evento)}>
            <span class="fila-principal">
              <span class="resumen-ficha"><strong title={tituloConversacion(chat)}>{tituloConversacion(chat)}</strong>
                <time datetime={new Date(ultimo.fecha).toISOString()} title={fecha.format(ultimo.fecha)}>{fechaRelativa(ultimo.fecha, ahora)}</time>
              </span>
              {#if !coordinando}
                <span class="extracto" title={ultimo.texto}>{ultimo.texto.trim().replace(/\s+/g, ' ')}</span>
                {#if proyecto}<small class="proyecto-chat"><Icono nombre="maletin" tamano={13} />{proyecto.nombre}</small>{/if}
              {/if}
            </span>
          </button>
        {/each}
      </nav>
  {/snippet}
  <div class="division-escritorio con-categorias" class:conversar={!coordinando} data-momento-contenido>
    <aside class="lateral-escritorio" aria-label="Conversaciones guardadas" bind:this={barraConversaciones}>
      <h3 class="titulo-lista-escritorio">Conversaciones</h3>
      {@render listaConversaciones()}
      {#if !conversaciones.length && !cargandoHistorial && !errorLectura}<p class="estado-escritorio">Sin conversaciones guardadas</p>{/if}
    </aside>
    <div class="detalle" class:portada={!coordinando && portada}>
      {#if coordinando}
        <div class="inspector-escritorio coordinador" in:alternarMovimiento={fundido}>
          {#await herramientasAsistente[0].cargar()}
            <CargaEscritorio mensaje="Abriendo coordinador…" />
          {:then modulo}
            <modulo.default {visible} alEscuchar={activo => { dictando = activo; }}
              alOcuparVoz={activo => { vozOcupada = activo; }}
              alEstado={(e, t) => { estadoCoordinador = e; textoCoordinador = t; }} />
          {:catch}
            <EstadoVacio tipo="error" titulo="No se pudo abrir el coordinador">
              <button class="control-vista" onclick={() => coordinando = false}>Volver a conversaciones</button>
            </EstadoVacio>
          {/await}
        </div>
      {:else}
        <div class="mensajes" bind:this={zona}>
          {#if errorLectura || errorGuardado}
            <EstadoVacio tipo="error" titulo={errorLectura || 'Hay mensajes sin guardar'}>
              <button class="control-vista" onclick={errorLectura ? cargarHistorial : guardarHistorial}>Reintentar</button>
            </EstadoVacio>
          {/if}
          {#key seleccion}
            <div class="transcripcion" role="log" aria-label="Mensajes" in:alternarMovimiento={fundido}>
              {#each mensajes as m (m.id)}
                <article class="mensaje" class:usuario={m.rol === 'usuario'} use:entrarMensaje={m.id}>
                  {#if m.rol === 'asistente'}<Orbe estado="listo" tamano={32} decorativo fijo />{/if}
                  <div class="burbuja">
                    <header>{m.rol === 'usuario' ? 'Tú' : 'Bot Quimera'} <time datetime={new Date(m.fecha).toISOString()}>{hora.format(m.fecha)}</time></header>
                    <TextoRespuesta texto={m.texto} />
                  </div>
                </article>
              {:else}
                {#if portada}
                  <div class="vacio-conversacion">
                    <Orbe estado={orbe} tamano={64} decorativo />
                    <h3>Hola, soy Quimera</h3>
                    <p>¿En qué te ayudo con tus proyectos?</p>
                  </div>
                {/if}
              {/each}
            </div>
          {/key}
          {#if ocupado || aplicando}
            <div class="turno" role="status"><Orbe estado={orbe} tamano={20} decorativo />{etiqueta}</div>
          {/if}
          {#if respuesta?.acciones.length}
            <div class="propuesta">
              <h3>Propuesta</h3>
              <ol>{#each respuesta.acciones as a}<li>{describir(a, captura.contexto)}</li>{/each}</ol>
              <button class="control-vista" type="button" onclick={aplicar} disabled={aplicada || aplicando || interrumpida}>
                {aplicando ? 'Aplicando acciones…' : aplicada ? 'Propuesta aplicada' : interrumpida ? 'Propuesta interrumpida' : 'Confirmar y aplicar propuesta'}
              </button>
            </div>
          {/if}
          {#if pasos.length || aplicando}
            <details class="pasos" use:plegable>
              <summary><Icono nombre="herramienta" tamano={14} />Pasos de herramienta · {aplicando ? 'En curso' : interrumpida ? 'Interrumpidos' : 'Completados'}</summary>
              <ol aria-label="Pasos de herramienta">
                {#each pasos as paso}<li><Icono nombre="check" tamano={14} />{paso} · Completado</li>{/each}
                {#if aplicando && accionActual}<li>{accionActual} · En curso</li>{/if}
              </ol>
            </details>
          {/if}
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
        </div>
        <footer>
          {#if comprobando && !ocupado}
            <p class="estado-escritorio" role="status">Comprobando sesión de IA…</p>
          {:else if error || !proveedor}
            <div class="estado-proveedor">
              <p class="estado-escritorio" role={error ? 'alert' : 'status'}>
                {error || (proveedorComprobado ? 'No hay una sesión de IA disponible.' : 'Comprueba tu sesión de IA para enviar un mensaje.')}
              </p>
              {#if !proveedor}<button class="control-vista" onclick={comprobar}>{error || proveedorComprobado ? 'Reintentar' : 'Comprobar sesión'}</button>{/if}
            </div>
          {/if}
          <form class="compositor" aria-label="Enviar mensaje" onsubmit={consultar}>
            <textarea bind:this={campo} bind:value={mensaje} onfocus={() => editando = true} oninput={() => editando = true}
              onblur={() => editando = false} onkeydown={e => {
                if (e.key === 'Enter' && !e.isComposing && !e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey) {
                  e.preventDefault(); void consultar();
                }
              }} rows={portada ? 2 : 1} maxlength="1000" placeholder="Mensaje para Quimera" aria-label="Mensaje para Quimera" readonly={ocupado || aplicando}></textarea>
            {#if visible}
              <ControlDictado deshabilitado={ocupado || aplicando} alEscuchar={activo => { dictando = activo; }}
                alOcupar={activo => { vozOcupada = activo; }} alTexto={dictado => {
                  mensaje = [mensaje.trimEnd(), dictado].filter(Boolean).join(' ');
                  campo?.focus();
                }} />
            {/if}
            {#if ocupado || aplicando}
              <button class="control-vista" type="button" onclick={cancelar}>Detener</button>
            {:else}
              <button class="control-vista primaria-vista icono-vista" type="submit" use:relleno aria-label="Enviar mensaje"
                title="Enviar consulta y usar cuota" disabled={comprobando || vozOcupada || !proveedor || !mensaje.trim() || mensaje.length > 1000}><EtiquetaRodante><Icono nombre="enviar" /></EtiquetaRodante></button>
            {/if}
          </form>
          {#if mensaje.length > 1000}<p class="estado-escritorio" role="status">Acorta el mensaje a 1 000 caracteres antes de enviarlo.</p>{/if}
          {#if portada && sugerencias.length}
            <nav class="sugerencias" aria-label="Sugerencias de tus proyectos y tareas" use:navegarFilas>
              {#each sugerencias as sugerencia}
                <button type="button" class="control-vista" data-fila disabled={vozOcupada || !!mensaje.trim()}
                  onclick={() => {
                    mensaje = sugerencia.texto;
                    sugerenciaProyecto = sugerencia.proyecto ? { proyecto: sugerencia.proyecto, texto: sugerencia.texto } : undefined;
                    campo?.focus();
                  }}>
                  <Icono nombre={sugerencia.proyecto ? 'maletin' : 'onda'} tamano={14} />{sugerencia.texto}
                </button>
              {/each}
            </nav>
          {/if}
          {#if !cargandoHistorial && !errorLectura}
            <ComoFunciona><p>El historial se guarda en este equipo. La consulta usa tu suscripción y envía el mensaje actual con los nombres y estados visibles de proyectos y tareas. El dictado se transcribe en este equipo y queda en el borrador hasta que lo envíes.</p></ComoFunciona>
          {/if}
        </footer>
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
  .division-escritorio.conversar { grid-template-columns:clamp(205px, 25%, 300px) minmax(0, 1fr); }
  .portada { justify-content:safe center; overflow:auto; background:radial-gradient(ellipse at 50% 36%, color-mix(in srgb, var(--pri) 8%, transparent), transparent 55%); }
  .portada .mensajes { flex:none; overflow:visible; padding-block:0 8px; scrollbar-gutter:auto; }
  .portada footer { width:min(100%, 41rem); align-self:center; border:0; padding:12px 22px; }
  .vacio-conversacion { display:grid; justify-items:center; gap:6px; text-align:center; padding-block:18px 6px; }
  .vacio-conversacion h3 { font-size:clamp(18px, 2vw, 25px); letter-spacing:-.035em; }
  .vacio-conversacion p { font-size:var(--f-sec); color:var(--txt2); }
  .sugerencias { display:flex; flex-wrap:wrap; justify-content:center; gap:6px; padding-block:12px; }
  .sugerencias button { border-radius:999px; white-space:normal; text-align:start; font-size:var(--f-sec); }
  .portada .compositor { border-radius:16px; padding:10px; background:var(--panel); box-shadow:0 8px 26px rgb(0 0 0 / .10); }
  .contenido-popover-vista nav { display:grid; gap:4px; }
  @container aplicacion (max-width:560px) { .division-escritorio.conversar { grid-template-columns:minmax(0, 1fr); grid-template-rows:auto minmax(0, 1fr); } .conversar .lateral-escritorio { max-height:8rem; } }
  .detalle { display:flex; flex-direction:column; min-width:0; min-height:0; }
  .estado-orbe { display:inline-flex; }
  .modos-bot button:focus-visible { outline:2px solid var(--focus-line); outline-offset:-2px; }
  .modos-bot button:disabled { cursor:not-allowed; }
  .coordinador { flex:1; }
  .lateral-escritorio { padding-block-end:10px; }
  .fila-principal { display:grid; gap:3px; width:100%; min-width:0; }
  .conversar .tarjetas-chat { display:grid; gap:5px; padding:2px 6px; }
  .conversar .ficha-chat { border:1px solid var(--linea); border-radius:var(--r-control); padding:8px 10px; text-align:start; align-items:start; }
  .conversar .ficha-chat[aria-current='true'] { border-color:color-mix(in srgb, var(--pri) 55%, var(--linea)); }
  .resumen-ficha { display:flex; align-items:baseline; justify-content:space-between; gap:6px; min-width:0; }
  .resumen-ficha time,.extracto,.proyecto-chat { color:var(--txt2); font-size:var(--f-sec); }
  .resumen-ficha time { white-space:nowrap; }
  .extracto,.proyecto-chat { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .proyecto-chat :global(svg) { vertical-align:middle; margin-inline-end:3px; color:var(--salvia-estado, var(--ok)); }
  .fila-principal strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .fila-principal small, time { font-variant-numeric:tabular-nums; }
  .mensajes { flex:1; min-height:0; overflow:auto; overscroll-behavior:contain; scrollbar-gutter:stable; padding:14px 16px; }
  .transcripcion { display:flex; flex-direction:column; gap:16px; }
  .mensaje { display:flex; align-items:flex-start; gap:6px; max-width:min(100%, 72ch); align-self:flex-start; min-width:0; }
  .burbuja { min-width:0; padding:8px 12px; border-radius:var(--r-md); background:var(--panel); border:1px solid var(--linea); }
  .mensaje.usuario { max-width:85%; align-self:flex-end; }
  .mensaje.usuario .burbuja { background:var(--hover-vista); }
  .turno { display:flex; align-items:center; gap:6px; padding:10px 0; color:var(--txt2); font-size:var(--f-sec); }
  .pasos { color:var(--txt2); font-size:var(--f-sec); border:1px solid var(--linea); border-radius:var(--r-control); padding:6px 8px; }
  .pasos summary { cursor:default; }
  .pasos :global(svg) { vertical-align:middle; margin-inline-end:4px; }
  footer > :global(details) { margin-block-start:6px; }
  .mensaje header { display:flex; align-items:baseline; gap:8px; margin-bottom:3px; color:var(--txt2); font-size:var(--f-sec); }
  h3,p { margin:0; }
  h3 { font-size:var(--f-base); }
  p { line-height:1.5; overflow-wrap:anywhere; }
  ol { margin:6px 0; padding-inline-start:22px; line-height:1.5; overflow-wrap:anywhere; }
  .propuesta,.resultado { display:grid; justify-items:start; gap:6px; margin-block:12px; padding-block:10px; border-block-start:1px solid var(--linea); }
  footer { padding:6px 12px 10px; border-top:1px solid var(--linea); }
  .estado-proveedor { display:flex; gap:6px; align-items:center; }
  .estado-proveedor p { flex:1; padding:4px 0; }
  .compositor { display:flex; align-items:flex-end; gap:6px; padding:5px 6px; border:1px solid var(--linea2); border-radius:var(--r-md); background:var(--campo); }
  .compositor:focus-within { border-color:var(--focus-line); }
  textarea { width:100%; min-width:0; min-height:32px; padding:6px; border:0; border-radius:var(--r-sm); background:var(--campo); color:var(--txt); font:inherit; line-height:1.5; resize:vertical; }
  .compositor textarea { flex:1; max-height:24vh; background:transparent; }
  .compositor .icono-vista { border-radius:50%; }
  .contenido-popover-vista { display:grid; gap:6px; justify-items:start; }
  label { display:grid; gap:4px; }
</style>
