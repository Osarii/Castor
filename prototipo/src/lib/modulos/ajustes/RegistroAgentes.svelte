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
  import { plegable } from '$lib/ui/transicion';
  import { aparecer, desde, fundirSeleccion, relleno, superficieTarjeta, type Movimiento } from '$lib/ui/movimiento';
  import { escalonarTarjetas } from '$lib/ui/movimiento/vista.svelte';
  import { activarDesdeTexto } from '$lib/ui/tarjetaAccion';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import CuotaAgente from './CuotaAgente.svelte';
  import {
    accesoAgente, gruposAgentes, guias, destinosHistorialAgentes, perfilAgente, presentarAgente, proveedorCuenta, proveedorLlave,
    seleccionarAgente, textoCorrida, textosAccion, type AccionAgente, type FilaAgente, type GrupoAgentes, type HistorialAgente,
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
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  let agentes = $state.raw<EstadoAgente[]>();
  let llavesLocales = $state.raw<LlaveAgente[]>();
  let cuentas = $state.raw<Partial<Record<ProveedorCuenta, CuentaCodex[]>>>({});
  let cargando = $state(false), error = $state(''), filtro = $state('');
  let local = $state(''), reloj = $state(Date.now());
  let plegados = $state<Partial<Record<GrupoAgentes, boolean>>>({});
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
  const estadosVistos = new Map<string, string>();
  const corridasVistas = new Map<string, Set<string>>();
  let animarOrbes = $state(false);
  $effect(() => {
    if (trabajando) return despuesDePintar(() => { animarOrbes = true; });
  });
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
      if (vigente) lista?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' });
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

  function mostrarEstado(nodo: HTMLElement, fila: FilaAgente) {
    let movimiento: ReturnType<typeof desde> | undefined;
    function update({ id, estado, actividad }: FilaAgente) {
      const misiones = actividad?.flatMap(trabajo => trabajo.mision ? [trabajo.mision] : []);
      if (misiones?.length && estado === 'Trabajando') {
        const previas = corridasVistas.get(id) ?? [];
        corridasVistas.set(id, new Set([...new Set([...previas, ...misiones])].slice(-10)));
      }
      const anterior = estadosVistos.get(id);
      estadosVistos.set(id, estado);
      if (anterior && anterior !== estado) {
        movimiento?.matar();
        movimiento = desde(nodo, { y: 4, opacidad: .35 }, { dur: .14 });
      }
    }
    update(fila);
    return { update, destroy: () => movimiento?.matar() };
  }

  function mostrarResultado(nodo: HTMLElement, datos: { agente: string; corrida: HistorialAgente }) {
    let movimiento: Movimiento | undefined;
    function update({ agente, corrida }: typeof datos) {
      if (corrida.resultado === 'Registrada' || !corridasVistas.get(agente)?.delete(corrida.id)) return;
      movimiento?.matar();
      movimiento = desde(nodo, { y: 4, opacidad: .35 }, { dur: .14 });
    }
    update(datos);
    return { update, destroy: () => movimiento?.matar() };
  }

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
        texto = 'Completa el inicio de sesión en la terminal y comprueba el acceso.';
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

{#snippet grupo(id: GrupoAgentes)}
  {@const miembros = filtradas.filter(f => f.grupo === id)}
  {#if miembros.length}
    {#if id === 'ausentes' || id === 'api'}
      <details use:plegable open={!!filtro || elegida?.grupo === id || (plegados[id] ?? (id === 'api' && miembros.some(f => !f.activo)))}
        ontoggle={e => { if (!filtro && elegida?.grupo !== id) plegados[id] = e.currentTarget.open; }}>
        <summary>{gruposAgentes[id]} <span>{miembros.length}</span></summary>
        {@render renglones(miembros)}
      </details>
    {:else}
      <section aria-label={gruposAgentes[id]}>
        <h2>{gruposAgentes[id]} <span>{miembros.length}</span></h2>
        {@render renglones(miembros)}
      </section>
    {/if}
  {/if}
{/snippet}

{#snippet corrida(trabajo: NonNullable<FilaAgente['actividad']>[number], id: string)}
  {@const mision = trabajo.mision}
  {@const observador = armazon?.corridas}
  {@const hito = mision ? observador?.hitos.get(mision) : undefined}
  {@const inicio = mision && trabajo.fase ? armazon?.inicio(trabajo.fase.destino[1], trabajo.fase.destino[2], mision) : undefined}
  {@const ultimo = mision ? observador?.ultimos.get(mision) : undefined}
  {@const viva = actividadHoy(mision ? observador?.corridas.get(mision) : undefined, inicio ?? hito?.inicio, reloj)}
  {@const etapa = viva.agente && aliasAgente(viva.agente) === aliasAgente(id) ? viva.etapa ?? trabajo.etapa : trabajo.etapa}
  {@const uso = mision ? Object.entries(observador?.usos.get(mision) ?? {}).find(([agente]) => aliasAgente(agente) === aliasAgente(id))?.[1] : undefined}
  {@const tokens = uso?.tokens}
  <div class="corrida">
    <div class="encabezado-corrida">
      <strong>{[trabajo.proyecto, trabajo.fase?.texto, etapa].filter(Boolean).join(' · ')}</strong>
      {#if trabajo.fase}
        {@const destino = trabajo.fase.destino}
        <button class="control-vista" onclick={() => abrirTareaTablero(...destino)}
          aria-label={`Ir a la fase · ${trabajo.proyecto} · ${trabajo.fase.texto}`}>Ir a la fase</button>
      {/if}
    </div>
    {#if viva.tiempo || trabajo.modelo || trabajo.rama || uso}
      <div class="metadatos">
        {#if viva.tiempo}<span>{viva.tiempo} {inicio !== undefined ? 'transcurridos' : viva.desdePaso ? 'en el paso actual' : 'desde el primer registro'}</span>{/if}
        {#if trabajo.modelo}<span>Modelo configurado · {trabajo.modelo}</span>{/if}
        {#if trabajo.rama}<span class="seleccionable">{trabajo.rama}</span>{/if}
        {#if uso}<span>{uso.llamadas} {uso.llamadas === 1 ? 'llamada' : 'llamadas'}</span>{/if}
        {#if tokens?.entrada != null || tokens?.salida != null}<span>{abreviarTokens((tokens.entrada ?? 0) + (tokens.salida ?? 0))} tokens registrados</span>{/if}
        {#if tokens?.cache_lectura != null}<span>{abreviarTokens(tokens.cache_lectura)} reutilizados</span>{/if}
        {#if tokens?.cache_escritura != null}<span>{abreviarTokens(tokens.cache_escritura)} guardados en caché</span>{/if}
      </div>
    {/if}
    {#if ultimo?.titulo || hito?.ultimo}
      <div class="ultimo">
        <small>Último paso</small>
        <span class="seleccionable">{ultimo?.titulo ?? hito?.ultimo}</span>
        {#if ultimo?.fallo}<small class="seleccionable">Por qué · {ultimo.fallo.causa}</small>{/if}
      </div>
    {/if}
  </div>
{/snippet}

{#snippet renglones(miembros: FilaAgente[])}
  <ul class="tarjetas">
    {#each miembros as fila (fila.id)}
      {@const cuota = cuotaDe(fila.id)}
      {@const cuenta = nombreCuenta(fila.id)}
      {@const recientes = historial.get(aliasAgente(fila.id))}
      {@const ultimo = recientes?.[0]}
      {@const modelo = fila.modelo ?? recientes?.find(c => c.modelo)?.modelo}
      <li class="tarjeta tarjeta-accion" data-entrada-tarjeta use:superficieTarjeta use:activarDesdeTexto use:fundirSeleccion={elegida?.id === fila.id}
        class:seleccionada={elegida?.id === fila.id}>
        <div class="cabecera-fila">
          <button class="agente abrir-tarjeta" data-agente={fila.id} aria-current={elegida?.id === fila.id ? 'true' : undefined}
            onclick={() => abrir(fila)} onkeydown={mover} oncontextmenu={e => menu(e, fila)}>
            <span class="icono">
              {#if fila.grupo === 'trabajando'}
                {#if animarOrbes && !movimientoReducido()}<Orbe estado="segundoPlano" tamano={30} decorativo />
                {:else}<PuntoAgente estado="Trabajando" animar={false} />{/if}
              {:else}<Icono nombre="agente" tamano={17} />{/if}
            </span>
            <span class="identidad">
              <strong>{fila.nombre}</strong>
              {#if fila.grupo === 'listos' && (cuenta || modelo)}<small>{[cuenta, modelo && `Último modelo · ${modelo}`].filter(Boolean).join(' · ')}</small>{/if}
            </span>
            <span class="estado" use:mostrarEstado={fila} class:en-marcha={fila.grupo === 'trabajando'}>
              <PuntoAgente estado={fila.estado} animar={visible()} />{fila.estado}
            </span>
            <span class="flecha-tarjeta" aria-hidden="true">↗</span>
          </button>
          {#if fila.accion && fila.grupo !== 'trabajando'}
            {@const texto = fila.accion === 'probar' ? 'Comprobar acceso' : textosAccion[fila.accion]}
            <button class="control-vista fantasma accion-fila" onclick={() => ejecutar(fila)} disabled={cargando || operacion?.pendiente}
              aria-label={`${texto} · ${fila.nombre}`}>{operacion?.id === fila.id && operacion.pendiente ? 'Procesando…' : texto}</button>
          {/if}
        </div>
        {#if fila.grupo === 'trabajando'}
          {#each fila.actividad ?? [] as trabajo}{@render corrida(trabajo, fila.id)}{/each}
        {:else if fila.motivo && fila.grupo !== 'ausentes'}
          <p class="motivo seleccionable">{fila.motivo}</p>
        {/if}
        {#if cuota || (ultimo && fila.grupo !== 'trabajando')}
          <div class="resumen-fila">
            <CuotaAgente {cuota} ahora={Math.max(armazon?.ahora() ?? 0, reloj)} compacta />
            {#if ultimo && fila.grupo !== 'trabajando'}
              <small use:mostrarResultado={{ agente: fila.id, corrida: ultimo }} >
                {textoCorrida(ultimo, armazon?.ahora() ?? reloj)}
              </small>
            {/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet detalle()}
  <aside class="vista-escritorio detalle" aria-label="Inspector de agentes">
    {#key elegida?.id}
    <div use:entradaInspector>
    {#if elegida}
      <h2>{elegida.nombre}</h2>
      {#if inspector}
        {@const Inspector = inspector}
        <Inspector fila={elegida} cuenta={nombreCuenta(elegida.id)} cuota={cuotaDe(elegida.id)}
          ahora={Math.max(armazon?.ahora() ?? 0, reloj)} historial={historial.get(aliasAgente(elegida.id))} instalacion={configuracionElegida?.instalacion} modelos={modeloDisponible}
          ejecutar={() => elegida && ejecutar(elegida)} bloqueado={cargando || !!operacion?.pendiente}
          operacion={operacion?.id === elegida.id ? operacion : undefined} />
      {:else}
        <p class="estado-inspector"><PuntoAgente estado={elegida.estado} animar={false} />{elegida.estado}</p>
      {/if}
    {:else}
      <h2>Inspector</h2>
      <p>Selecciona un agente para ver su configuración.</p>
    {/if}
    </div>
    {/key}
  </aside>
{/snippet}

<div class="vista-escritorio agentes" class:embebida={!armazon}>
  <BarraHerramientas titulo="Agentes">
    <button class="control-vista primaria-vista" use:relleno onclick={() => cargar(true)}
      disabled={!enEscritorio || cargando || operacion?.pendiente}>{cargando ? 'Detectando…' : 'Volver a detectar'}</button>
    <button class="control-vista" onclick={() => abrirHoja('Agregar agente personalizado')}
      disabled={!enEscritorio}>Agregar agente personalizado</button>
  </BarraHerramientas>
  <div class="espacio-trabajo">
    <div class="inventario">
      <span class="solo-lectores" role="status">{cargando ? 'Detectando agentes…' : ''}</span>
      <div class="filtro"><input bind:this={buscar} type="search" class="control-vista" aria-label="Buscar agentes" placeholder="Buscar agentes" bind:value={filtro} onkeydown={mover} /></div>
      <div class="lista" role="region" aria-label="Inventario de agentes" bind:this={lista}
        use:escalonarTarjetas={{ pantalla: armazon ? 'agentes' : 'registro-local', lista: !!inventario, visible: visible() }}>
        {#each Object.keys(gruposAgentes) as id (id)}{@render grupo(id as GrupoAgentes)}{/each}
        {#if !filtradas.length}
          {#if filtro}
            <EstadoVacio titulo="No se encontraron agentes"><button class="control-vista" onclick={() => { filtro = ''; buscar?.focus(); }}>Limpiar búsqueda</button></EstadoVacio>
          {:else if error}
            <EstadoVacio tipo="error" titulo="No se pudo cargar el registro"><button class="control-vista" disabled={cargando} onclick={() => cargar(true)}>Reintentar</button></EstadoVacio>
          {:else if !inventario}
            <p class="nota" role="status">{enEscritorio ? 'Consultando el registro local…' : 'La detección está disponible en la aplicación de escritorio.'}</p>
          {:else}
            <EstadoVacio titulo="No hay agentes registrados"><button class="control-vista" onclick={() => abrirHoja('Agregar agente personalizado')}>Agregar agente</button></EstadoVacio>
          {/if}
        {/if}
      </div>
      {#if error}<p class="nota error seleccionable" role="alert">{error}</p>{/if}
    </div>
    {#if sitioInspector}
      <div use:montarInspector={sitioInspector}>{@render detalle()}</div>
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
  .agentes { display:flex; flex-direction:column; height:100%; font-size:var(--f-base); font-variant-numeric:tabular-nums; }
  .embebida { height:auto; }
  .embebida .espacio-trabajo { min-height:320px; max-height:65vh; }
  .espacio-trabajo { display:flex; height:100%; min-height:0; container-type:inline-size; }
  .inventario { flex:1; min-width:0; overflow:auto; }
  .filtro { padding:8px 16px; border-bottom:1px solid var(--linea); }
  .filtro input { width:min(230px,100%); text-align:start; }
  .lista { padding:0 16px 12px; }
  section, details { border-bottom:1px solid var(--linea); padding-block:5px 8px; }
  :is(section h2, summary) { margin:0; padding:8px 0 6px; color:var(--txt2); font-size:var(--f-sec); font-weight:600; cursor:default; }
  :is(section h2, summary) > span { margin-left:4px; color:var(--txt3); font-size:var(--f-etiqueta); }
  ul { padding:0; margin:0; list-style:none; }
  ul.tarjetas { display:grid; gap:6px; padding-block:2px; }
  .tarjeta { border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:var(--r-control); }
  .tarjeta.seleccionada { border-color:var(--focus-line); }
  .cabecera-fila { display:flex; align-items:center; min-width:0; gap:6px; }
  button.agente { flex:1; display:flex; text-align:start; align-items:center; gap:8px; min-width:0; min-height:38px; padding:4px 8px; }
  .icono { display:grid; place-items:center; width:28px; height:28px; flex:none; color:var(--txt2); }
  .identidad { display:grid; flex:1; min-width:0; }
  strong { font-weight:600; overflow-wrap:anywhere; }
  small, .metadatos { font-size:var(--f-sec); color:var(--txt3); overflow-wrap:anywhere; }
  .estado, .estado-inspector { display:flex; align-items:center; gap:3px; font-size:var(--f-sec); color:var(--txt2); }
  .estado.en-marcha { color:var(--traza-en-curso); }
  .accion-fila { margin-inline-end:6px; font-size:var(--f-etiqueta); }
  @media (hover:hover) and (pointer:fine) {
    li:not(:hover,:focus-within) .accion-fila { opacity:0; }
  }

  .corrida, .resumen-fila, .motivo { margin:0; padding:5px 10px 8px 44px; }
  .corrida + .corrida { border-top:1px solid var(--linea); }
  .encabezado-corrida { display:flex; gap:8px; flex-wrap:wrap; align-items:center; justify-content:space-between; }
  .metadatos { display:flex; flex-wrap:wrap; gap:3px 10px; margin-block:4px; }
  .ultimo { display:grid; gap:3px; margin-block:7px 3px; }
  .resumen-fila { display:grid; gap:6px; }
  .resumen-fila:empty { display:none; }
  .motivo, .nota { color:var(--txt3); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .nota { margin:8px 16px; }
  .error { color:var(--rojo); white-space:pre-wrap; }
  .inspector-local { flex:0 0 34%; min-width:0; overflow:auto; border-left:1px solid var(--linea); }
  .detalle { background:var(--panel); padding:14px; font-variant-numeric:tabular-nums; }
  .detalle h2 { margin:0; font-size:16px; }
  .detalle p { margin:5px 0 9px; font-size:var(--f-sec); color:var(--txt2); }
  @container (max-width:380px) {
    .cabecera-fila { flex-wrap:wrap; gap:0; }
    .agente { flex-basis:100%; }
    .accion-fila { margin-inline-start:auto; }
  }
</style>
