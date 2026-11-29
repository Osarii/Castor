<script lang="ts">
  import { onMount } from 'svelte';
  import CuotaCuenta from '$lib/modulos/cuotas/CuotaCuenta.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
  import { nav, buscarProyecto, chats } from '$lib/estado';
  import { servicioCuentasCodex, type CuentaCodex, type ServicioCuentasCodex, type ServicioCuentasAgente } from '$lib/servicios/cuentasCodex';

  let { servicio = servicioCuentasCodex, proveedor = 'Codex', titulo = 'Cuentas de Codex', limitacion = '' }: { servicio?: ServicioCuentasCodex | ServicioCuentasAgente; proveedor?: string; titulo?: string; limitacion?: string } = $props();
  let cuentas = $state<CuentaCodex[]>([]);
  let nombre = $state('');
  let ocupado = $state(false);
  let cargado = $state(false);
  let error = $state('');
  let aviso = $state('');
  let esperando = $state<string[]>([]);
  const idTitulo = $props.id();
  async function abrirTerminal(e: Event, cuenta: CuentaCodex) {
    try {
      const repo = nav.proyecto ? buscarProyecto(nav.proyecto)?.repo || chats.contextos[nav.proyecto]?.repo : undefined;
      await abrirTerminalHumana(e, { repo, proveedor: proveedor === 'Claude' ? 'claude' : proveedor === 'Gravity' ? 'agy' : 'codex', cuenta: cuenta.id, nombreCuenta: cuenta.nombre });
    } catch (e) { error = String(e); }
  }

  async function refrescar() {
    cuentas = await servicio.listar();
    cargado = true;
  }

  async function ejecutar(accion: () => Promise<void>, fallo: string) {
    ocupado = true;
    error = '';
    aviso = '';
    try { await accion(); }
    catch { error = fallo; }
    finally { ocupado = false; }
  }

  function cargar() {
    return ejecutar(refrescar, 'No se pudieron cargar las cuentas. Comprueba que Quimera esté actualizado y pulsa «Actualizar».');
  }

  function crear(event: SubmitEvent) {
    event.preventDefault();
    if (!nombre.trim()) { error = 'Escribe un nombre para la cuenta.'; return; }
    return ejecutar(async () => {
      const cuenta = await servicio.crear(nombre);
      cuentas = [...cuentas, cuenta];
      nombre = '';
      aviso = `Cuenta «${cuenta.nombre}» creada. Pulsa «Iniciar sesión» para conectarla.`;
    }, 'No se pudo crear la cuenta. Usa un nombre que genere un identificador de hasta 32 letras, números o guiones y que no esté repetido.');
  }

  function iniciar(e: Event, cuenta: CuentaCodex) {
    if (!e.isTrusted) return;
    if (proveedor !== 'Gravity') return abrirTerminal(e, cuenta);
    return ejecutar(async () => {
      await servicio.iniciarSesion(cuenta.id);
      esperando = [...new Set([...esperando, cuenta.id])];
      aviso = 'Se ha solicitado abrir una Terminal nueva. Completa allí el inicio de sesión, vuelve a Quimera y pulsa «Comprobar».';
    }, `No se pudo abrir el inicio de sesión. Comprueba que ${proveedor} y Terminal estén disponibles y vuelve a intentarlo.`);
  }

  function comprobar(cuenta: CuentaCodex) {
    return ejecutar(async () => {
      const estado = await servicio.estado(cuenta.id);
      cuentas = cuentas.map((c) => c.id === cuenta.id ? { ...c, ...estado } : c);
      if (estado.sesion_iniciada) esperando = esperando.filter((id) => id !== cuenta.id);
      aviso = estado.sesion_iniciada ? `Sesión iniciada en «${cuenta.nombre}».` : 'La sesión aún no está iniciada. Complétala en Terminal y vuelve a comprobar.';
    }, `No se pudo comprobar la sesión de ${proveedor}. Comprueba que esté instalado y vuelve a pulsar «Comprobar».`);
  }

  function elegir(cuenta: CuentaCodex) {
    return ejecutar(async () => {
      await servicio.elegir(cuenta.id);
      cuentas = cuentas.map((c) => ({ ...c, elegida: c.id === cuenta.id }));
      aviso = `«${cuenta.nombre}» se usará por defecto para ${proveedor} en los nuevos objetivos.`;
    }, 'No se pudo elegir la cuenta. Pulsa «Actualizar» y vuelve a intentarlo.');
  }

  function eliminar(cuenta: CuentaCodex) {
    if (cuenta.predeterminada || !window.confirm(`¿Eliminar la cuenta «${cuenta.nombre}» y su sesión guardada? Esta acción no se puede deshacer.`)) return;
    return ejecutar(async () => {
      await servicio.eliminar(cuenta.id);
      cuentas = cuentas.filter((c) => c.id !== cuenta.id);
      esperando = esperando.filter((id) => id !== cuenta.id);
      aviso = `Cuenta «${cuenta.nombre}» eliminada.`;
      try { await refrescar(); }
      catch { error = 'La cuenta se eliminó, pero no se pudo actualizar la lista. Pulsa «Actualizar» para comprobar la cuenta por defecto.'; }
    }, 'No se pudo eliminar la cuenta. Pulsa «Actualizar» para comprobar si sigue disponible y vuelve a intentarlo.');
  }

  onMount(() => { void cargar(); });
</script>

<section class="cuentas" aria-labelledby={idTitulo}>
  <header>
    <div><h2 id={idTitulo}>{titulo}</h2><p>Elige la cuenta por defecto o selecciona otra al crear un objetivo. {limitacion}</p></div>
    <button type="button" class="b" disabled={ocupado} onclick={cargar}>Actualizar</button>
  </header>
  <p class="instruccion">{proveedor === 'Gravity' ? '«Iniciar sesión» abre la Terminal del sistema; Gravity no garantiza separación entre cuentas.' : '«Iniciar sesión» y «Abrir terminal» abren una terminal integrada, sin escribir comandos. Escribe tú el comando de acceso y pulsa «Comprobar» al terminar.'} {limitacion}</p>
  <form onsubmit={crear}>
    <label>Nombre de la cuenta<input bind:value={nombre} disabled={ocupado} required autocomplete="off" placeholder="Por ejemplo, Trabajo" /></label>
    <button type="submit" class="b primario" disabled={ocupado || !nombre.trim()}><Icono nombre="mas" />Crear cuenta</button>
  </form>
  {#if error}<p class="error" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
  <p class="aviso" role="status">{ocupado ? 'Trabajando…' : aviso}</p>
  {#if cargado && cuentas.length === 0}
    <p class="vacio">No hay cuentas disponibles. Pulsa «Actualizar» para buscar la predeterminada o crea una cuenta para iniciar sesión.</p>
  {:else if cargado}
    <ul aria-label={titulo}>
      {#each cuentas as cuenta (cuenta.id)}
        <li>
          <div class="datos">
            <div class="nombre"><h3>{cuenta.nombre}</h3>{#if cuenta.elegida}<span class="elegida"><Icono nombre="check" />Por defecto en Quimera</span>{/if}</div>
            <p class="estado" class:conectada={cuenta.sesion_iniciada}><Icono nombre={cuenta.sesion_iniciada ? 'hecho' : 'candado'} />{cuenta.sesion_iniciada ? 'Sesión iniciada' : 'Sin sesión iniciada'}</p>
            {#if cuenta.detalle}<p>{cuenta.detalle}</p>{/if}
            {#if limitacion}<p>{limitacion}</p>{/if}
            <code>{cuenta.ruta}</code>
            <CuotaCuenta proveedor={proveedor === 'Claude' ? 'claude' : proveedor === 'Gravity' ? 'agy' : 'codex'} cuenta={cuenta.id} />
            {#if cuenta.predeterminada}<p>Cuenta predeterminada del equipo. No se puede eliminar.</p>{/if}
            {#if esperando.includes(cuenta.id)}<p class="instruccion">Completa el acceso en Terminal y pulsa «Comprobar».</p>{/if}
          </div>
          <div class="acciones">
            {#if proveedor === 'Gravity'}<p>Gravity no garantiza separar cuentas; no se ofrece una terminal de cuenta aislada.</p>{:else}<button type="button" class="b" disabled={ocupado} aria-label={`Abrir terminal de ${proveedor}, ${cuenta.nombre}`} onclick={(e) => abrirTerminal(e, cuenta)}>Abrir terminal</button>{/if}
            <button type="button" class="b" disabled={ocupado} aria-label={`Iniciar sesión en ${cuenta.nombre}`} onclick={(e) => iniciar(e, cuenta)}>Iniciar sesión</button>
            <button type="button" class="b" disabled={ocupado} aria-label={`Comprobar ${cuenta.nombre}`} onclick={() => comprobar(cuenta)}>Comprobar</button>
            <button type="button" class="b" disabled={ocupado || cuenta.elegida} aria-label={`Elegir ${cuenta.nombre} por defecto`} onclick={() => elegir(cuenta)}>Elegir por defecto</button>
            {#if !cuenta.predeterminada}<button type="button" class="b eliminar" disabled={ocupado} aria-label={`Eliminar ${cuenta.nombre}`} onclick={() => eliminar(cuenta)}>Eliminar</button>{/if}
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .cuentas { padding: 24px; border: 1px solid var(--linea); border-radius: 14px; background: var(--panel); display: grid; gap: 16px; max-width: 960px; color: var(--txt); }
  header { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; }
  h2 { margin: 0 0 8px; font-size: 1.0625rem; }
  h3 { margin: 0; font-size: 1rem; overflow-wrap: anywhere; }
  p { margin: 0; font-size: 0.875rem; line-height: 1.45; color: var(--txt2); max-width: 72ch; overflow-wrap: anywhere; }
  .instruccion { padding: 12px; background: var(--campo); border-radius: 8px; }
  form { display: flex; align-items: flex-end; gap: 12px; }
  label { display: grid; gap: 8px; font-size: 0.875rem; font-weight: 600; flex: 1; min-width: 0; }
  input { width: 100%; min-width: 0; padding: 8px 12px; border: 1px solid var(--linea2); border-radius: 8px; background: var(--campo); color: var(--txt); font: inherit; }
  input::placeholder { color: var(--txt2); }
  ul { list-style: none; padding: 0; margin: 0; border: 1px solid var(--linea); border-radius: 12px; background: var(--panel); }
  li { display: grid; gap: 16px; padding: 16px; }
  li + li { border-top: 1px solid var(--linea); }
  .datos { display: grid; gap: 8px; min-width: 0; }
  .nombre, .estado, .elegida, .error { display: flex; align-items: center; gap: 8px; }
  .nombre, .acciones { flex-wrap: wrap; }
  .elegida { font-size: 0.75rem; color: var(--txt2); }
  .conectada { color: var(--ok); }
  code { font: 0.75rem/1.45 var(--mono); color: var(--txt2); overflow-wrap: anywhere; user-select: text; }
  .acciones { display: flex; gap: 8px; }
  .b { min-height: 36px; border-radius: 8px; }
  .eliminar, .error { color: var(--rojo); }
  .aviso:empty { display: none; }
  .vacio { padding: 24px 0; }
  button:focus-visible, input:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 2px; }
  button:disabled { opacity: .55; cursor: default; }
  @media (max-width: 720px) { .cuentas { padding: 16px; } form { align-items: stretch; flex-direction: column; } header { flex-wrap: wrap; } }
</style>
