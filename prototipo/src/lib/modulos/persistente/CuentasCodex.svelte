<script lang="ts">
  import { etiquetaSesion } from './cuentaEstado';
  import { onMount, type Snippet } from 'svelte';
  import CuotaCuenta from '$lib/modulos/cuotas/CuotaCuenta.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
  import { nav, buscarProyecto, chats } from '$lib/estado';
  import { crearServicioCuentasAgente, type CuentaCodex, type EstadoCuentaCodex, type ServicioCuentasAgente } from '$lib/servicios/cuentasCodex';
  import { nombres, type Proveedor } from '$lib/modulos/cuotas/modelo';
  import { servicioCuotas } from '$lib/modulos/cuotas/servicio';

  /** Al confirmar la sesión, la cuota de esa cuenta se vuelve a leer. */
  function refrescarCuota(id: string) { void servicioCuotas.consultar(proveedor, id).catch(() => {}); }

  let { servicio = crearServicioCuentasAgente('codex'), proveedor = 'codex', titulo = 'Cuentas de Codex', limitacion = '', avisosCuentas }: {
    servicio?: ServicioCuentasAgente; proveedor?: Proveedor; titulo?: string; limitacion?: string;
    avisosCuentas?: Snippet<[CuentaCodex[]]>;
  } = $props();
  const nombreProveedor = $derived(nombres[proveedor]);
  let cuentas = $state<CuentaCodex[]>([]);
  let nombre = $state('');
  let ocupado = $state(false);
  let cargado = $state(false);
  let error = $state('');
  let aviso = $state('');
  let esperando = $state<string[]>([]);
  const idTitulo = $props.id();
  async function abrirTerminal(e: Event, cuenta: CuentaCodex, iniciarSesion = false) {
    try {
      const repo = nav.proyecto ? buscarProyecto(nav.proyecto)?.repo || chats.contextos[nav.proyecto]?.repo : undefined;
      await abrirTerminalHumana(e, { repo, proveedor, cuenta: cuenta.id, nombreCuenta: cuenta.nombre, iniciarSesion });
      if (iniciarSesion) {
        esperando = [...new Set([...esperando, cuenta.id])];
        aviso = instruccionInicio(cuenta);
      }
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
    if (proveedor !== 'agy') return abrirTerminal(e, cuenta, true);
    return ejecutar(async () => {
      await servicio.iniciarSesion(cuenta.id);
      esperando = [...new Set([...esperando, cuenta.id])];
      aviso = 'Se ha solicitado abrir una Terminal nueva. Completa allí el inicio de sesión, vuelve a Quimera y pulsa «Comprobar».';
    }, `No se pudo abrir el inicio de sesión. Comprueba que ${nombreProveedor} y Terminal estén disponibles y vuelve a intentarlo.`);
  }

  function instruccionInicio(cuenta: CuentaCodex) {
    if (proveedor === 'claude' && !cuenta.predeterminada) {
      return 'Se abrió la terminal con «claude setup-token». Completa el acceso en el navegador, copia el token que aparece en la terminal y pégalo aquí abajo.';
    }
    return `Se abrió la terminal con el inicio de sesión de ${nombreProveedor}. Completa el acceso en el navegador y pulsa «Comprobar».`;
  }

  let tokens = $state<Record<string, string>>({});
  function guardarToken(event: SubmitEvent, cuenta: CuentaCodex) {
    event.preventDefault();
    const token = tokens[cuenta.id] ?? '';
    if (!token.trim()) { error = 'Pega el token que mostró la terminal.'; return; }
    return ejecutar(async () => {
      const estado = await servicio.guardarToken(cuenta.id, token);
      tokens = { ...tokens, [cuenta.id]: '' };
      cuentas = cuentas.map((c) => c.id === cuenta.id ? { ...c, ...estado } : c);
      if (estado.sesion_iniciada) { esperando = esperando.filter((id) => id !== cuenta.id); refrescarCuota(cuenta.id); }
      aviso = estado.sesion_iniciada ? `Token guardado. «${cuenta.nombre}» quedó conectada.` : `Token guardado, pero Claude no confirmó la sesión: ${estado.detalle}`;
    }, 'No se pudo guardar el token. Copia el token completo de la terminal y vuelve a intentarlo.');
  }

  function comprobar(cuenta: CuentaCodex) {
    return ejecutar(async () => {
      let estado: EstadoCuentaCodex;
      if (avisosCuentas) {
        await refrescar();
        const actualizada = cuentas.find((c) => c.id === cuenta.id);
        if (!actualizada) return;
        estado = actualizada;
      } else {
        estado = await servicio.estado(cuenta.id);
        cuentas = cuentas.map((c) => c.id === cuenta.id ? { ...c, ...estado } : c);
      }
      if (estado.sesion_iniciada) { esperando = esperando.filter((id) => id !== cuenta.id); refrescarCuota(cuenta.id); }
      aviso = estado.sesion_iniciada ? `Sesión iniciada en «${cuenta.nombre}».` : estado.detalle || etiquetaSesion(estado);
    }, `No se pudo comprobar la sesión de ${nombreProveedor}. Comprueba que esté instalado y vuelve a pulsar «Comprobar».`);
  }

  function elegir(cuenta: CuentaCodex) {
    return ejecutar(async () => {
      await servicio.elegir(cuenta.id);
      cuentas = cuentas.map((c) => ({ ...c, elegida: c.id === cuenta.id }));
      aviso = `«${cuenta.nombre}» se usará por defecto para ${nombreProveedor} en los nuevos objetivos.`;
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
    <div><h2 id={idTitulo}>{titulo}</h2><p>Elige la cuenta por defecto o selecciona otra al crear un objetivo.</p></div>
    <button type="button" class="b" disabled={ocupado} onclick={cargar}>Actualizar</button>
  </header>
  <p class="instruccion">{proveedor === 'agy' ? '«Iniciar sesión» abre la Terminal del sistema.' : proveedor === 'claude' ? '«Iniciar sesión» abre la terminal con el acceso de Claude. En una cuenta propia, pega aquí el token que muestra y quedará lista también para las corridas.' : '«Iniciar sesión» abre la terminal con el acceso de Codex. Al terminar en el navegador, pulsa «Comprobar».'} {limitacion}</p>
  <form onsubmit={crear}>
    <label>Nombre de la cuenta<input bind:value={nombre} disabled={ocupado} required autocomplete="off" placeholder="Por ejemplo, Trabajo" /></label>
    <button type="submit" class="b primario" disabled={ocupado || !nombre.trim()}><Icono nombre="mas" />Crear cuenta</button>
  </form>
  {#if error}<p class="error" role="alert"><Icono nombre="alerta" />{error}</p>{/if}
  <p class="aviso" role="status">{ocupado ? 'Trabajando…' : aviso}</p>
  {@render avisosCuentas?.(cuentas)}
  {#if cargado && cuentas.length === 0}
    <p class="vacio">No hay cuentas disponibles. Pulsa «Actualizar» para buscar la predeterminada o crea una cuenta para iniciar sesión.</p>
  {:else if cargado}
    <ul aria-label={titulo}>
      {#each cuentas as cuenta (cuenta.id)}
        {@const estado = proveedor === 'agy' && cuenta.estado_sesion === 'no_comprobable'
          ? 'Sesión por comprobar'
          : proveedor === 'agy' && cuenta.estado_sesion === 'error_de_ejecucion'
            ? cuenta.detalle
            : etiquetaSesion(cuenta)}
        <li>
          <div class="datos">
            <div class="nombre"><h3>{cuenta.nombre}</h3>{#if cuenta.elegida}<span class="elegida"><Icono nombre="check" />Por defecto en Quimera</span>{/if}</div>
            <p class="estado" class:conectada={cuenta.sesion_iniciada}><Icono nombre={cuenta.sesion_iniciada ? 'hecho' : 'candado'} />{estado}{#if cuenta.sesion_iniciada && cuenta.correo}<span class="correo">· {cuenta.correo}</span>{/if}</p>
            {#if cuenta.detalle && cuenta.detalle !== estado}<p>{cuenta.detalle}</p>{/if}
            <code>{cuenta.ruta}</code>
            <CuotaCuenta {proveedor} cuenta={cuenta.id} conectada={cuenta.sesion_iniciada} />
            {#if cuenta.predeterminada}<p>Cuenta predeterminada del equipo. No se puede eliminar.</p>{/if}
            {#if esperando.includes(cuenta.id)}<p class="instruccion">{instruccionInicio(cuenta)}</p>{/if}
            {#if proveedor === 'claude' && !cuenta.predeterminada && !cuenta.sesion_iniciada}
              <form class="token" onsubmit={(e) => guardarToken(e, cuenta)}>
                <label>Token de «claude setup-token»<input type="password" bind:value={tokens[cuenta.id]} disabled={ocupado} autocomplete="off" spellcheck="false" placeholder="sk-ant-oat…" /></label>
                <button type="submit" class="b" disabled={ocupado || !(tokens[cuenta.id] ?? '').trim()}>Guardar token</button>
              </form>
            {/if}
          </div>
          <div class="acciones">
            {#if proveedor !== 'agy'}<button type="button" class="b" disabled={ocupado} aria-label={`Abrir terminal de ${nombreProveedor}, ${cuenta.nombre}`} onclick={(e) => abrirTerminal(e, cuenta)}>Abrir terminal</button>{/if}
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
  .cuentas { padding: 24px; border: 1px solid var(--linea); border-radius: 14px; background: var(--panel); display: grid; gap: 16px; color: var(--txt); }
  header { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; }
  h2 { margin: 0 0 8px; font-size: 1.0625rem; }
  h3 { margin: 0; font-size: 1rem; overflow-wrap: anywhere; }
  p { margin: 0; font-size: 0.875rem; line-height: 1.45; color: var(--txt2); max-width: 72ch; overflow-wrap: anywhere; }
  .instruccion { padding: 12px; background: var(--campo); border-radius: 8px; }
  form { display: flex; align-items: flex-end; gap: 12px; }
  label { display: grid; gap: 8px; font-size: 0.875rem; font-weight: 600; flex: 1; min-width: 0; }
  input { width: 100%; min-width: 0; padding: 8px 12px; border: 1px solid var(--linea2); border-radius: 8px; background: var(--campo); color: var(--txt); font: inherit; }
  input::placeholder { color: var(--txt2); }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 460px), 1fr)); gap: 12px; list-style: none; padding: 0; margin: 0; }
  li { display: grid; gap: 16px; padding: 16px; align-content: space-between; min-width: 0; border: 1px solid var(--linea); border-radius: 12px; }
  .datos { display: grid; gap: 8px; min-width: 0; }
  .nombre, .estado, .elegida, .error { display: flex; align-items: center; gap: 8px; }
  .nombre, .acciones { flex-wrap: wrap; }
  .elegida { font-size: 0.75rem; color: var(--txt2); }
  .conectada { color: var(--txt2); }
  .correo { color: var(--txt); user-select: text; overflow-wrap: anywhere; }
  code { font: 0.75rem/1.45 var(--mono); color: var(--txt2); overflow-wrap: anywhere; user-select: text; }
  .acciones { display: flex; gap: 8px; }
  .b { min-height: 36px; border-radius: 8px; }
  .eliminar, .error { color: var(--rojo); }
  .aviso:empty { display: none; }
  .vacio { padding: 24px 0; }
  .token { align-items: flex-end; }
  button:focus-visible, input:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 2px; }
  button:disabled { opacity: .55; cursor: default; }
  @media (max-width: 720px) { .cuentas { padding: 16px; } form { align-items: stretch; flex-direction: column; } header { flex-wrap: wrap; } }
</style>
