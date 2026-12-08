<script lang="ts">
  import type { Snippet } from 'svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import TarjetaMetrica from '$lib/ui/pagina/TarjetaMetrica.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { agrupar, type ListadoConsumo } from '$lib/servicios/consumo';
  import { relleno } from '$lib/ui/movimiento';
  import { onMount } from 'svelte';
  import { servicioCuotas } from '../cuotas/servicio';
  import { nombres, ventanas, type CuentaCuota, type Lectura, type Proveedor } from '../cuotas/modelo';
  import { configurarCupos, estadoBloqueo, type EstadoCupos } from './cupos';
  import { estadoCupos, guardarCupos, cuentaCupos, confirmarCupo } from './servicio';
  import TarjetaEstado from '$lib/ui/pagina/TarjetaEstado.svelte';
  import ComoFunciona from '$lib/ui/pagina/ComoFunciona.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Gasto from './Gasto.svelte';
  import { presupuestoGasto, importeEditable, importeUSD } from './gasto';
  import { cuentasPorProveedor } from './herramientasModelo';
  const proveedores = ['codex', 'claude', 'agy'] as const;
  let { vista = 'cupos', controles }: { vista?: 'cupos' | 'gasto'; controles?: Snippet } = $props();
  const esGasto = $derived(vista === 'gasto');
  let estado = $state<EstadoCupos | null>(null);
  let cuentas = $state<CuentaCuota[]>([]);
  let cuentasLeidas = $state(false);
  let cuentasCargadas = $state(false);
  let consumo = $state.raw<ReturnType<typeof agrupar> | null>(null);
  let seleccion = $state('');
  const cuenta = $derived(cuentas.find(c => `${c.proveedor}:${c.id}` === seleccion));
  let clave = $state('');
  let lectura = $state<Lectura | null>(null);
  let recordar = $state(false);
  let usarTope = $state(false);
  let tope = $state<number | undefined>();
  let usarEscalera = $state(false);
  let usarGasto = $state(false);
  let diarioGasto = $state('');
  let invocacionGasto = $state('');
  let aceptadoGasto = $state(false);
  let modelos = $state<Record<Proveedor, string>>({ codex: '', claude: '', agy: '' });
  let confirmado = $state(false);
  let ocupado = $state(false);
  let error = $state('');
  let mensaje = $state('');
  let montado = true;
  const bloqueo = $derived(estado?.cuentas[clave]?.bloqueo);
  async function ejecutar(f: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true; error = ''; mensaje = '';
    try { await f(); } catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  function aplicar(e: EstadoCupos, seccion?: typeof vista) {
    estado = e;
    if (seccion !== 'gasto') {
      recordar = e.config.recordar;
      usarTope = e.config.diario !== null;
      tope = e.config.diario ?? undefined;
      usarEscalera = Object.keys(e.config.escalera).length > 0;
      modelos = { codex: e.config.escalera.codex?.join(', ') ?? '', claude: e.config.escalera.claude?.join(', ') ?? '', agy: e.config.escalera.agy?.join(', ') ?? '' };
    }
    if (seccion !== 'cupos') {
      usarGasto = !!e.config.gasto;
      diarioGasto = e.config.gasto ? importeEditable(e.config.gasto.diario_centavos) : '';
      invocacionGasto = e.config.gasto ? importeEditable(e.config.gasto.invocacion_centavos) : '';
      aceptadoGasto = e.config.gasto?.estimacion_aceptada ?? false;
    }
  }
  async function identificar(consultar = false) {
    clave = ''; lectura = null; confirmado = false;
    if (!cuenta) return;
    const resultado = await cuentaCupos(cuenta.proveedor, cuenta.id, consultar);
    if (montado) {
      clave = resultado.clave; estado = resultado.estado; lectura = resultado.lectura;
      if (consultar) mensaje = 'Consulta terminada. La caché de Cuotas dura cinco minutos; no se inició ninguna tarea.';
    }
  }
  async function cargar() {
    const e = await estadoCupos();
    if (!montado) return;
    aplicar(e);
  }
  async function cargarCuentas() {
    cuentasCargadas = true;
    const lista = await servicioCuotas.listar();
    if (!montado) return;
    cuentasLeidas = true;
    cuentas = lista; seleccion = lista[0] ? `${lista[0].proveedor}:${lista[0].id}` : '';
    await identificar();
  }
  async function cargarConsumo() {
    try {
      const listado = await invoke<ListadoConsumo>('listar_consumo');
      if (montado) consumo = agrupar(listado.filas, 'proveedor');
    } catch {
      if (montado) consumo = null;
    }
  }
  async function guardar() {
    const seccion = vista;
    // El servicio recibe el conjunto completo de reglas. Cada formulario guarda su parte.
    const reglas = seccion === 'cupos' ? configurarCupos(recordar, usarTope, tope, usarEscalera, modelos) : null;
    const presupuesto = seccion === 'gasto' && usarGasto ? presupuestoGasto(diarioGasto, invocacionGasto, aceptadoGasto) : undefined;
    const vigente = (await estadoCupos()).config;
    const { gasto, ...cupos } = vigente;
    const gastoGuardado = seccion === 'gasto' ? presupuesto : gasto;
    const e = await guardarCupos({ ...(reglas ?? cupos), ...(gastoGuardado ? { gasto: gastoGuardado } : {}) });
    if (montado) { aplicar(e, seccion); mensaje = 'Configuración guardada para las misiones de todos los proyectos de esta PC.'; }
  }
  async function confirmar() {
    if (!confirmado || !clave) return;
    const e = await confirmarCupo(clave);
    if (montado) { estado = e; confirmado = false; mensaje = 'Disponibilidad confirmada. Continúa la tarea desde Tareas cuando lo decidas.'; }
  }
  async function actualizar() {
    await cargar();
    if (montado && vista === 'cupos') {
      const [resultado] = await Promise.allSettled([cargarCuentas(), cargarConsumo()]);
      if (resultado.status === 'rejected') throw resultado.reason;
    }
  }
  onMount(() => { void ejecutar(actualizar); return () => { montado = false; }; });
  $effect(() => {
    if (vista === 'cupos' && estado && !cuentasCargadas && !ocupado) void ejecutar(cargarCuentas);
  });
</script>

<PaginaHerramienta titulo={esGasto ? 'Presupuesto' : 'Cupos y modelos'}
  descripcion={esGasto ? 'Configura las reservas estimadas de las misiones de Claude.' : 'Configura las reglas de las misiones y consulta la disponibilidad por cuenta.'}
  controles={esGasto ? undefined : controles} {ocupado}>
  {#snippet principal()}
    <button class="b primaria-vista" use:relleno type="submit" form="reglas-misiones" disabled={ocupado || !estado}>
      <EtiquetaRodante>{esGasto ? 'Guardar presupuesto' : 'Guardar reglas'}</EtiquetaRodante>
    </button>
  {/snippet}
  {#snippet secundarias()}
    <button class="b control-vista" data-cierra-popover disabled={ocupado} onclick={() => ejecutar(actualizar)}>Actualizar estado</button>
  {/snippet}
  {#snippet tarjetaEstado()}
    {#if esGasto && estado}
      <TarjetaEstado nombre="Límite de presupuesto estimado" activo={usarGasto} deshabilitado={ocupado}
        detalle={usarGasto ? 'Claude reserva un importe antes de cada invocación.' : 'Las próximas misiones quedan sin este límite si guardas el ajuste.'}
        alternar={() => usarGasto = !usarGasto} />
    {/if}
  {/snippet}
  {#snippet metricas()}
    {#if esGasto}
      {@const gasto = estado?.config.gasto}
      <TarjetaMetrica etiqueta="Reservado hoy" valor={estado && importeUSD(estado.reservado_centavos)} detalle="Asignación local" />
      <TarjetaMetrica etiqueta="Límite diario guardado" valor={gasto && importeUSD(gasto.diario_centavos)} />
      <TarjetaMetrica etiqueta="Máximo por invocación" valor={gasto && importeUSD(gasto.invocacion_centavos)} />
    {:else}
      {#each proveedores as proveedor (proveedor)}
        {@const resumen = estado && cuentasPorProveedor(proveedor, cuentas, estado)}
        <TarjetaMetrica etiqueta={`Llamadas registradas · ${nombres[proveedor]}`}
          valor={consumo && (consumo.find(grupo => grupo.clave === proveedor)?.recibos.length ?? 0)}
          detalle={cuentasLeidas && resumen ? `${resumen.cuentas.toLocaleString('es-CR')} cuentas · ${resumen.bloqueos.toLocaleString('es-CR')} bloqueos registrados` : undefined} />
      {/each}
      <TarjetaMetrica etiqueta="Invocaciones reservadas hoy" valor={estado?.invocaciones} detalle={estado?.config.diario ? `Límite guardado · ${estado.config.diario.toLocaleString('es-CR')}` : undefined} />
    {/if}
  {/snippet}
  {#if error}
    <Tarjeta><EstadoVacio tipo="error" titulo="No se pudo completar la operación" detalle={error}>
      <button class="b control-vista" disabled={ocupado} onclick={() => ejecutar(actualizar)}>Actualizar estado</button>
    </EstadoVacio></Tarjeta>
  {:else if !estado}
    <Tarjeta><EstadoVacio tipo="cargando" titulo={esGasto ? 'Cargando presupuesto…' : 'Cargando cupos…'} /></Tarjeta>
  {/if}
  {#if mensaje}<Tarjeta><p role="status">{mensaje}</p></Tarjeta>{/if}
  {#if estado}
    <div class="columnas">
      <Tarjeta titulo={esGasto ? 'Configuración del límite' : 'Reglas de invocación'}>
        <form id="reglas-misiones" onsubmit={e => { e.preventDefault(); void ejecutar(guardar); }}>
          <fieldset disabled={ocupado} aria-label={esGasto ? 'Presupuesto estimado' : 'Reglas de las próximas invocaciones'}>
            {#if esGasto}
              {#if usarGasto}
                <Gasto bind:diario={diarioGasto} bind:invocacion={invocacionGasto} bind:aceptado={aceptadoGasto} />
              {:else}
                <p>Activa el límite para editar los importes de Claude.</p>
              {/if}
            {:else}
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={recordar} />Recordar cuentas sin cuota y esperar su reinicio</label>
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={usarTope} />Limitar invocaciones por día</label>
              {#if usarTope}<label>Tope diario (00:00 UTC)<input type="number" min="1" max="1000000" step="1" required bind:value={tope} /></label>{/if}
              <label class="opcion"><input type="checkbox" role="switch" bind:checked={usarEscalera} />Usar una escalera de modelos</label>
              {#if usarEscalera}
                {#each proveedores as p (p)}<label>Modelos de {nombres[p]}<input type="text" maxlength="1031" bind:value={modelos[p]} /></label>{/each}
                <p class="ayuda">Escribe entre 2 y 8 modelos por proveedor, separados por comas y ordenados de menor a mayor costo.</p>
              {/if}
            {/if}
          </fieldset>
        </form>
      </Tarjeta>
      {#if !esGasto}
        <Tarjeta titulo="Disponibilidad por cuenta">
          {#if cuentas.length}
            <label>Cuenta<select disabled={ocupado} value={seleccion} onchange={e => { seleccion = e.currentTarget.value; void ejecutar(() => identificar()); }}>
              {#each cuentas as c (`${c.proveedor}:${c.id}`)}<option value={`${c.proveedor}:${c.id}`}>{nombres[c.proveedor]} · {c.nombre}</option>{/each}
            </select></label>
            {#if clave}
              <p role="status">{estadoBloqueo(bloqueo)}</p>
              {#if lectura}
                {#if lectura.motivo}<p role="status">{lectura.motivo}</p>{/if}
                <ul>{#each ventanas(lectura) as v}
                  {#if v.tokensLocales !== null}
                    <li>{v.nombre === 'Sesión' ? 'Últimas 5 horas' : 'Últimos 7 días'} · {v.tokensLocales.toLocaleString('es-CR')} tokens locales</li>
                  {:else}
                    <li>{v.nombre} · {v.restante === null ? v.motivo : `${v.restante}% disponible`} · Reinicio {v.reinicio}</li>
                  {/if}
                {/each}</ul>
              {/if}
              {#if cuenta?.proveedor === 'codex'}
                <button class="b control-vista" disabled={ocupado} onclick={() => ejecutar(() => identificar(true))}>Consultar disponibilidad en Cuotas</button>
              {:else}
                <p class="ayuda">Cuotas aún no puede confirmar la disponibilidad de este proveedor.</p>
              {/if}
              {#if bloqueo}
                <label class="opcion"><input type="checkbox" disabled={ocupado} bind:checked={confirmado} />Comprobé que esta cuenta volvió a tener cuota</label>
                <button class="b control-vista" disabled={ocupado || !confirmado} onclick={() => ejecutar(confirmar)}>Confirmar disponibilidad de esta cuenta</button>
              {/if}
            {/if}
          {:else if ocupado}
            <EstadoVacio tipo="cargando" titulo="Cargando cuentas…" />
          {:else}
            <EstadoVacio icono="modelo" titulo={cuentasLeidas ? 'Sin cuentas disponibles' : 'No se pudieron cargar las cuentas'}>
              <button class="b control-vista" onclick={() => ejecutar(actualizar)}>Actualizar estado</button>
            </EstadoVacio>
          {/if}
        </Tarjeta>
      {/if}
    </div>
  {/if}
  <ComoFunciona>
    {#if esGasto}
      <p>El límite diario se renueva a las 00:00 UTC. Solo aplica a Claude Code 2.1.217 o posterior. Con el límite activo, las misiones de Codex y Gravity se pausan antes de llamar al proveedor.</p>
      <p>Cada llamada reserva su importe completo, incluso si falla o usa menos. La última reserva se reduce al saldo disponible. Cambiar el límite conserva las reservas del día y las llamadas que ya comenzaron.</p>
    {:else}
      <p>Las reglas se aplican a las misiones de todos los proyectos de este equipo. El tope de invocaciones se comparte entre los proveedores y se renueva a las 00:00 UTC. Una reserva cuenta aunque el proceso falle al arrancar.</p>
      <p>Las llamadas por proveedor vienen de los recibos y del historial de intentos del motor. La reserva diaria corresponde a las reglas de Cupos.</p>
      <p>La escalera reemplaza el modelo elegido para cada rol. Si falla el CLI, el siguiente turno sube un peldaño. La falta de cuota o sesión conserva el modelo y el proveedor.</p>
      <p>Si habilitas el recuerdo, los bloqueos registrados pausan las misiones. Al llegar el reinicio o después de confirmar disponibilidad, usa Continuar en Tareas.</p>
    {/if}
  </ComoFunciona>
</PaginaHerramienta>

<style>
  fieldset { border:0; padding:0; margin:0; }
  .columnas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,20rem),1fr)); gap:14px; }
  label.opcion { display:flex; align-items:center; gap:10px; min-height:var(--h-control); color:var(--txt); }
  li + li { border-top:1px solid var(--linea); }
</style>
