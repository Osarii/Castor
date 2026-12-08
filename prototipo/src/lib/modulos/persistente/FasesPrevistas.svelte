<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Decisiones } from '$lib/modulos/asistente/coordinador/decisionesModelo';
  import { invoke } from '@tauri-apps/api/core';
  import { plegable } from '$lib/ui/transicion';
  import { aparecer, relleno } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { editarEstructura, explicitarDependencias, lineas, AREAS_FASE, type EstadoFasesPrevistas } from './planFasesModelo';
  import PastillaAreaFase from './PastillaAreaFase.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import SelectorCuentaFase from './SelectorCuentaFase.svelte';
  import { cuentasElegibles, cuentasFasesParaEnvio, cuentasParaReparto, NOMBRE_PROVEEDOR, proveedorDeAgente, type CuentasPorProveedor } from './cuentasFaseModelo';
  import { crearServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import {
    planificarFases,
    mejorarPromptFases,
    type RevisionFases,
    type FasePrevista,
    type AgentePlan,
  } from '$lib/servicios/vistaFases';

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
    alCambiarEstado,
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
    planificarConDecisiones?: (pedido: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modelo?: string) =>
      Promise<{ fases?: FasePrevista[]; decisiones?: Decisiones; aviso?: string; pregunta?: string }>;
    editarDecisiones?: Snippet<[Decisiones, string, boolean, FasePrevista[]]>;
    decisiones?: Decisiones;
    alCambiarFases?: (origen: string, destino: string, accion: 'unir' | 'partir') => void;
    /** Cuando es true, la ventana contenedora muestra los botones principales de planificar y crear. */
    accionesExternas?: boolean;
    alCambiarEstado?: (estado: EstadoFasesPrevistas) => void;
  } = $props();

  const proveedor = $derived(proveedorDeAgente(agente));
  let proveedorPlan = $state<AgentePlan>('codex');
  const directos = { ollama: 'Ollama (local)', deepseek: 'DeepSeek API', openrouter: 'OpenRouter API' };
  const esDirecto = $derived(Object.hasOwn(directos, proveedorPlan));
  const proveedorCuenta = $derived(proveedorDeAgente(proveedorPlan));
  $effect(() => {
    if (agente === 'gemini' || agente === 'personalizado') proveedorPlan = agente;
    else if (proveedor) proveedorPlan = proveedor;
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
      if (proveedorPlan === id) { modelos = lista; modeloPlan = lista.length === 1 ? lista[0] : ''; }
    } catch (e) {
      if (proveedorPlan === id) errorModelos = e instanceof Error ? e.message : String(e);
    } finally {
      if (proveedorPlan === id) cargandoModelos = false;
    }
  }

  $effect(() => {
    const id = proveedorPlan;
    modelos = []; modeloPlan = ''; errorModelos = ''; cargandoModelos = false;
    if (esDirecto) void cargarModelos(id);
  });
  $effect(() => {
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
  $effect(() => { proveedorPlan; cuentaPlanificacion = ''; confirmado = false; });
  let original = $state('');
  let aceptado = $state('');
  let planificado = $state('');
  let avisoDecisiones = $state('');
  let pregunta = $state('');
  $effect(() => {
    prompt; repo; proveedor; proveedorPlan; proyectoPlan;
    confirmado = false; original = ''; aceptado = ''; planificado = ''; fases = [];
    decisiones = undefined; avisoDecisiones = ''; pregunta = '';
  });
  let cargando = $state(false);
  let error = $state<string | null>(null);
  let fases = $state<FasePrevista[]>([]);
  let creando = $state(false);
  let errorCrear = $state('');
  const textoPlan = $derived((original ? aceptado : prompt).trim());
  const planListo = $derived(fases.length > 0 && aceptado.trim() === planificado);
  const faltaPlan = $derived.by(() => {
    if (planListo) return '';
    if (!repo.trim()) return 'Falta elegir la carpeta';
    if (!textoPlan) return 'Falta describir qué debe hacer';
    if (proveedorCuenta && !cuentaPlanificacion) return 'Falta elegir la cuenta';
    if (esDirecto && !modeloPlan) return 'Falta elegir el modelo';
    if (!confirmado) return 'Falta autorizar la planificación';
    return '';
  });
  const puedePlanificar = $derived(!cargando && !creando && !faltaPlan);
  const puedeCrear = $derived(planListo && !creando && !cargando && !cargandoCuentas);

  $effect(() => {
    alCambiarEstado?.({
      tieneOriginal: Boolean(original),
      planListo,
      cargando,
      creando,
      puedePlanificar,
      puedeCrear,
      faltaPlan,
    });
  });

  export function planificar() {
    if (!puedePlanificar) return;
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

  function entrar(nodo: HTMLElement) {
    if (document.activeElement?.matches(':focus-visible')) return;
    if (planificarConDecisiones) return aparecer(nodo, { vars: { y: 4, opacidad: 0 }, dur: .14 });
    return aparecer(nodo, movimientoReducido()
      ? { vars: { opacidad: 0 }, dur: .12, fundirReducido: true }
      : { vars: { y: 4, opacidad: 0 }, dur: .22 });
  }

  async function detallar(mejorar: boolean) {
    if (cargando || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan)) return;
    const texto = (mejorar ? prompt : aceptado).trim();
    const ruta = repo.trim();
    const agenteConsultado = proveedorPlan;
    const pedido = prompt;
    const proyectoConsultado = proyectoPlan;
    if (!texto || !ruta) return;
    cargando = true;
    error = null;
    pregunta = '';
    try {
      if (mejorar) {
        const propuesta = await mejorarPromptFases(texto, ruta, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, proyectoConsultado);
        if (prompt === pedido && repo.trim() === ruta && proveedorPlan === agenteConsultado && proyectoPlan === proyectoConsultado) {
          original = texto; aceptado = propuesta; planificado = ''; fases = [];
        }
      } else {
        const resultado = planificarConDecisiones
          ? await planificarConDecisiones(texto, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined)
          : { fases: await planificarFases(texto, ruta, agenteConsultado, cuentaConsulta, confirmado, modeloPlan || undefined, proyectoPlan) };
        if (prompt === pedido && repo.trim() === ruta && proveedorPlan === agenteConsultado && proyectoPlan === proyectoConsultado) {
          pregunta = resultado.pregunta ?? '';
          decisiones = resultado.decisiones;
          avisoDecisiones = resultado.aviso ?? '';
          fases = explicitarDependencias(resultado.fases ?? []);
          planificado = pregunta ? '' : texto;
        }
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      cargando = false;
    }
  }

  async function crearObjetivo() {
    if (creando || !fases.length || aceptado.trim() !== planificado) return;
    errorCrear = '';
    const concurrencia = Number(concurrenciaMaximaFases);
    if (!onCrear || !Number.isInteger(concurrencia) || concurrencia < 1 || concurrencia > 4) {
      errorCrear = 'Configura una concurrencia entre 1 y 4.';
      return;
    }
    if (repartirCuentas && proveedor && !todasCuentas[proveedor]) await cargarCuentas(proveedor);
    if (repartirCuentas && proveedor && errorCuentas) {
      errorCrear = errorCuentas;
      return;
    }
    creando = true;
    try {
      const opciones: RevisionFases = {
        prompt: planificado,
        fasesEditadas: $state.snapshot(fases),
        concurrenciaMaximaFases: concurrencia,
        repartirCuentas,
        cuentasFases: cuentasFasesParaEnvio(cuentasFases, fases.filter(f => {
          const p = proveedorDeAgente(f.agente ?? agente);
          return p && cuentasElegibles(p, todasCuentas).some(c => c.id === cuentasFases[f.id]);
        }).map(f => f.id)),
        cuentasReparto: repartirCuentas ? cuentasParaReparto(todasCuentas) : undefined,
      };
      await onCrear?.(opciones, decisiones ? $state.snapshot(decisiones) : undefined);
    } catch (e) {
      errorCrear = e instanceof Error ? e.message : String(e);
    } finally {
      creando = false;
    }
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
  {#if pregunta}<p class="fp-detalle seleccionable" role="status">{pregunta}</p>{/if}
  {#if !original}
    {#if !repo.trim()}<p class="fp-detalle">Indica la carpeta del repositorio para preparar el plan.</p>{/if}
    {#if accionesExternas}
      <div class="fp-cab">
        <button type="button" class="control-vista"
          disabled={cargando || !repo.trim() || !prompt.trim() || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan)}
          onclick={() => void detallar(true)}>{cargando ? 'Revisando el pedido…' : 'Revisar pedido con IA'}</button>
      </div>
    {:else}
      <button type="button" class="control-vista primaria-vista" use:relleno
        disabled={cargando || !repo.trim() || !prompt.trim() || !cuentaConsulta || !confirmado || (esDirecto && !modeloPlan)}
        onclick={() => void detallar(true)}>{cargando ? 'Revisando el pedido…' : 'Revisar pedido con IA'}</button>
    {/if}
  {:else}
    <div class="pedidos" use:entrar>
      <label>Pedido original<textarea rows="4" readonly value={original}></textarea></label>
      <label>Especificación para el plan<textarea rows="4" bind:value={aceptado} disabled={cargando || creando}></textarea></label>
    </div>
    <div class="fp-cab">
      <button type="button" class="control-vista" disabled={cargando || creando || aceptado === original} onclick={() => (aceptado = original)}>Usar el original</button>
      {#if !accionesExternas}
        <button type="button" class="control-vista"
          disabled={cargando || creando || !aceptado.trim() || !confirmado}
          onclick={() => void detallar(false)}>{cargando ? 'Planificando…' : 'Aceptar pedido y planificar'}</button>
      {/if}
    </div>
  {/if}

  {#if fases.length > 0 && aceptado.trim() === planificado}
    <div class="revision" use:entrar>
      {#if errorCrear}<p class="fp-error" role="alert">{errorCrear}</p>{/if}
      {#if decisiones && editarDecisiones}{@render editarDecisiones(decisiones, avisoDecisiones, creando || cargando, fases)}{/if}
      <h3>Fases previstas</h3>
      {#if fases.length === 1}<p class="fp-detalle">{fases[0].motivo_fase_unica}</p>{/if}
      <ol class="fp-lista" aria-label="Fases previstas">
        {#each fases as fase, i (fase.id)}
          {@const ejecutor = proveedorDeAgente(fase.agente ?? agente)}
          <li class="fp-item">
            <details use:plegable>
              <summary class="fp-tit"><strong>{i + 1}. {fase.titulo}</strong><PastillaAreaFase area={fase.area} /></summary>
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
                    cuentas={cuentasElegibles(ejecutor, todasCuentas)} bind:cuenta={cuentasFases[fase.id]} deshabilitado={cargandoCuentas} />
                {/if}
              </fieldset>
            </details>
            <p class="fp-detalle">{fase.objetivo || fase.detalle}</p>
            <div class="edicion-fase" aria-label={'Editar orden de ' + fase.titulo}>
              <button type="button" class="control-vista" disabled={creando || i === 0} onclick={() => (fases = editarEstructura(fases, i, 'subir'))}>Subir</button>
              <button type="button" class="control-vista" disabled={creando || i === fases.length - 1} onclick={() => (fases = editarEstructura(fases, i, 'bajar'))}>Bajar</button>
              <button type="button" class="control-vista" disabled={creando || fases.length <= 2 || fases[i + 1]?.area !== fase.area} onclick={() => cambiarEstructura(i, 'unir')}>Unir con la siguiente</button>
              <button type="button" class="control-vista" disabled={creando || fases.length === 6} onclick={() => cambiarEstructura(i, 'partir')}>Partir</button>
            </div>
          </li>
        {/each}
      </ol>
      <p class="fp-detalle">{accionesExternas ? 'Al crear se autoriza' : 'Empezar autoriza'} el primer intento de cada fase revisada y consume cuota según las cuentas de ejecución y los límites configurados.</p>
      {#if !accionesExternas}
        <button type="button" class="control-vista primaria-vista" use:relleno disabled={creando || cargando || cargandoCuentas} onclick={() => void crearObjetivo()}>
          <Icono nombre={creando ? 'girando' : 'nodo'} clase={creando ? 'gira' : ''} />
          {creando ? 'Guardando…' : 'Empezar'}
        </button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .fases-previstas, .revision, fieldset { display: grid; gap: 10px; }
  .fases-previstas { padding: 12px; border: 1px solid var(--linea); border-radius: var(--r-md); background: var(--panel); }
  .pedidos { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(215px, 100%), 1fr)); gap: 10px; }
  label { display: grid; gap: 4px; font-size: .8125rem; }
  h3 { margin: 0; font-size: .875rem; }
  label:has(input[type="checkbox"]) { display: flex; align-items: center; gap: 8px; }
  textarea, select, input:not([type="checkbox"]) { width: 100%; font: inherit; color: var(--txt); background: var(--campo); border: 1px solid var(--linea2); border-radius: var(--r-sm); padding: 6px 8px; }
  .fp-cab, .edicion-fase { display: flex; gap: 6px; flex-wrap: wrap; }
  .fp-error { margin: 0; padding: 8px; color: var(--rojo); background: var(--rojof); }
  .fp-lista { list-style: none; margin: 0; padding: 0; }
  .fp-item { display: grid; gap: 5px; padding: 6px 0; border-bottom: 1px solid var(--linea); }
  .fp-tit { cursor: default; min-height: 30px; padding-block: 5px; font-size: .8125rem; }
  .fp-detalle { margin: 0; font-size: .8125rem; color: var(--txt2); }
  fieldset { border: 0; margin: 0; padding: 6px 0; min-inline-size: 0; }
</style>
