<script lang="ts">
  import { onMount } from 'svelte';
  import { servicioCuotas } from '../cuotas/servicio';
  import { nombres, ventanas, type CuentaCuota, type Lectura, type Proveedor } from '../cuotas/modelo';
  import { configurarCupos, estadoBloqueo, type EstadoCupos } from './cupos';
  import { estadoCupos, guardarCupos, cuentaCupos, confirmarCupo } from './servicio';
  import Gasto from './Gasto.svelte';
  import { presupuestoGasto, importeEditable } from './gasto';
  let estado = $state<EstadoCupos | null>(null);
  let cuentas = $state<CuentaCuota[]>([]);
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
  function aplicar(e: EstadoCupos) {
    estado = e; recordar = e.config.recordar; usarTope = e.config.diario !== null;
    tope = e.config.diario ?? undefined; usarEscalera = Object.keys(e.config.escalera).length > 0;
    modelos = { codex: e.config.escalera.codex?.join(', ') ?? '', claude: e.config.escalera.claude?.join(', ') ?? '', agy: e.config.escalera.agy?.join(', ') ?? '' };
    usarGasto = !!e.config.gasto;
    diarioGasto = e.config.gasto ? importeEditable(e.config.gasto.diario_centavos) : '';
    invocacionGasto = e.config.gasto ? importeEditable(e.config.gasto.invocacion_centavos) : '';
    aceptadoGasto = e.config.gasto?.estimacion_aceptada ?? false;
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
    const lista = await servicioCuotas.listar();
    if (!montado) return;
    cuentas = lista; seleccion = lista[0] ? `${lista[0].proveedor}:${lista[0].id}` : '';
    await identificar();
  }
  async function guardar() {
    const config = configurarCupos(recordar, usarTope, tope, usarEscalera, modelos);
    if (usarGasto) config.gasto = presupuestoGasto(diarioGasto, invocacionGasto, aceptadoGasto);
    const e = await guardarCupos(config);
    if (montado) { aplicar(e); mensaje = 'Configuración guardada para las misiones de todos los proyectos de esta PC.'; }
  }
  async function confirmar() {
    if (!confirmado || !clave) return;
    const e = await confirmarCupo(clave);
    if (montado) { estado = e; confirmado = false; mensaje = 'Disponibilidad confirmada. Continúa la tarea desde Tareas cuando lo decidas.'; }
  }
  onMount(() => { void ejecutar(cargar); return () => { montado = false; }; });
</script>

<section aria-label="Cupos y modelos" aria-busy={ocupado}>
  <h3>Cupos y modelos</h3>
  <p>Control local de las misiones de todos los proyectos de esta PC. Todo comienza desactivado. No cambia el chat ni las terminales manuales.</p>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if mensaje}<p role="status">{mensaje}</p>{/if}
  {#if estado}
    <form onsubmit={e => { e.preventDefault(); void ejecutar(guardar); }}>
      <fieldset disabled={ocupado}>
        <legend>Reglas de las próximas invocaciones</legend>
        <label class="opcion"><input type="checkbox" bind:checked={recordar} />Recordar cuentas sin cuota y esperar su reinicio</label>
        <label class="opcion"><input type="checkbox" bind:checked={usarTope} />Limitar invocaciones por día</label>
        {#if usarTope}<label>Tope diario (00:00 UTC)<input type="number" min="1" max="1000000" step="1" required bind:value={tope} /></label>{/if}
        <p class="ayuda">{estado.invocaciones} invocaciones reservadas hoy mientras estos controles estuvieron activos. Incluye supervisor, implementador, auditor y redactor de plantillas; una reserva cuenta aunque el proceso falle al arrancar. No es un límite en dinero.</p>
        <Gasto bind:activo={usarGasto} bind:diario={diarioGasto} bind:invocacion={invocacionGasto} bind:aceptado={aceptadoGasto} reservado={estado.reservado_centavos} />
        <label class="opcion"><input type="checkbox" bind:checked={usarEscalera} />Usar una escalera de modelos</label>
        {#if usarEscalera}
          <p class="ayuda">Ordena de menor a mayor costo, con comas (entre 2 y 8 modelos por proveedor). Deja vacío para conservar su modelo habitual. Quimera no consulta precios. Reemplaza el modelo elegido para cada rol y sube un peldaño en el próximo turno si el CLI falla; nunca repite aquí la ejecución ni escala por falta de cuota o sesión.</p>
          {#each ['codex', 'claude', 'agy'] as p}<label>Modelos de {nombres[p as Proveedor]}<input type="text" maxlength="1031" bind:value={modelos[p as Proveedor]} /></label>{/each}
        {/if}
        <button type="submit">Guardar reglas</button>
      </fieldset>
    </form>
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
  {/if}
  <button disabled={ocupado} onclick={() => ejecutar(cargar)}>Actualizar estado</button>
</section>

<style>
  section,fieldset { display:grid;gap:12px;min-width:0; }
  section { padding-block:20px;border-top:1px solid var(--linea); }
  h3,h4,p { margin:0; }
  h3,h4 { font-size:var(--f-base); }
  p { line-height:1.5;max-width:72ch;overflow-wrap:anywhere; }
  .ayuda { color:var(--txt2);font-size:var(--f-sec); }
  fieldset { border:0;padding:0;margin:0; }
  legend { margin-bottom:12px;font-size:var(--f-sec);color:var(--txt2); }
  label { display:grid;gap:6px;font-size:var(--f-sec);color:var(--txt2); }
  .opcion { display:flex;align-items:center;gap:10px;min-height:2.75rem;color:var(--txt); }
  input[type='checkbox'] { flex:none;accent-color:var(--pri); }
  input:not([type='checkbox']),select,button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);min-height:2.75rem;padding:8px 12px;max-width:100%;min-width:0; }
  input:not([type='checkbox']),select { width:100%;box-sizing:border-box; }
  button { cursor:pointer;justify-self:start; }
  button:hover:not(:disabled) { background:var(--hover); }
  :disabled { opacity:.6;cursor:default; }
  :is(input,select,button):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  .acciones { display:flex;flex-wrap:wrap;gap:10px; }
</style>
