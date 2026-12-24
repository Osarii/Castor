<script module lang="ts">
  import { crearServicioCuentasAgente, type ProveedorCuenta } from '$lib/servicios/cuentasCodex';
  import { cacheTemporal } from '$lib/util/cacheTemporal';

  const leerCuentas = cacheTemporal((id: ProveedorCuenta) => crearServicioCuentasAgente(id).listar(), 60_000);
</script>

<script lang="ts">
  import { getContext, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { consultarAccesosAgentes, consultarInstalacion, consultarModelosAgente, consultarRegistro, type EstadoAgente, type LlaveAgente, type InstalacionAgente } from '$lib/servicios/registroAgentes';
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import { ventanas } from '../cuotas/modelo';
  import { lecturasCuotas } from '../cuotas/estado';
  import { servicioCuotas } from '../cuotas/servicio';
  import { conPlazo } from '$lib/util/conPlazo';
  import { sondear } from '$lib/util/sondeo';
  import { aparecer } from '$lib/ui/movimiento';
  import { despuesDePintar } from '$lib/ui/movimiento/cuadro';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { enEscritorio, interfaz } from '$lib/shell/escritorio.svelte';
  import { aliasAgente, type estadoAgente } from '$lib/shell/armazonModelo';
  import { abreviarTokens, type FilaConsumo } from '$lib/servicios/consumo';
  import type { observarAgentes } from '../hoy/agentesActivos.svelte';
  import type { TareaProyecto } from '../hoy/hoyModelo';
  import { actividadHoy } from '../hoy/panoramaHoyModelo';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import IconoAgente from '$lib/ui/IconoAgente.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import FilaPagina from '$lib/ui/pagina/FilaPagina.svelte';
  import FocoPagina from '$lib/ui/pagina/FocoPagina.svelte';
  import PaginaQuimera from '$lib/ui/pagina/PaginaQuimera.svelte';
  import SeccionPagina from '$lib/ui/pagina/SeccionPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import FiguraProyecto from '../hoy/FiguraProyecto.svelte';
  import { ladosDeTareas } from '../hoy/portadaHoyModelo';
  import CuotaAgente from './CuotaAgente.svelte';
  import {
    accesoAgente, gruposAgentes, guias, destinosHistorialAgentes, perfilAgente, presentarAgente, proveedorCuenta, proveedorLlave,
    agruparFilasAgentes, motivoVisibleAgente, seleccionarAgente, textoCorrida, textosAccion, tituloActividadAgente,
    type AccionAgente, type FilaAgente, type HistorialAgente,
  } from './registroAgentesModelo';

  const armazon = getContext<{
    registro: () => EstadoAgente[] | undefined;
    accesos: () => LlaveAgente[] | undefined;
    actividadVigente: () => boolean;
    actividad: (id: string) => ReturnType<typeof estadoAgente> | undefined;
    ahora: () => number;
    tareas: () => TareaProyecto[];
    consumo: () => FilaConsumo[] | undefined;
    inicio: (tarea: string, fase: string, mision: string) => number | undefined;
    corridas: ReturnType<typeof observarAgentes>;
    medir: (id: string) => void;
    actualizar: (filas: EstadoAgente[] | undefined, llaves: LlaveAgente[] | undefined) => void;
    inspector: () => HTMLElement | undefined;
    abrirInspector: () => void;
  }>('quimera:agentes');
  let agentes = $state.raw<EstadoAgente[]>();
  let llavesLocales = $state.raw<LlaveAgente[]>();
  let cuentas = $state.raw<Partial<Record<ProveedorCuenta, CuentaCodex[]>>>({});
  let cargando = $state(false), error = $state(''), filtro = $state('');
  let local = $state(''), reloj = $state(Date.now());
  let instalacionesAbiertas = $state(false), serviciosAbiertos = $state(true);
  let inicioCarga = $state(performance.now());
  let lista = $state<HTMLElement>(), buscar = $state<HTMLInputElement>();
  let hoja = $state<{ titulo: string; proveedor?: string }>();
  let origenHoja: HTMLElement | undefined;
  let consulta = $state(0);
  let historial = $state.raw(new Map<string, HistorialAgente[]>());
  let configuracion = $state.raw<{ id: string; instalacion?: InstalacionAgente | null; modelos?: string[] }>();
  let inspector = $state.raw<typeof import('./InspectorAgente.svelte').default>();
  let modelosOllama = $state.raw<string[]>();
  let ollamaDisponible = $state<boolean>();
  let consultaOllama: Promise<void> | undefined;
  let operacion = $state<{ id: string; pendiente: boolean; texto: string; error?: boolean }>();

  const inventario = $derived(armazon?.registro() ?? agentes);
  const llaves = $derived(armazon ? armazon.accesos() : llavesLocales);
  const filas = $derived((inventario ?? []).map(agente => {
    const perfil = cuentaLocal(agente.id);
    const acceso = accesoAgente(perfil?.sesion_iniciada ? { ...agente, estado_sesion: 'sesion_activa' } : agente,
      llaveDe(agente.id), !!llaves, ollamaDisponible);
    return presentarAgente(agente, acceso, armazon?.actividad(agente.id), armazon?.actividadVigente() ?? true);
  }));
  const termino = $derived(filtro.trim().toLocaleLowerCase('es-CR'));
  const filtradas = $derived(filas.filter(f => f.nombre.toLocaleLowerCase('es-CR').includes(termino)));
  const elegida = $derived(seleccionarAgente(filas, armazon ? interfaz.agente : local));
  const configuracionElegida = $derived(configuracion?.id === elegida?.id ? configuracion : undefined);
  const modeloDisponible = $derived(elegida?.id === 'ollama' ? modelosOllama : configuracionElegida?.modelos);
  const sitioInspector = $derived(armazon?.inspector());
  const verInspector = $derived(!!sitioInspector || !armazon);
  const trabajando = $derived(filas.some(f => f.grupo === 'trabajando'));
  const grupos = $derived(agruparFilasAgentes(filtradas));
  const foco = $derived(grupos.trabajando[0]);
  const tareas = $derived(armazon?.tareas() ?? []);
  const sinRegistro = $derived(!inventario && !error && enEscritorio);
  const cuotasAgotadas = $derived(Object.keys(proveedorCuenta).some(id =>
    ventanas(cuotaDe(id), reloj).some(v => v.restante === 0 && v.marcaReinicio !== null && !v.reinicioPasado)));
  $effect(() => {
    if (!trabajando && !cuotasAgotadas) return;
    reloj = Date.now();
    const timer = setInterval(() => { reloj = Date.now(); }, 1000);
    return () => clearInterval(timer);
  });

  $effect(() => {
    if (!armazon || !interfaz.accionAgentes || !enEscritorio) return;
    const accion = interfaz.accionAgentes;
    interfaz.accionAgentes = '';
    untrack(() => {
      if (accion === 'agentes-detectar') void cargar(true);
      else abrirHoja('Agregar agente personalizado');
    });
  });

  function llaveDe(id: string) {
    return llaves?.find(l => l.proveedor === proveedorLlave[id]);
  }

  function cuentaLocal(id: string) {
    const proveedor = proveedorCuenta[id];
    return proveedor ? perfilAgente(cuentas[proveedor]) : undefined;
  }

  function nombreCuenta(id: string) {
    const llave = llaveDe(id), cuenta = cuentaLocal(id);
    return llave?.modo === 'api_key' && llave.ultimos ? `Llave · •••• ${llave.ultimos}`
      : cuenta?.sesion_iniciada ? cuenta.nombre : undefined;
  }

  function cuotaDe(id: string) {
    const proveedor = proveedorCuenta[id], cuenta = cuentaLocal(id);
    return proveedor && cuenta?.sesion_iniciada && llaveDe(id)?.modo !== 'api_key'
      ? $lecturasCuotas[`${proveedor}:${cuenta.id}`] : undefined;
  }

  $effect(() => {
    const consumo = armazon?.consumo();
    const tareas = armazon?.tareas();
    if (!consumo || !tareas) return;
    let lector: Worker | undefined;
    const cancelar = despuesDePintar(() => {
      try {
        lector = new Worker(new URL('./historialAgentes.worker.ts', import.meta.url), { type: 'module' });
        lector.onmessage = ({ data }: MessageEvent<Map<string, HistorialAgente[]>>) => { historial = data; lector?.terminate(); };
        lector.onerror = () => lector?.terminate();
        lector.postMessage({ filas: consumo, destinos: destinosHistorialAgentes(tareas) });
      } catch { lector?.terminate(); }
    });
    return () => { cancelar(); lector?.terminate(); };
  });

  function comprobarOllama(renovar = false) {
    return consultaOllama ??= consultarModelosAgente('ollama', renovar)
      .then(lista => { modelosOllama = lista; ollamaDisponible = true; })
      .catch(e => { modelosOllama = undefined; ollamaDisponible = false; throw e; })
      .finally(() => { consultaOllama = undefined; });
  }

  async function cargar(renovar = false) {
    if (cargando) return;
    if (!inventario && error) inicioCarga = performance.now();
    cargando = true; error = '';
    try {
      if (renovar) { consultarInstalacion.limpiar(); consultarModelosAgente.limpiar(); leerCuentas.limpiar(); }
      const [registro, accesos] = await Promise.allSettled([consultarRegistro(renovar), consultarAccesosAgentes()]);
      if (registro.status === 'fulfilled') agentes = registro.value;
      if (accesos.status === 'fulfilled') llavesLocales = accesos.value;
      armazon?.actualizar(registro.status === 'fulfilled' ? registro.value : undefined,
        accesos.status === 'fulfilled' ? accesos.value : undefined);
      error = [registro, accesos].flatMap(r => r.status === 'rejected' ? [String(r.reason)] : []).join('\n');
      consulta++;
    } finally { cargando = false; }
  }
  $effect(() => {
    if (!enEscritorio || (inventario && llaves)) return;
    return despuesDePintar(() => { if (!untrack(() => inventario && llaves)) void cargar(); });
  });
  const ollamaInstalado = $derived(!!inventario?.some(a => a.id === 'ollama' && a.instalado));
  $effect(() => {
    void consulta;
    if (enEscritorio && ollamaInstalado) return despuesDePintar(() => void comprobarOllama().catch(() => {}));
  });

  const proveedoresInstalados = $derived((inventario ?? []).flatMap(a => a.instalado && proveedorCuenta[a.id] ? [proveedorCuenta[a.id]!] : []).join(','));
  $effect(() => {
    const ids = proveedoresInstalados;
    void consulta;
    if (!ids || !enEscritorio) return;
    let vigente = true;
    const cancelar = despuesDePintar(() => {
      for (const id of ids.split(',') as ProveedorCuenta[]) {
        void conPlazo(leerCuentas(id), 'Las cuentas no respondieron.').then(leidas => {
          if (vigente) cuentas = { ...cuentas, [id]: leidas };
        }).catch(() => {});
      }
    });
    return () => { vigente = false; cancelar(); };
  });

  const perfilesCuota = $derived(Object.keys(proveedorCuenta).flatMap(id => {
    const cuenta = cuentaLocal(id), proveedor = proveedorCuenta[id];
    return cuenta?.sesion_iniciada && proveedor && llaveDe(id)?.modo !== 'api_key' ? [{ proveedor, cuenta: cuenta.id }] : [];
  }));
  $effect(() => {
    const perfiles = perfilesCuota;
    if (!enEscritorio || !perfiles.length) return;
    return sondear(() => Promise.allSettled(perfiles.map(p => servicioCuotas.consultarEnSegundoPlano(p.proveedor, p.cuenta))), 300_000);
  });

  const idElegido = $derived(elegida?.id);
  $effect(() => {
    const id = idElegido;
    if (!id || !armazon) return;
    if (untrack(() => !filtradas.some(fila => fila.id === id))) filtro = '';
    let vigente = true;
    void tick().then(() => {
      if (!vigente) return;
      const fila = lista?.querySelector('[data-agente][aria-current="true"]');
      const pagina = fila?.closest<HTMLElement>('.pagina-quimera');
      if (!fila || !pagina || pagina.scrollHeight <= pagina.clientHeight) return;
      const { top, bottom } = fila.getBoundingClientRect();
      const area = pagina.getBoundingClientRect();
      if (top < area.top) pagina.scrollTop += top - area.top;
      else if (bottom > area.bottom) pagina.scrollTop += bottom - area.bottom;
    });
    return () => { vigente = false; };
  });
  const instalado = $derived(elegida?.instalado);
  const pedirModelos = $derived(elegida?.api && elegida.activo);
  $effect(() => {
    if (!verInspector || !idElegido) return;
    let vigente = true;
    const cancelar = despuesDePintar(() => {
      void import('./InspectorAgente.svelte').then(m => { if (vigente) inspector = m.default; }).catch(() => {});
    });
    return () => { vigente = false; cancelar(); };
  });
  $effect(() => {
    const id = idElegido, pedirInstalacion = instalado, modelosApi = pedirModelos;
    void consulta;
    if (!id || !verInspector || !enEscritorio) return;
    let vigente = true;
    const publicar = (datos: Omit<NonNullable<typeof configuracion>, 'id'>) => {
      if (vigente) configuracion = { id, ...(configuracion?.id === id ? configuracion : {}), ...datos };
    };
    const cancelar = despuesDePintar(() => {
      if (pedirInstalacion) void consultarInstalacion(id).then(instalacion => publicar({ instalacion })).catch(() => {});
      else publicar({ instalacion: null });
      if (modelosApi) void consultarModelosAgente(id).then(modelos => publicar({ modelos })).catch(() => {});
      else publicar({ modelos: undefined });
    });
    return () => { vigente = false; cancelar(); };
  });
  $effect(() => {
    const id = idElegido;
    if (import.meta.env.DEV && armazon && id) return despuesDePintar(() => armazon.medir(id));
  });

  function abrir(fila: FilaAgente) {
    if (armazon) { interfaz.agente = fila.id; armazon.abrirInspector(); }
    else local = fila.id;
  }

  function abrirHoja(titulo: string, proveedor?: string) {
    origenHoja = document.activeElement instanceof HTMLElement ? document.activeElement : undefined;
    hoja = { titulo, proveedor };
  }

  async function cerrarHoja() {
    hoja = undefined;
    await tick();
    if (origenHoja?.isConnected) origenHoja.focus();
    else lista?.querySelector<HTMLElement>('[aria-current="true"]')?.focus();
    void cargar(true);
  }

  function ejecutar(fila: FilaAgente) {
    const accion = fila.accion;
    if (!accion || cargando || operacion?.pendiente) return;
    abrir(fila);
    if (accion === 'configurar') {
      abrirHoja(fila.instalado ? 'Configurar agente personalizado' : 'Agregar agente personalizado');
      return;
    }
    const proveedorApi = proveedorLlave[fila.id];
    if (proveedorApi && (accion === 'llave' || accion === 'reemplazar')) {
      abrirHoja(`${textosAccion[accion]} · ${fila.nombre}`, proveedorApi);
      return;
    }
    void operar(fila, accion, proveedorApi);
  }

  async function operar(fila: FilaAgente, accion: AccionAgente, proveedorApi?: string) {
    operacion = { id: fila.id, pendiente: true, texto: 'Procesando…' };
    const cuenta = cuentaLocal(fila.id);
    const proveedor = proveedorCuenta[fila.id];
    try {
      let texto = '';
      if (accion === 'instalar') {
        const { openUrl } = await import('@tauri-apps/plugin-opener');
        await openUrl(guias[fila.id]);
        texto = 'Guía abierta en el navegador.';
      } else if (accion === 'sesion') {
        if (proveedor) await crearServicioCuentasAgente(proveedor).iniciarSesion(cuenta?.id ?? 'predeterminada');
        else await invoke('gemini_iniciar_sesion');
        texto = 'Completá el inicio de sesión en la terminal y comprobá el acceso.';
      } else if (accion === 'activar') {
        await invoke('api_key_modo', { proveedor: proveedorApi, modo: 'api_key' });
        await cargar(true);
        texto = 'Llave activada.';
      } else if (proveedorApi && llaveDe(fila.id) && (fila.api || llaveDe(fila.id)?.modo === 'api_key')) {
        const r = await invoke<{ fila: LlaveAgente; error?: string }>('api_key_probar', { proveedor: proveedorApi });
        await cargar(true);
        if (r.fila.estado !== 'valida') throw new Error(r.error || 'No se pudo validar la llave.');
        texto = 'El proveedor confirmó la llave.';
      } else if (fila.api) {
        await cargar(true);
        texto = 'Llavero actualizado.';
      } else if (fila.id === 'ollama') {
        await comprobarOllama(true);
        texto = 'Ollama respondió.';
      } else if (proveedor && cuenta && !cuenta.predeterminada) {
        const estado = await crearServicioCuentasAgente(proveedor).estado(cuenta.id);
        await cargar(true);
        texto = estado.sesion_iniciada ? 'Sesión confirmada.' : 'No se pudo confirmar el acceso.';
      } else {
        const detectados = await consultarRegistro(true);
        agentes = detectados;
        armazon?.actualizar(detectados, undefined);
        consulta++;
        const actual = detectados.find(a => a.id === fila.id);
        if (!actual?.instalado) throw new Error('No se encontró el ejecutable.');
        texto = actual.estado_sesion === 'sesion_activa' ? 'Sesión confirmada.' : 'No se pudo confirmar el acceso.';
      }
      operacion = { id: fila.id, pendiente: false, texto };
    } catch (e) {
      operacion = { id: fila.id, pendiente: false, texto: e instanceof Error ? e.message : String(e), error: true };
    }
  }

  function mover(evento: KeyboardEvent) {
    if (evento.target === buscar && evento.key === 'Escape' && filtro) { evento.stopPropagation(); filtro = ''; return; }
    if (evento.altKey || evento.metaKey || evento.ctrlKey || !(evento.target instanceof HTMLButtonElement) || !evento.target.hasAttribute('data-agente')) return;
    const botones = [...(lista?.querySelectorAll<HTMLButtonElement>('[data-agente]') ?? [])].filter(b => b.getClientRects().length);
    const i = botones.indexOf(evento.target);
    const destino = { ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: botones.length - 1 }[evento.key];
    if (evento.key === 'Escape') {
      evento.stopPropagation();
      if (armazon) interfaz.agente = '';
      else local = '';
      buscar?.focus();
      return;
    }
    if (destino === undefined) return;
    evento.preventDefault();
    botones[Math.max(0, Math.min(botones.length - 1, destino))]?.focus();
  }

  // FilaPagina no expone la selección ni los eventos de teclado de su botón.
  function conectarFila(nodo: HTMLElement, datos: { id: string; actual: boolean }) {
    const boton = nodo.querySelector<HTMLButtonElement>('[data-fila]')!;
    const marcar = ({ id, actual }: typeof datos) => {
      boton.dataset.agente = id;
      if (actual) boton.setAttribute('aria-current', 'true');
      else boton.removeAttribute('aria-current');
    };
    marcar(datos);
    function abrirDesdeFila(evento: MouseEvent) {
      const destino = evento.target instanceof Element ? evento.target : null;
      const seleccion = nodo.ownerDocument.getSelection();
      if (seleccion && !seleccion.isCollapsed && seleccion.containsNode(nodo, true)) return;
      if (destino && !destino.closest('button, a, input, select, textarea, [contenteditable]')) boton.click();
    }
    boton.addEventListener('keydown', mover);
    nodo.addEventListener('click', abrirDesdeFila);
    return {
      update: marcar,
      destroy() {
        boton.removeEventListener('keydown', mover);
        nodo.removeEventListener('click', abrirDesdeFila);
      },
    };
  }

  function tituloTrabajo(trabajo: NonNullable<FilaAgente['actividad']>[number]) {
    return tituloActividadAgente(trabajo, tareas);
  }

  function menu(evento: MouseEvent, fila: FilaAgente) {
    void menuEntidad(evento, {
      tipo: 'agente', abrir: () => abrir(fila), error: fila.motivo,
      acciones: fila.accion ? [{ id: fila.accion, text: textosAccion[fila.accion], action: () => ejecutar(fila) }] : [],
    });
  }

  function entradaInspector(nodo: HTMLElement) {
    if (!document.activeElement?.matches(':focus-visible')) {
      return aparecer(nodo, { vars: { x: 8, opacidad: .3 }, dur: .128 });
    }
  }

  function montarInspector(nodo: HTMLElement, destino: HTMLElement) {
    destino.append(nodo);
    return { update: (siguiente: HTMLElement) => siguiente.append(nodo), destroy: () => nodo.remove() };
  }
</script>

{#snippet irFase(trabajo: NonNullable<FilaAgente['actividad']>[number], grande = false)}
  {#if trabajo.fase}
    {@const destino = trabajo.fase.destino}
    <BotonPagina tamano={grande ? 'portada' : 'fila'} variante={grande ? 'lleno' : 'suave'}
      onclick={() => abrirTareaTablero(...destino)} aria-label={`Ir a la fase · ${trabajo.proyecto} · ${tituloTrabajo(trabajo)}`}>Ir a la fase</BotonPagina>
  {/if}
{/snippet}

{#snippet datosCorrida(trabajo: NonNullable<FilaAgente['actividad']>[number], id: string)}
  {@const mision = trabajo.mision}
  {@const observador = armazon?.corridas}
  {@const hito = mision ? observador?.hitos.get(mision) : undefined}
  {@const inicio = mision && trabajo.fase ? armazon?.inicio(trabajo.fase.destino[1], trabajo.fase.destino[2], mision) : undefined}
  {@const ultimo = mision ? observador?.ultimos.get(mision) : undefined}
  {@const viva = actividadHoy(mision ? observador?.corridas.get(mision) : undefined, inicio ?? hito?.inicio, reloj)}
  {@const etapa = viva.agente && aliasAgente(viva.agente) === aliasAgente(id) ? viva.etapa ?? trabajo.etapa : trabajo.etapa}
  {@const uso = mision ? Object.entries(observador?.usos.get(mision) ?? {}).find(([agente]) => aliasAgente(agente) === aliasAgente(id))?.[1] : undefined}
  {@const tokens = uso?.tokens}
  <div class="datos-corrida">
    <p class="hechos">
      {#if etapa}<span>{etapa}</span>{/if}
      <span>{viva.tiempo ? `${viva.tiempo} ${inicio !== undefined ? 'transcurridos' : viva.desdePaso ? 'en el paso actual' : 'desde el primer registro'}` : 'Tiempo · Sin dato'}</span>
      <span>Modelo · {trabajo.modelo ?? 'Sin dato'}</span>
    </p>
    <p class="paso"><span>Último paso</span><br /><strong class="seleccionable">{ultimo?.titulo ?? hito?.ultimo ?? 'Sin dato'}</strong></p>
    {#if ultimo?.fallo}<p class="error seleccionable">{ultimo.fallo.causa}</p>{/if}
    {#if trabajo.rama || uso}
      <p class="hechos consumo-corrida">
        {#if trabajo.rama}<span class="seleccionable">{trabajo.rama}</span>{/if}
        {#if uso}<span>{uso.llamadas} {uso.llamadas === 1 ? 'llamada' : 'llamadas'}</span>{/if}
        {#if tokens?.entrada != null || tokens?.salida != null}<span>{abreviarTokens((tokens.entrada ?? 0) + (tokens.salida ?? 0))} tokens registrados</span>{/if}
        {#if tokens?.cache_lectura != null}<span>{abreviarTokens(tokens.cache_lectura)} reutilizados</span>{/if}
        {#if tokens?.cache_escritura != null}<span>{abreviarTokens(tokens.cache_escritura)} guardados en caché</span>{/if}
      </p>
    {/if}
  </div>
{/snippet}

{#snippet agenteEnMarcha(fila: FilaAgente)}
  <button type="button" class="agente-foco" data-fila onclick={() => abrir(fila)} oncontextmenu={e => menu(e, fila)}>
    <IconoAgente agente={fila.id} tamano={22} /> <strong>{fila.nombre}</strong> <span>Trabajando</span>
  </button>
{/snippet}

{#snippet portada()}
  {#if foco}
    {@const trabajo = foco.actividad?.[0]}
    {@const destino = trabajo?.fase?.destino}
    {@const delProyecto = trabajo ? tareas.filter(t => destino ? t.proyecto.id === destino[0] : t.proyecto.nombre === trabajo.proyecto) : []}
    {@const objetivo = destino && delProyecto.find(t => t.id === destino[1])}
    {@const lados = ladosDeTareas(objetivo ? [objetivo] : delProyecto)}
    {@const cuota = cuotaDe(foco.id)}
    {#snippet figura()}
      <div class="figura-foco" role="img" aria-label={objetivo && trabajo?.fase ? `Avance del proyecto · Fase ${trabajo.fase.numero} de ${objetivo.objetivo.tareas.length}` : `Avance de ${trabajo?.proyecto}`}>
        <FiguraProyecto lados={lados!} />
      </div>
    {/snippet}
    <div class="portada-trabajo" use:conectarFila={{ id: foco.id, actual: elegida?.id === foco.id }}>
      <FocoPagina titulo={trabajo ? tituloTrabajo(trabajo) : 'Agente trabajando'} contexto={trabajo?.proyecto} figura={lados ? figura : undefined}>
        {#snippet acciones()}
          <div class="identidad-foco">{@render agenteEnMarcha(foco)}</div>
          {#if trabajo}
            {@render datosCorrida(trabajo, foco.id)}
            <div class="accion-foco">
              {@render irFase(trabajo, true)}
              {#if cuota}<div class="cuota-en-marcha"><CuotaAgente {cuota} ahora={Math.max(armazon?.ahora() ?? 0, reloj)} compacta /></div>{/if}
            </div>
          {/if}
        {/snippet}
      </FocoPagina>
    </div>
  {:else if !termino && filtradas.length}
    <FocoPagina tamano="compacto" titulo="Ningún agente está trabajando" />
  {:else if sinRegistro}
    <CargaEscritorio mensaje="Consultando el registro local…" desde={inicioCarga}>
      <div class="silueta">
        <i class="silueta-titulo"></i>
        <i class="silueta-seccion"></i>
        {#each [1, 2, 3] as fila (fila)}
          <div class="silueta-fila">
            <i class="silueta-logo"></i>
            <div><i></i><i></i></div>
            <div><i></i><i></i></div>
          </div>
        {/each}
      </div>
    </CargaEscritorio>
  {/if}
{/snippet}

{#snippet accionFila(fila: FilaAgente, visible = false)}
  {#if fila.accion}
    {@const texto = fila.accion === 'probar' ? 'Comprobar acceso' : textosAccion[fila.accion]}
    <BotonPagina tamano="fila" variante={visible ? 'suave' : 'discreto'} onclick={() => ejecutar(fila)}
      disabled={cargando || !!operacion?.pendiente} ocupado={operacion?.id === fila.id && operacion.pendiente}
      textoOcupado="Procesando…" aria-label={`${texto} · ${fila.nombre}`}>{texto}</BotonPagina>
  {/if}
{/snippet}

{#snippet filasSimples(miembros: FilaAgente[], atencion = false)}
  <ul>
    {#each miembros as fila (fila.id)}
      {#snippet marca()}<IconoAgente agente={fila.id} tamano={25} />{/snippet}
      {#snippet acciones()}{@render accionFila(fila, atencion)}{/snippet}
      <li class="fila-simple" class:seleccionada={elegida?.id === fila.id} use:conectarFila={{ id: fila.id, actual: elegida?.id === fila.id }}>
        <FilaPagina nombre={fila.nombre} estado={fila.grupo === 'ausentes' ? 'Sin instalar' : motivoVisibleAgente(fila) ?? fila.estado}
          tono={atencion ? 'atencion' : 'pendiente'} urge={atencion} {marca} acciones={fila.accion ? acciones : undefined}
          onclick={() => abrir(fila)} oncontextmenu={e => menu(e, fila)} />
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet filasListas(miembros: FilaAgente[])}
  <ul>
    {#each miembros as fila (fila.id)}
      {@const recientes = historial.get(aliasAgente(fila.id))}
      {@const ultimo = recientes?.[0]}
      {@const modelo = recientes?.find(c => c.modelo)?.modelo}
      {@const cuenta = nombreCuenta(fila.id)}
      {@const cuota = cuotaDe(fila.id)}
      {#snippet marca()}<IconoAgente agente={fila.id} tamano={28} />{/snippet}
      <li class="fila-lista" class:seleccionada={elegida?.id === fila.id} use:conectarFila={{ id: fila.id, actual: elegida?.id === fila.id }}>
        <div class="identidad-lista">
          <FilaPagina nombre={fila.nombre} estado={motivoVisibleAgente(fila) ?? 'En reposo'} tono="listo" {marca}
            onclick={() => abrir(fila)} oncontextmenu={e => menu(e, fila)} />
          <p>Cuenta · {cuenta ?? 'Sin dato'}</p>
          <p>Último modelo · {modelo ?? 'Sin dato'}</p>
        </div>
        <div class="cuota-lista"><CuotaAgente {cuota} ahora={Math.max(armazon?.ahora() ?? 0, reloj)} compacta /></div>
        <div class="actividad-lista">
          <p>{ultimo ? textoCorrida(ultimo, armazon?.ahora() ?? reloj) : 'Último trabajo · Sin dato'}</p>
          {#if fila.accion}<div class="accion-lista">{@render accionFila(fila)}</div>{/if}
        </div>
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet otrasCorridas(fila: FilaAgente, trabajos: NonNullable<FilaAgente['actividad']>)}
  {#each trabajos as trabajo}
    <div class="trabajo-secundario">
      <div class="cabecera-corrida">
        <p><span>{trabajo.proyecto}</span><br /><strong>{tituloTrabajo(trabajo)}</strong></p>
        {@render irFase(trabajo)}
      </div>
      {@render datosCorrida(trabajo, fila.id)}
    </div>
  {/each}
{/snippet}

{#snippet detalle()}
  <aside class="detalle" aria-label="Inspector de agentes">
    {#key elegida?.id}
      <div use:entradaInspector>
        {#if elegida}
          <div class="titulo-inspector"><IconoAgente agente={elegida.id} tamano={26} /><h2>{elegida.nombre}</h2></div>
          {#if inspector}
            {@const Inspector = inspector}
            <Inspector fila={elegida} cuenta={nombreCuenta(elegida.id)} cuota={cuotaDe(elegida.id)} tituloTrabajo={tituloTrabajo}
              ahora={Math.max(armazon?.ahora() ?? 0, reloj)} historial={historial.get(aliasAgente(elegida.id))} instalacion={configuracionElegida?.instalacion} modelos={modeloDisponible}
              ejecutar={() => elegida && ejecutar(elegida)} bloqueado={cargando || !!operacion?.pendiente}
              operacion={operacion?.id === elegida.id ? operacion : undefined} />
          {:else}
            <p role="status">Cargando inspector…</p>
          {/if}
        {:else}
          <h2>Inspector</h2>
          <p>Elegí un agente para ver su configuración.</p>
        {/if}
      </div>
    {/key}
  </aside>
{/snippet}

<div class="agentes" class:embebida={!armazon}>
  {#if armazon}<BarraHerramientas titulo="Agentes" />{/if}
  <div class="herramientas-agentes">
    <input bind:this={buscar} type="search" aria-label="Buscar agentes" placeholder="Buscar" bind:value={filtro} onkeydown={mover} />
    <BotonPagina tamano="fila" variante="discreto" onclick={() => cargar(true)} ocupado={cargando} textoOcupado="Detectando…"
      disabled={!enEscritorio || !!operacion?.pendiente}>Volver a detectar</BotonPagina>
    <BotonPagina tamano="fila" variante="suave" onclick={() => abrirHoja('Agregar agente personalizado')}
      disabled={!enEscritorio}>Agregar agente personalizado</BotonPagina>
  </div>
  <div class="espacio-trabajo" role="region" aria-label="Inventario de agentes" bind:this={lista}>
    <PaginaQuimera etiqueta="Agentes" foco={foco || (!termino && filtradas.length) || sinRegistro ? portada : undefined}>
      <span class="solo-lectores" role="status">{cargando && !sinRegistro ? 'Detectando agentes…' : ''}</span>
      {#if foco && (grupos.trabajando.length > 1 || (foco.actividad?.length ?? 0) > 1)}
        <SeccionPagina titulo="También en marcha">
          {#if (foco.actividad?.length ?? 0) > 1}
            {@render otrasCorridas(foco, foco.actividad!.slice(1))}
          {/if}
          <ul>
            {#each grupos.trabajando.slice(1) as fila (fila.id)}
              {@const cuota = cuotaDe(fila.id)}
              {#snippet marca()}<IconoAgente agente={fila.id} tamano={24} />{/snippet}
              <li class="fila-trabaja" class:seleccionada={elegida?.id === fila.id} use:conectarFila={{ id: fila.id, actual: elegida?.id === fila.id }}>
                <FilaPagina nombre={fila.nombre} estado="Trabajando" tono="trabaja" {marca}
                  onclick={() => abrir(fila)} oncontextmenu={e => menu(e, fila)} />
                {@render otrasCorridas(fila, fila.actividad ?? [])}
                {#if cuota}<div class="cuota-secundaria"><CuotaAgente {cuota} ahora={Math.max(armazon?.ahora() ?? 0, reloj)} compacta /></div>{/if}
              </li>
            {/each}
          </ul>
        </SeccionPagina>
      {/if}
      {#if grupos.listos.length}
        <SeccionPagina titulo={gruposAgentes.listos}>{@render filasListas(grupos.listos)}</SeccionPagina>
      {/if}
      {#if grupos.pendientes.length}
        <SeccionPagina titulo={gruposAgentes.pendientes}>{@render filasSimples(grupos.pendientes, true)}</SeccionPagina>
      {/if}
      {#if grupos.api.length}
        <SeccionPagina titulo={gruposAgentes.api} plegable bind:abierta={() => !!termino || grupos.api.some(f => f.id === elegida?.id) || serviciosAbiertos, abierta => serviciosAbiertos = abierta}>
          {@render filasSimples(grupos.api)}
        </SeccionPagina>
      {/if}
      {#if grupos.ausentes.length}
        <SeccionPagina titulo={gruposAgentes.ausentes} plegable bind:abierta={() => !!termino || grupos.ausentes.some(f => f.id === elegida?.id) || instalacionesAbiertas, abierta => instalacionesAbiertas = abierta}>
          {@render filasSimples(grupos.ausentes)}
        </SeccionPagina>
      {/if}
      {#if !filtradas.length}
        {#if termino}
          <VacioPagina frase="No se encontraron agentes">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => { filtro = ''; buscar?.focus(); }}>Limpiar búsqueda</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if error}
          <VacioPagina frase="No se pudo cargar el registro">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" disabled={cargando} onclick={() => cargar(true)}>Reintentar</BotonPagina>{/snippet}
          </VacioPagina>
        {:else if !inventario && !enEscritorio}
          <p class="nota" role="status">La detección está disponible en la aplicación de escritorio.</p>
        {:else if inventario}
          <VacioPagina frase="No hay agentes registrados">
            {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => abrirHoja('Agregar agente personalizado')}>Agregar agente</BotonPagina>{/snippet}
          </VacioPagina>
        {/if}
      {/if}
      {#if error}<p class="nota error seleccionable" role="alert">{error}</p>{/if}
    </PaginaQuimera>
    {#if sitioInspector}
      <div class="inspector-portado" use:montarInspector={sitioInspector}>{@render detalle()}</div>
    {:else if !armazon && elegida}
      <div class="inspector-local">{@render detalle()}</div>
    {/if}
  </div>
</div>
{#if hoja}
  {#await import('./HojaAgente.svelte') then { default: HojaAgente }}
    <HojaAgente {...hoja} cerrar={cerrarHoja} alGuardar={cerrarHoja} />
  {:catch e}
    <p class="nota error" role="alert">No se pudo abrir la configuración. {String(e)}</p>
  {/await}
{/if}

<style>
  .agentes { display:flex; flex-direction:column; height:100%; min-width:0; background:var(--hoy-fondo); font:14px/1.4 var(--sans); container-type:inline-size; }
  .herramientas-agentes { display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; width:min(100%,1240px); box-sizing:border-box; margin-inline:auto; padding:8px clamp(16px,3.6cqi,48px); }
  /* Dentro de Ajustes usa el fondo y el desplazamiento de la página. */
  .embebida { height:auto; background:transparent; }
  .embebida .herramientas-agentes { padding-inline:0; justify-content:flex-end; }
  .embebida :global(.pagina-quimera) { background:transparent; overflow:visible; }
  .embebida :global(.pagina-quimera > .ancho) { padding-inline:0; }
  .agentes :global(.pagina-quimera) { scrollbar-gutter:stable; }
  .espacio-trabajo { display:flex; flex:1; min-height:0; min-width:0; }
  input { box-sizing:border-box; width:min(clamp(128px,24cqi,180px),100%); min-height:34px; padding:6px 12px; border:0; border-radius:17px; background:var(--hoy-suave); }
  input:focus-visible, .agente-foco:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:2px; }
  ul { display:grid; gap:4px; padding:0; margin:0; list-style:none; }
  p { margin:0; }
  .portada-trabajo { margin-inline:-12px; padding-inline:12px; border-radius:12px; }
  .portada-trabajo :global(.foco-pagina) { min-height:min(390px, 51vh); }
  .portada-trabajo :global(.foco-pagina.con-figura) { grid-template-columns:minmax(115px, 1fr) minmax(0, 2fr); }
  .portada-trabajo :global(.foco-pagina.con-figura .figura) { inline-size:min(100%, 350px, 44vh); }
  .portada-trabajo :global(.acciones) { display:grid; gap:10px; justify-items:start; margin-top:15px; }
  .portada-trabajo :global(.foco-pagina h1) { font-size:clamp(32px, 5.3cqi, 62px); }
  .identidad-foco { min-width:0; }
  .agente-foco { display:flex; align-items:center; flex-wrap:wrap; gap:6px 9px; padding:4px 6px; margin-inline-start:-6px; border-radius:8px; overflow-wrap:anywhere; text-align:start; }
  .agente-foco strong { font-size:17px; }
  .agente-foco span { color:var(--hoy-verde); }
  .agente-foco:hover, .agente-foco:global([aria-current="true"]) { background:var(--hoy-fila); }
  .datos-corrida { display:grid; gap:8px; color:var(--txt2); overflow-wrap:anywhere; }
  .hechos { display:flex; flex-wrap:wrap; gap:2px 12px; }
  .paso strong { color:var(--txt); font-weight:600; }
  .consumo-corrida { font-size:13px; }
  .accion-foco { display:flex; flex-wrap:wrap; align-items:center; gap:8px 18px; width:100%; margin-top:4px; }
  .cuota-en-marcha { flex:1 1 145px; max-width:200px; }
  .cuota-secundaria { max-width:200px; margin:0 0 12px 58px; }
  .accion-foco:empty { display:none; }
  .fila-lista, .fila-simple, .fila-trabaja { border-radius:12px; margin-inline:-12px; padding-inline:12px; }
  .seleccionada, .fila-lista:hover, .fila-lista:focus-within { background:var(--hoy-fila); }
  .fila-lista { display:grid; grid-template-columns:minmax(0, 1.15fr) minmax(0, .85fr) minmax(0, 1fr); gap:12px 22px; align-items:start; padding-block:8px; }
  .fila-lista :global(.fila-pagina) { min-height:0; }
  .fila-lista :global(.fila-pagina .abrir) { padding-block:2px; }
  .fila-lista :global(.fila-pagina .marca) { align-self:start; }
  .identidad-lista > p { margin-top:2px; padding-inline-start:58px; }
  .cuota-lista, .actividad-lista { padding-block-start:5px; }
  .fila-lista p { color:var(--txt2); overflow-wrap:anywhere; }
  .fila-simple :global(small) { user-select:text; }
  .accion-lista { margin:4px 0 0 -15px; }
  @media (hover:hover) {
    .fila-lista:not(:hover,:focus-within) .accion-lista { opacity:0; }
  }
  .trabajo-secundario { margin-inline-start:58px; padding-block:4px 12px; }
  .trabajo-secundario + .trabajo-secundario { margin-block-start:6px; }
  .cabecera-corrida { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:8px; margin-bottom:6px; overflow-wrap:anywhere; }
  .cabecera-corrida p { flex:1 1 16rem; }
  .cabecera-corrida span { color:var(--txt2); }
  .cabecera-corrida strong { color:var(--txt); font-size:17px; }
  .nota, .detalle { overflow-wrap:anywhere; }
  .error { color:var(--hoy-rojo-texto); white-space:pre-wrap; }
  .inspector-local { flex:0 0 clamp(200px, 34%, 320px); min-width:0; overflow:auto; }
  .detalle { min-height:100%; box-sizing:border-box; padding:20px 18px; color:var(--txt); background:var(--hoy-fila); font:14px/1.4 var(--sans); }
  .inspector-portado .detalle { min-height:calc(100dvh - 84px); }
  .titulo-inspector { display:flex; align-items:center; gap:10px; }
  .detalle h2 { margin:0; color:var(--hoy-titulo); font:700 28px/1.1 var(--titulo); }
  .detalle > div > p { margin:10px 0; color:var(--txt2); }
  .silueta { display:grid; gap:18px; max-width:720px; padding-block:14px; }
  .silueta i { display:block; height:12px; border-radius:5px; background:var(--hoy-suave); }
  .silueta i.silueta-titulo { width:min(100%, 22rem); height:36px; }
  .silueta i.silueta-seccion { width:8rem; height:20px; margin-top:28px; }
  .silueta-fila { display:grid; grid-template-columns:42px minmax(0, 1fr) minmax(0, 1fr); align-items:start; gap:16px; }
  .silueta-fila i.silueta-logo { width:27px; height:27px; justify-self:center; }
  .silueta-fila > div { display:grid; gap:6px; max-width:220px; }
  .silueta-fila > div i:last-child { width:65%; }
  @container (max-width:680px) {
    .herramientas-agentes :global(.boton-pagina) { padding-inline:10px; }
    .agentes :global(.pagina-quimera > .ancho > .foco) { padding-block:14px 8px; }
    .agentes :global(.pagina-quimera > .ancho > .contenido) { padding-block-start:18px; gap:24px; }
    .portada-trabajo :global(.foco-pagina) { min-height:0; }
    .portada-trabajo :global(.foco-pagina.con-figura) { grid-template-columns:minmax(90px, 1fr) minmax(0, 3fr); }
    .accion-foco :global(.boton-pagina) { min-height:44px; padding:8px 18px; font-size:15px; }
    .fila-lista { grid-template-columns:minmax(0, 1fr) minmax(0, 1fr); }
    .actividad-lista { grid-column:2; padding-block-start:0; }
    .identidad-lista { grid-row:span 2; }
  }
  @container (max-width:440px) {
    .portada-trabajo :global(.foco-pagina.con-figura) { grid-template-columns:52px minmax(0, 1fr); gap:8px 10px; }
    .portada-trabajo :global(.foco-pagina.con-figura .figura) { inline-size:100%; }
    .portada-trabajo :global(.con-figura .texto) { display:contents; }
    .portada-trabajo :global(.con-figura .contexto) { margin:0; }
    .portada-trabajo :global(.con-figura :is(h1, .acciones)) { grid-column:1 / -1; }
    .portada-trabajo :global(.con-figura .acciones) { margin-top:6px; }
    .fila-lista { grid-template-columns:minmax(0, 1fr); gap:8px; }
    .identidad-lista, .actividad-lista { grid-area:auto; }
    .actividad-lista, .cuota-lista, .trabajo-secundario { margin-inline-start:58px; }
  }
</style>
