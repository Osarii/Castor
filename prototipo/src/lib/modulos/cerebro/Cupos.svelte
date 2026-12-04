<script lang="ts">
  import { onMount } from 'svelte';
  import { servicioCuotas } from '../cuotas/servicio';
  import { nombres, ventanas, type CuentaCuota, type Lectura, type Proveedor } from '../cuotas/modelo';
  import { configurarCupos, estadoBloqueo, type EstadoCupos } from './cupos';
  import { estadoCupos, guardarCupos, cuentaCupos, confirmarCupo } from './servicio';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Gasto from './Gasto.svelte';
  import { presupuestoGasto, importeEditable } from './gasto';
  let { vista = 'cupos' }: { vista?: 'cupos' | 'gasto' } = $props();
  let estado = $state<EstadoCupos | null>(null);
  let cuentas = $state<CuentaCuota[]>([]);
  let cuentasCargadas = $state(false);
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
    cuentas = lista; seleccion = lista[0] ? `${lista[0].proveedor}:${lista[0].id}` : '';
    await identificar();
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
    if (montado && vista === 'cupos') await cargarCuentas();
  }
  onMount(() => { void ejecutar(actualizar); return () => { montado = false; }; });
  $effect(() => {
    if (vista === 'cupos' && estado && !cuentasCargadas && !ocupado) void ejecutar(cargarCuentas);
  });
</script>

<section aria-label={vista === 'gasto' ? 'Presupuesto estimado' : 'Cupos y modelos'} aria-busy={ocupado}>
  {#if vista === 'cupos'}<p>Control local de las misiones de todos los proyectos de esta PC. Todo comienza desactivado. No cambia el chat ni las terminales manuales.</p>{/if}
  <p class="ayuda">Tope en dinero: solo Claude (estimado); Codex y Gravity: solo tope de invocaciones. El tope diario de invocaciones es compartido por los tres proveedores.</p>
  {#if error}<EstadoVacio tipo="error" titulo="No se pudieron actualizar los cupos" detalle={error} />{:else if ocupado && !estado}<EstadoVacio tipo="cargando" titulo="Cargando cupos…" />{/if}
  {#if mensaje}<p role="status">{mensaje}</p>{/if}
  {#if estado}
    <form onsubmit={e => { e.preventDefault(); void ejecutar(guardar); }}>
      <fieldset disabled={ocupado}>
        {#if vista === 'gasto'}
          <Gasto bind:activo={usarGasto} bind:diario={diarioGasto} bind:invocacion={invocacionGasto} bind:aceptado={aceptadoGasto} reservado={estado.reservado_centavos} />
        {:else}
        <legend>Reglas de las próximas invocaciones</legend>
        <label class="opcion"><input type="checkbox" bind:checked={recordar} />Recordar cuentas sin cuota y esperar su reinicio</label>
        <label class="opcion"><input type="checkbox" bind:checked={usarTope} />Limitar invocaciones por día</label>
        {#if usarTope}<label>Tope diario (00:00 UTC)<input type="number" min="1" max="1000000" step="1" required bind:value={tope} /></label>{/if}
        <p class="ayuda">{estado.invocaciones} invocaciones reservadas hoy mientras estos controles estuvieron activos. Incluye supervisor, implementador, auditor y redactor de plantillas; una reserva cuenta aunque el proceso falle al arrancar. No es un límite en dinero.</p>
        <label class="opcion"><input type="checkbox" bind:checked={usarEscalera} />Usar una escalera de modelos</label>
        {#if usarEscalera}
          <p class="ayuda">Ordena de menor a mayor costo, con comas (entre 2 y 8 modelos por proveedor). Deja vacío para conservar su modelo habitual. Quimera no consulta precios. Reemplaza el modelo elegido para cada rol y sube un peldaño en el próximo turno si el CLI falla; nunca repite aquí la ejecución ni escala por falta de cuota o sesión.</p>
          {#each ['codex', 'claude', 'agy'] as p}<label>Modelos de {nombres[p as Proveedor]}<input type="text" maxlength="1031" bind:value={modelos[p as Proveedor]} /></label>{/each}
        {/if}
        {/if}
        <button class="b primaria-vista" type="submit">{vista === 'gasto' ? 'Guardar presupuesto' : 'Guardar reglas'}</button>
      </fieldset>
    </form>
    {#if vista === 'cupos'}
    <section class="disponibilidad" aria-label="Disponibilidad por cuenta">
    <h4>Disponibilidad por cuenta</h4>
    <label>Cuenta<select disabled={ocupado || !cuentas.length} value={seleccion} onchange={e => { seleccion = e.currentTarget.value; void ejecutar(() => identificar()); }}>
      {#each cuentas as c (`${c.proveedor}:${c.id}`)}<option value={`${c.proveedor}:${c.id}`}>{nombres[c.proveedor]} · {c.nombre}</option>{/each}
    </select></label>
    {#if !cuentas.length}<p class="ayuda">No se pudieron cargar cuentas. Actualiza el estado para volver a intentarlo.</p>{/if}
    {#if clave}
      <p role="status">{estadoBloqueo(bloqueo)}</p>
      {#if !estado.config.recordar}<p class="ayuda">El recuerdo de cuota está desactivado: los bloqueos guardados no frenan las misiones.</p>{/if}
      <div class="acciones">
        <button disabled={ocupado || cuenta?.proveedor !== 'codex'} onclick={() => ejecutar(() => identificar(true))}>Consultar disponibilidad en Cuotas</button>
      </div>
      {#if cuenta?.proveedor !== 'codex'}<p class="ayuda">Cuotas todavía no puede confirmar la disponibilidad de este proveedor. Si no hay fecha de reinicio, compruébala fuera de Quimera.</p>{/if}
      {#if lectura}
        {#if lectura.motivo}<p role="status">{lectura.motivo}</p>{/if}
        {#each ventanas(lectura) as v}<p class="ayuda">{v.nombre}: {v.restante === null ? v.motivo : `${v.restante}% disponible`} · reinicio: {v.reinicio}</p>{/each}
      {/if}
      {#if bloqueo}
        <label class="opcion"><input type="checkbox" disabled={ocupado} bind:checked={confirmado} />Comprobé que esta cuenta volvió a tener cuota</label>
        <button disabled={ocupado || !confirmado} onclick={() => ejecutar(confirmar)}>Confirmar disponibilidad de esta cuenta</button>
      {/if}
    {/if}
    <p class="ayuda">Un bloqueo pausa la tarea sin cambiar de proveedor. Al llegar el reinicio informado, o después de confirmar disponibilidad, usa Continuar en Tareas. No se reanuda sola.</p>
    </section>
    {/if}
  {/if}
  <BarraAcciones etiqueta="Actualizar cupos"><button class="b" disabled={ocupado} onclick={() => ejecutar(actualizar)}>Actualizar estado</button></BarraAcciones>
</section>

<style>
  fieldset { border:0;padding:0;margin:0; }
  legend { margin-bottom:.75rem;font-size:var(--f-sec);color:var(--txt2); }
  .opcion { display:flex;align-items:center;gap:.625rem;min-height:var(--h-control);color:var(--txt); }
  button { justify-self:start; }
  .disponibilidad { border-top:1px solid var(--borde-vista); padding-top:8px; }
</style>
