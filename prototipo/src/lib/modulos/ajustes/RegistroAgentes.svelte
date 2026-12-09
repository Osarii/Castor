<script lang="ts">
  import { getContext, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { consultarAccesosAgentes, consultarRegistro, type EstadoAgente, type LlaveAgente } from '$lib/servicios/registroAgentes';
  import { crearServicioCuentasAgente, type CuentaCodex, type ProveedorCuenta } from '$lib/servicios/cuentasCodex';
  import { lecturasCuotas } from '../cuotas/estado';
  import { ventanas } from '../cuotas/modelo';
  import { servicioCuotas } from '../cuotas/servicio';
  import { conPlazo } from '$lib/util/conPlazo';
  import { MODELOS_SUGERIDOS } from '$lib/util/rolesAgentes';
  import { plegable } from '$lib/ui/transicion';
  import { relleno, segmentado, superficieHover } from '$lib/ui/movimiento';
  import { entrarFilas } from '$lib/ui/movimiento/vista.svelte';
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import { abrirTareaTablero } from '$lib/shell/accionesSeccion';
  import { enEscritorio, interfaz } from '$lib/shell/escritorio.svelte';
  import type { estadoAgente } from '$lib/shell/armazonModelo';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import PuntoAgente from '$lib/ui/PuntoAgente.svelte';
  import HojaAgente from './HojaAgente.svelte';
  import {
    accesoAgente, capacidadesAgente, gruposAgentes, guias, perfilAgente, presentarAgente, proveedorCuenta, proveedorLlave, textosAccion,
    type AccionAgente, type FilaAgente, type GrupoAgentes, type InstalacionAgente,
  } from './registroAgentesModelo';

  const armazon = getContext<{
    registro: () => EstadoAgente[] | undefined;
    accesos: () => LlaveAgente[] | undefined;
    actividadVigente: () => boolean;
    actividad: (id: string) => ReturnType<typeof estadoAgente> | undefined;
    actualizar: (filas: EstadoAgente[] | undefined, llaves: LlaveAgente[] | undefined) => void;
    inspector: () => HTMLElement | undefined;
    abrirInspector: () => void;
  }>('quimera:agentes');
  let agentes = $state.raw<EstadoAgente[]>();
  let llavesLocales = $state.raw<LlaveAgente[]>();
  let cuentas = $state.raw<Partial<Record<ProveedorCuenta, CuentaCodex[]>>>({});
  let cargando = $state(false), error = $state(''), filtro = $state('');
  let local = $state(''), desplegado = $state(false);
  let lista = $state<HTMLElement>(), buscar = $state<HTMLInputElement>();
  let hoja = $state<{ titulo: string; proveedor?: string }>();
  let origenHoja: HTMLElement | undefined;
  let consulta = $state(0);
  let instalacion = $state.raw<InstalacionAgente | null>(null);
  let modelos = $state.raw<string[]>();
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
    return presentarAgente(agente, acceso, armazon?.actividad(agente.id), armazon?.actividadVigente() ?? false);
  }));
  const filtradas = $derived(filas.filter(f => f.nombre.toLocaleLowerCase('es-CR').includes(filtro.trim().toLocaleLowerCase('es-CR'))));
  const elegida = $derived(filas.find(f => f.id === (armazon ? interfaz.agente : local)));
  $effect(() => {
    if (elegida?.grupo === 'ausentes') desplegado = true;
  });
  const cuenta = $derived(elegida && cuentaLocal(elegida.id));
  const modeloDisponible = $derived(elegida?.id === 'ollama' ? modelosOllama : modelos);
  const proveedor = $derived(elegida && proveedorCuenta[elegida.id]);
  const llaveActual = $derived(elegida && llaveDe(elegida.id));
  const cuentaCuota = $derived(llaveActual?.modo === 'api_key' ? undefined : cuenta?.id);
  const cuota = $derived(proveedor && cuentaCuota && $lecturasCuotas[`${proveedor}:${cuentaCuota}`]);
  const limites = $derived(cuota ? ventanas(cuota).filter(v => v.restante != null && !v.reinicioPasado) : []);
  const sitioInspector = $derived(armazon?.inspector());
  $effect(() => {
    const p = proveedor, c = cuentaCuota;
    if (p && c && enEscritorio && !untrack(() => cuota)) void servicioCuotas.consultar(p, c).catch(() => {});
  });

  $effect(() => {
    if (!armazon || !interfaz.accionAgentes || !enEscritorio) return;
    const accion = interfaz.accionAgentes;
    interfaz.accionAgentes = '';
    untrack(() => {
      if (accion === 'agentes-detectar') void cargar();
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

  function comprobarOllama() {
    return consultaOllama ??= invoke<string[]>('modelos_planificador_api', { agente: 'ollama' })
      .then(lista => { modelosOllama = lista; ollamaDisponible = true; })
      .catch(e => { modelosOllama = undefined; ollamaDisponible = false; throw e; })
      .finally(() => { consultaOllama = undefined; });
  }

  async function cargar() {
    if (cargando) return;
    cargando = true; error = '';
    try {
      const [registro, accesos] = await Promise.allSettled([consultarRegistro(), consultarAccesosAgentes()]);
      if (registro.status === 'fulfilled') agentes = registro.value;
      if (accesos.status === 'fulfilled') llavesLocales = accesos.value;
      armazon?.actualizar(registro.status === 'fulfilled' ? registro.value : undefined,
        accesos.status === 'fulfilled' ? accesos.value : undefined);
      error = [registro, accesos].flatMap(r => r.status === 'rejected' ? [String(r.reason)] : []).join('\n');
      consulta++;
      if (agentes?.some(a => a.id === 'ollama' && a.instalado)) void comprobarOllama().catch(() => {});
    } finally { cargando = false; }
  }
  $effect(() => { if (enEscritorio) untrack(() => void cargar()); });

  const proveedoresInstalados = $derived((inventario ?? []).flatMap(a => a.instalado && proveedorCuenta[a.id] ? [proveedorCuenta[a.id]!] : []).join(','));
  $effect(() => {
    const ids = proveedoresInstalados;
    void consulta;
    if (!ids || !enEscritorio) return;
    let vigente = true;
    void Promise.all((ids.split(',') as ProveedorCuenta[]).map(async id => {
      const servicio = crearServicioCuentasAgente(id);
      const leidas = await conPlazo(servicio.listar(), 'Las cuentas no respondieron.').catch(() => undefined);
      return [id, leidas] as const;
    })).then(valor => { if (vigente) cuentas = Object.fromEntries(valor); });
    return () => { vigente = false; };
  });

  const idElegido = $derived(elegida?.id);
  const instalado = $derived(elegida?.instalado);
  const accesoActivo = $derived(elegida?.activo);
  const esApi = $derived(elegida?.api);
  $effect(() => {
    const id = idElegido;
    void consulta;
    let vigente = true;
    instalacion = null;
    modelos = undefined;
    if (id && instalado) void invoke<InstalacionAgente | null>('agente_instalacion', { id })
      .then(r => { if (vigente) instalacion = r; }).catch(() => {});
    if (id && esApi && accesoActivo) void invoke<string[]>('modelos_planificador_api', { agente: id })
      .then(r => { if (vigente) modelos = r; }).catch(() => {});
    return () => { vigente = false; };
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
    void cargar();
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
        await cargar();
        texto = 'Llave activada.';
      } else if (proveedorApi && llaveDe(fila.id) && (fila.api || llaveDe(fila.id)?.modo === 'api_key')) {
        const r = await invoke<{ fila: LlaveAgente; error?: string }>('api_key_probar', { proveedor: proveedorApi });
        await cargar();
        if (r.fila.estado !== 'valida') throw new Error(r.error || 'No se pudo validar la llave.');
        texto = 'El proveedor confirmó la llave.';
      } else if (fila.id === 'ollama') {
        await comprobarOllama();
        texto = 'Ollama respondió.';
      } else if (proveedor && cuenta && !cuenta.predeterminada) {
        const estado = await crearServicioCuentasAgente(proveedor).estado(cuenta.id);
        await cargar();
        texto = estado.sesion_iniciada ? 'Sesión confirmada.' : 'No se pudo confirmar el acceso.';
      } else {
        const detectados = await consultarRegistro();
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

  function montarInspector(nodo: HTMLElement, destino: HTMLElement) {
    destino.append(nodo);
    return { destroy: () => nodo.remove() };
  }
</script>

{#snippet grupo(id: GrupoAgentes)}
  {@const miembros = filtradas.filter(f => f.grupo === id)}
  {#if miembros.length}
    {#if id === 'ausentes'}
      <details use:plegable open={desplegado || !!filtro} ontoggle={e => { if (!filtro) desplegado = e.currentTarget.open; }}>
        <summary>{gruposAgentes[id]} <span>{miembros.length}</span></summary>
        {#if miembros.some(f => !f.planifica && f.id !== 'personalizado')}<p class="nota">Integración pendiente en Quimera para {miembros.filter(f => !f.planifica && f.id !== 'personalizado').map(f => f.nombre).join(', ')}.</p>{/if}
        {@render renglones(miembros)}
      </details>
    {:else}
      <section aria-label={gruposAgentes[id]}>
        <h2>{gruposAgentes[id]} <span>{miembros.length}</span></h2>
        {#if id === 'pendientes' && miembros.some(f => !f.planifica)}<p class="nota">Integración pendiente en Quimera para {miembros.filter(f => !f.planifica).map(f => f.nombre).join(', ')}.</p>{/if}
        {@render renglones(miembros)}
      </section>
    {/if}
  {/if}
{/snippet}

{#snippet renglones(miembros: FilaAgente[])}
  <ul use:entrarFilas={80}>
    {#each miembros as fila (fila.id)}
      {@const llave = llaveDe(fila.id)}
      {@const perfil = cuentaLocal(fila.id)}
      {@const cuentaVisible = llave?.modo === 'api_key' ? `Llave configurada · ${llave.ultimos}`
        : !fila.api && fila.activo && perfil?.sesion_iniciada ? `Perfil local · ${perfil.nombre}` : undefined}
      <li data-fila>
        <button class="fila-vista agente" data-agente aria-current={elegida?.id === fila.id ? 'true' : undefined}
          use:superficieHover onclick={() => abrir(fila)} onkeydown={mover} oncontextmenu={e => menu(e, fila)}>
          <span class="icono"><Icono nombre="agente" tamano={19} /></span>
          <span class="identidad"><strong>{fila.nombre}</strong>
            {#if fila.modelo || cuentaVisible}<small>{[fila.modelo, cuentaVisible].filter(Boolean).join(' · ')}</small>{/if}
          </span>
          <span class="estado"><span><PuntoAgente estado={fila.estado} />{fila.estado}</span>
            {#if fila.subtitulo}<small class="subtitulo" title={fila.subtitulo}>{fila.subtitulo}</small>
            {:else if fila.motivo}<small>{fila.motivo}</small>{/if}
          </span>
        </button>
        {#if fila.accion && (fila.grupo === 'ausentes' || !fila.activo)}
          <button class="control-vista fantasma accion-fila" onclick={() => ejecutar(fila)} disabled={cargando || operacion?.pendiente}
            aria-label={`${textosAccion[fila.accion]} · ${fila.nombre}`}>{operacion?.id === fila.id && operacion.pendiente ? 'Procesando…' : textosAccion[fila.accion]}</button>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet detalle()}
  <aside class="vista-escritorio detalle" aria-label="Inspector de agentes">
    {#if elegida}
      {@const sugeridos = MODELOS_SUGERIDOS[elegida.id as keyof typeof MODELOS_SUGERIDOS]}
      <h2>{elegida.nombre}</h2>
      <p class="estado-inspector"><PuntoAgente estado={elegida.estado} />{elegida.estado}</p>
      {#each elegida.actividad ?? [] as trabajo}
        <dl class="actividad">
          <dt>Proyecto</dt><dd>{trabajo.proyecto}</dd>
          {#if trabajo.objetivo}<dt>Objetivo</dt><dd>{trabajo.objetivo}</dd>{/if}
          {#if trabajo.fase}<dt>Fase</dt><dd>{trabajo.fase.texto}</dd>{/if}
          {#if trabajo.etapa}<dt>Etapa</dt><dd>{trabajo.etapa}</dd>{/if}
        </dl>
        {#if trabajo.fase}
          {@const destino = trabajo.fase.destino}
          <button class="control-vista" aria-label={`Ir a la fase · ${trabajo.proyecto} · ${trabajo.fase.texto}`}
            onclick={() => abrirTareaTablero(...destino)}>Ir a la fase</button>
        {/if}
      {/each}
      {#if elegida.motivo}<p class="seleccionable nota">{elegida.motivo}</p>{/if}
      {#if elegida.accion}
        <button class="control-vista" onclick={() => elegida && ejecutar(elegida)} disabled={cargando || operacion?.pendiente}>
          {operacion?.id === elegida.id && operacion.pendiente ? 'Procesando…' : textosAccion[elegida.accion]}
        </button>
      {/if}
      {#if operacion?.id === elegida.id}<p class="seleccionable" role={operacion.error ? 'alert' : 'status'}>{operacion.texto}</p>{/if}
      <dl>
        <dt>Instalación</dt><dd>{elegida.api ? 'Servicio por API' : elegida.instalado ? 'Detectada' : 'Ausente'}</dd>
        <dt>Ejecutable</dt><dd class="ruta seleccionable">{instalacion?.ruta ?? 'Sin dato'}</dd>
        <dt>Versión</dt><dd>{instalacion?.version ?? 'Sin dato'}</dd>
        <dt>Acceso</dt><dd>{elegida.activo ? 'Activo' : elegida.accion ? 'Requiere atención' : 'Sin dato'}</dd>
        <dt>{llaveActual?.modo === 'api_key' ? 'Llave activa en Ajustes' : 'Cuenta comprobada'}</dt>
        <dd>{llaveActual?.modo === 'api_key' ? `•••• ${llaveActual.ultimos}` : cuenta?.sesion_iniciada ? cuenta.nombre : 'Sin dato'}</dd>
        <dt>Cuota y reinicio</dt>
        <dd>{#each limites as v (v.nombre)}<div>{v.nombre} · {v.restante} % disponible<br />Reinicio · {v.reinicio}</div>{:else}Sin dato{/each}</dd>
        <dt>Modelo en uso</dt><dd>{elegida.modelo ?? 'Sin dato'}</dd>
        <dt>Modelos disponibles</dt><dd class="seleccionable">{modeloDisponible ? modeloDisponible.join('\n') || 'Ninguno informado' : 'Sin dato'}</dd>
        {#if sugeridos?.length}<dt>Modelos sugeridos</dt><dd>{sugeridos.map(m => m.valor).join('\n')}</dd>{/if}
        <dt>En Quimera</dt><dd>{capacidadesAgente(elegida)}</dd>
      </dl>
    {:else}
      <h2>Inspector</h2>
      <p>Selecciona un agente para ver su acceso y sus capacidades.</p>
    {/if}
  </aside>
{/snippet}

<div class="vista-escritorio agentes" class:embebida={!armazon}>
  <BarraHerramientas titulo="Agentes">
    <button class="control-vista primaria-vista" use:relleno onclick={cargar}
      disabled={!enEscritorio || cargando || operacion?.pendiente}>{cargando ? 'Detectando…' : 'Volver a detectar'}</button>
    <button class="control-vista" onclick={() => abrirHoja('Agregar agente personalizado')}
      disabled={!enEscritorio}>Agregar agente personalizado</button>
  </BarraHerramientas>
  <div class="espacio-trabajo">
    <div class="inventario">
      <span class="solo-lectores" role="status">{cargando ? 'Detectando agentes…' : ''}</span>
      <div class="filtro"><input bind:this={buscar} type="search" class="control-vista" aria-label="Buscar agentes" placeholder="Buscar agentes" bind:value={filtro} onkeydown={mover} /></div>
      <div class="lista" role="region" aria-label="Inventario de agentes" bind:this={lista} use:segmentado={{ valor: elegida?.id, actual: true, rapido: true }}>
        {#each Object.keys(gruposAgentes) as id (id)}{@render grupo(id as GrupoAgentes)}{/each}
        {#if !filtradas.length}
          <p class="nota" role="status">{cargando ? 'Consultando el registro local…' : filtro ? 'No se encontraron agentes.' : 'Registro de agentes: Sin dato.'}</p>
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
{#if hoja}<HojaAgente {...hoja} cerrar={cerrarHoja} alGuardar={cerrarHoja} />{/if}

<style>
  .agentes { display:flex; flex-direction:column; height:100%; font-size:var(--f-base); font-variant-numeric:tabular-nums; }
  .embebida { height:auto; }
  .embebida .espacio-trabajo { min-height:320px; max-height:65vh; }
  .espacio-trabajo { display:flex; height:100%; min-height:0; container-type:inline-size; }
  .inventario { flex:1; min-width:0; overflow:auto; }
  .filtro { padding:7px 12px; border-bottom:1px solid var(--linea); }
  .filtro input { width:min(230px,100%); text-align:start; }
  .lista { padding-bottom:12px; }
  section, details { border-bottom:1px solid var(--linea); }
  :is(section h2, summary) { position:relative; margin:0; padding:9px 12px 5px; color:var(--txt2); font-size:var(--f-sec); font-weight:600; }
  :is(section h2, summary) > span { margin-left:4px; color:var(--txt3); font-size:var(--f-etiqueta); }
  ul { padding:0; margin:0; list-style:none; }
  li { display:flex; align-items:stretch; position:relative; gap:6px; border-top:1px solid var(--linea); }
  button.agente { position:relative; z-index:1; flex:1; display:flex; text-align:start; width:100%; align-items:center; gap:9px; min-width:0; min-height:48px; padding:7px 12px; isolation:isolate; }
  .lista:global([data-pastilla]) button.agente[aria-current] { background:transparent; }
  .icono { display:grid; place-items:center; width:28px; height:28px; flex:none; color:var(--txt2); }
  .identidad { display:grid; flex:1; min-width:0; }
  strong { font-weight:600; overflow-wrap:anywhere; }
  small { font-size:var(--f-etiqueta); color:var(--txt3); overflow-wrap:anywhere; }
  .subtitulo { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .estado { display:grid; text-align:end; min-width:0; max-width:47%; color:var(--txt2); font-size:var(--f-sec); }
  .estado > span, .estado-inspector { display:flex; justify-content:flex-end; align-items:center; }
  .accion-fila { align-self:center; margin-inline-end:8px; font-size:var(--f-etiqueta); }
  .nota { color:var(--txt3); font-size:var(--f-sec); margin:5px 12px 9px; overflow-wrap:anywhere; }
  .error { color:var(--rojo); white-space:pre-wrap; }
  .inspector-local { flex:0 0 34%; min-width:0; overflow:auto; border-left:1px solid var(--linea); }
  .detalle { background:var(--panel); padding:14px; font-variant-numeric:tabular-nums; }
  .detalle h2 { margin:0; font-size:16px; }
  .detalle p { font-size:var(--f-sec); margin:5px 0 9px; color:var(--txt2); overflow-wrap:anywhere; }
  .detalle .estado-inspector { justify-content:flex-start; gap:4px; }
  .detalle [role='alert'] { color:var(--rojo); }
  dl { margin:12px 0 0; font-size:var(--f-sec); }
  dl.actividad { display:grid; grid-template-columns:auto minmax(0,1fr); gap:4px 10px; border-top:1px solid var(--linea); padding-top:7px; margin-bottom:7px; }
  .actividad dt,.actividad dd { border:0; padding:0; margin:0; }
  dt { border-top:1px solid var(--linea); padding-top:7px; color:var(--txt3); }
  dd { margin:3px 0 8px; white-space:pre-wrap; overflow-wrap:anywhere; }
  @container (max-width:380px) {
    li { flex-wrap:wrap; gap:0; }
    .accion-fila { margin-inline-start:auto; margin-block-end:4px; }
    .agente { min-width:90%; }
  }
</style>
