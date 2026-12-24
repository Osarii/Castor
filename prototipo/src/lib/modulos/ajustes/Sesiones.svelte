<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { consultarRegistro, type EstadoAgente } from '$lib/servicios/registroAgentes';
  import { esMac } from '$lib/shell/escritorio.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
  import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
  import { ControlCuentas } from '$lib/modulos/persistente/controlCuentas.svelte';
  import { lecturasCuotas } from '$lib/modulos/cuotas/estado';
  import { servicioCuotas } from '$lib/modulos/cuotas/servicio';
  import { nombres, type Proveedor } from '$lib/modulos/cuotas/modelo';
  import { filasCuota } from '$lib/modulos/cuotas/cuotasVistaModelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import DetalleTecnico from '$lib/modulos/persistente/DetalleTecnico.svelte';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import SelectorAjuste from './SelectorAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import Anillo from './dibujo/Anillo.svelte';

  const id = $props.id();
  const controles = { codex: new ControlCuentas('codex'), claude: new ControlCuentas('claude'), agy: new ControlCuentas('agy') };
  const lista = Object.values(controles);

  type Situacion = 'lista' | 'pide' | 'entra' | 'falta' | 'duda';
  type Punto = { clave: string; nombre: string; perfil: string; situacion: Situacion; dice: string; control?: ControlCuentas; cuenta?: CuentaCodex };
  const tonos: Record<Situacion, TonoLado> = { lista: 'lista', pide: 'atencion', entra: 'curso', falta: 'pendiente', duda: 'pendiente' };

  let gemini = $state.raw<EstadoAgente>();
  let geminiLeido = $state(false), iniciando = $state(false), errorGemini = $state(''), avisoGemini = $state(''), falloGemini = $state(false);
  async function leerGemini(renovar = false) {
    falloGemini = false;
    try { gemini = (await consultarRegistro(renovar)).find(a => a.id === 'gemini'); }
    catch { falloGemini = true; }
    geminiLeido = true;
  }
  async function iniciarGemini() {
    iniciando = true; errorGemini = ''; avisoGemini = '';
    try { await invoke('gemini_iniciar_sesion'); avisoGemini = 'Seguí las instrucciones de Gemini CLI en la terminal para entrar.'; }
    catch (e) { errorGemini = String(e); }
    finally { iniciando = false; }
  }

  const puntos = $derived.by((): Punto[] => {
    const cuentas = lista.flatMap(control => control.cuentas.map((cuenta): Punto => {
      const situacion: Situacion = cuenta.sesion_iniciada ? 'lista' : control.esperando.includes(cuenta.id) ? 'entra'
        : cuenta.estado_sesion === 'no_instalado' ? 'falta' : control.estado(cuenta) === 'Sin sesión iniciada' ? 'pide' : 'duda';
      return { clave: `${control.proveedor}:${cuenta.id}`, nombre: control.nombre, perfil: cuenta.nombre, situacion, control, cuenta,
        dice: { lista: 'Sesión activa', pide: 'Iniciá sesión', entra: 'Entrando…', falta: 'Sin instalar', duda: control.estado(cuenta) }[situacion] };
    }));
    if (!geminiLeido) return cuentas;
    const situacion: Situacion = falloGemini ? 'duda' : !gemini?.instalado ? 'falta' : gemini.estado_sesion === 'sesion_activa' ? 'lista' : gemini.estado_sesion === 'sin_sesion' ? 'pide' : 'duda';
    return [...cuentas, { clave: 'gemini', nombre: 'Gemini', perfil: '', situacion,
      dice: { lista: 'Sesión activa', pide: 'Iniciá sesión', entra: '', falta: 'Sin instalar', duda: 'No se puede comprobar' }[situacion] }];
  });
  let elegida = $state('');
  const pide = $derived(puntos.filter(p => p.situacion === 'pide'));
  const entrando = $derived(puntos.find(p => p.situacion === 'entra'));
  const activas = $derived(puntos.filter(p => p.situacion === 'lista').length);
  const activo = $derived(puntos.find(p => p.clave === elegida) ?? entrando ?? pide[0] ?? puntos[0]);
  const cargando = $derived(lista.some(c => c.ocupado && !c.cargado) || !geminiLeido);
  const sinLeer = $derived(lista.filter(c => c.error && !c.cargado));
  const titulo = $derived(sinLeer.length && !cargando ? (sinLeer.length === 1 ? `No se pudo leer ${sinLeer[0].nombre}` : 'No se pudieron leer las cuentas') : !puntos.length ? (cargando ? 'Leyendo tus cuentas' : 'No se pudieron leer las cuentas')
    : entrando ? `Terminá de entrar a ${entrando.nombre}` : pide.length === 1 ? `${pide[0].nombre} necesita que entrés`
    : pide.length ? `${pide.length} cuentas necesitan que entrés` : activas ? 'Tus cuentas están listas' : 'Ninguna sesión confirmada');
  const detalle = $derived(!puntos.length || sinLeer.length ? undefined : entrando ? 'Cuando terminés, tocá «Comprobar».'
    : activas ? `${activas === 1 ? 'Hay una cuenta que puede' : `Hay ${activas} cuentas que pueden`} trabajar.` : 'Elegí una cuenta para entrar.');
  // Un lado por cuenta. La figura necesita seis para reconocerse.
  const lados = $derived([...puntos.map(p => tonos[p.situacion]), ...Array<TonoLado>(Math.max(0, 6 - puntos.length)).fill('pendiente')].slice(0, 12));

  const cuota = $derived.by(() => {
    const p = activo;
    if (!p?.control || !p.cuenta?.sesion_iniciada) return '';
    const [fila] = filasCuota([{ proveedor: p.control.proveedor, id: p.cuenta.id, nombre: p.cuenta.nombre }], $lecturasCuotas);
    return fila.agotada ? ' Sin cuota por ahora.' : fila.restante === null ? '' : ` Le queda ${Math.round(fila.restante)} % de cuota.`;
  });
  $effect(() => {
    const p = activo;
    if (p?.control && p.cuenta?.sesion_iniciada && !$lecturasCuotas[p.clave]) void servicioCuotas.consultarEnSegundoPlano(p.control.proveedor, p.cuenta.id).catch(() => {});
  });

  function actualizar() { void Promise.all([...lista.map(c => c.cargar()), leerGemini(true)]); }

  let agregando = $state(false), nuevoEn = $state<Proveedor>('codex'), nombre = $state('');
  async function crear(e: SubmitEvent) {
    e.preventDefault();
    const control = controles[nuevoEn];
    await control.crear(nombre);
    if (control.error) return;
    elegida = `${nuevoEn}:${control.cuentas.at(-1)?.id}`;
    nombre = ''; agregando = false;
  }

  type AjusteRtk = { activo: boolean; disponible: boolean };
  type PermisoLlavero = { activo: boolean; fijado_por_entorno: boolean };
  let rtk = $state<AjusteRtk>(), guardandoRtk = $state(false), errorRtk = $state('');
  let llave = $state<PermisoLlavero>(), guardandoLlave = $state(false), errorLlave = $state('');
  async function leerRtk() {
    errorRtk = '';
    try { rtk = await invoke<AjusteRtk>('ajuste_rtk'); } catch { errorRtk = 'No se pudo leer este ajuste.'; }
  }
  async function leerLlave() {
    errorLlave = '';
    try { llave = await invoke<PermisoLlavero>('llavero_antigravity'); } catch { errorLlave = 'No se pudo leer el permiso del llavero.'; }
  }
  type Cambio = Event & { currentTarget: HTMLInputElement };
  async function cambiarRtk(e: Cambio) {
    const campo = e.currentTarget;
    guardandoRtk = true; errorRtk = '';
    try { rtk = await invoke<AjusteRtk>('guardar_ajuste_rtk', { activo: campo.checked }); }
    catch { campo.checked = rtk?.activo === true; errorRtk = 'No se pudo guardar este ajuste.'; }
    finally { guardandoRtk = false; }
  }
  async function cambiarLlave(e: Cambio) {
    const campo = e.currentTarget;
    guardandoLlave = true; errorLlave = '';
    try { llave = await invoke<PermisoLlavero>('guardar_llavero_antigravity', { activo: campo.checked }); }
    catch { campo.checked = llave?.activo === true; errorLlave = 'No se pudo guardar el permiso del llavero. Probá otra vez.'; }
    finally { guardandoLlave = false; }
  }
  onMount(() => { for (const c of lista) void c.cargar(); void leerGemini(); void leerRtk(); if (esMac) void leerLlave(); });
</script>

{#snippet boton(p: Punto)}
  <strong>{p.nombre}{#if p.perfil}<i>{p.perfil}</i>{/if}</strong><span class:rojo={p.situacion === 'pide'}>{p.dice}</span>
{/snippet}

{#snippet dibujo(ancho: number)}
  {@const angosto = ancho < 640}
  {@const filas = Math.ceil(puntos.length / 2)}
  {@const alto = angosto ? 236 : Math.max(300, filas * 88)}
  {@const cx = ancho / 2}
  {@const cy = alto / 2}
  <div class="plano" style:height={angosto ? 'auto' : `${alto}px`}>
    <svg width={ancho} height={alto} aria-hidden="true">
      <Anillo {cx} {cy} radio={86} />
      {#if !angosto}
        {#each puntos as p, i (p.clave)}
          {@const lado = i % 2 ? 1 : -1}
          {@const total = i % 2 ? Math.floor(puntos.length / 2) : filas}
          {@const n = Math.floor(i / 2) - (total - 1) / 2}
          {@const y = cy + n * 88}
          {@const y0 = cy + n * Math.min(52, 112 / Math.max(1, total - 1))}
          {@const x0 = cx + lado * (110 - Math.abs(y0 - cy) * .28)}
          <Camino puntos={[[x0, y0], [x0 + lado * (12 + Math.abs(y - y0) * .7), y], [cx + lado * (cx - 12), y]]} tono={p.situacion === 'lista' ? 'firme' : p.situacion === 'pide' ? 'corte' : p.situacion === 'entra' ? 'luz' : 'quieto'} />
        {/each}
      {/if}
    </svg>
    <div class="figura" style:left="{cx}px" style:top="{cy}px"><FiguraProyecto {lados} cambia centro entra presenta="ajustes:sesiones" />
      <b>{puntos.length ? activas : ''}</b></div>
    <div class="cuentas" class:lista={angosto} role="group" aria-label="Cuentas">
      {#each puntos as p, i (p.clave)}
        {@const total = i % 2 ? Math.floor(puntos.length / 2) : filas}
        {@const y = cy + (Math.floor(i / 2) - (total - 1) / 2) * 88}
        <button type="button" class:izq={!(i % 2)} aria-pressed={activo?.clave === p.clave} style:top={angosto ? undefined : `${y - 34}px`} style:width={angosto ? undefined : `${cx - 146}px`} onclick={() => elegida = p.clave}>{@render boton(p)}</button>
      {/each}
    </div>
  </div>
{/snippet}

<PantallaAjuste {titulo} {detalle} {dibujo} alerta={sinLeer.length > 0 && !cargando} encabezado="Sesiones" estado={puntos.length ? `${activas} de ${puntos.length} activas` : undefined} mal={pide.length > 0} ocupado={cargando}>
  {#snippet acciones()}
    <button type="button" class="aj-b grande" aria-expanded={agregando} aria-controls={`${id}-nueva`} onclick={() => agregando = !agregando}>{agregando ? 'Cancelar' : 'Agregar cuenta'}</button>
    <button type="button" class="aj-b grande suelto" disabled={cargando || lista.some(c => c.ocupado)} onclick={actualizar}>Actualizar</button>
  {/snippet}
  {#if agregando}
    <LineaAjuste titulo="Cuenta nueva" detalle="Sirve para tener dos sesiones del mismo proveedor.">
      <form class="aj-forma" id={`${id}-nueva`} onsubmit={crear}>
        <SelectorAjuste etiqueta="Proveedor" valor={nuevoEn} opciones={lista.map(c => [c.proveedor, c.nombre] as const)} elegir={p => nuevoEn = p} />
        <input class="aj-campo" aria-label="Nombre de la cuenta" placeholder="Por ejemplo, Trabajo" required autocomplete="off" bind:value={nombre} disabled={controles[nuevoEn].ocupado} />
        <button type="submit" class="aj-b lleno" disabled={controles[nuevoEn].ocupado || !nombre.trim()}>Crear cuenta</button>
      </form>
    </LineaAjuste>
  {/if}
  {#if activo?.control && activo.cuenta}
    {@const c = activo.control}
    {@const cuenta = activo.cuenta}
    <LineaAjuste titulo={`${c.nombre} · ${cuenta.nombre}`} mal={activo.situacion === 'pide'}
      detalle={`${c.estado(cuenta)}${cuenta.sesion_iniciada && cuenta.correo ? ` con ${cuenta.correo}` : ''}.${cuota}${cuenta.elegida ? ' Es la que se usa si no elegís otra.' : ''}`}>
      {#snippet control(cid, ayuda)}
        <button id={cid} aria-describedby={ayuda} type="button" class="aj-b" class:lleno={activo.situacion === 'pide'} class:suelto={cuenta.sesion_iniciada} disabled={c.ocupado} aria-label={`Iniciar sesión en ${cuenta.nombre}`} onclick={e => c.iniciar(e, cuenta)}>{cuenta.sesion_iniciada ? 'Cambiar sesión' : 'Iniciar sesión'}</button>
        <button type="button" class="aj-b" class:lleno={activo.situacion === 'entra'} disabled={c.ocupado} aria-label={`Comprobar ${cuenta.nombre}`} onclick={() => c.comprobar(cuenta)}>{c.ocupado ? 'Trabajando…' : 'Comprobar'}</button>
      {/snippet}
      {#if cuenta.detalle && cuenta.detalle !== c.estado(cuenta)}<p class="aj-aviso">{cuenta.detalle}</p>{/if}
      {#if cuenta.duplicada_de}<p class="aj-aviso mal" role="status">«{cuenta.duplicada_de}» y «{cuenta.id}» son la misma cuenta de Codex. Entrá con otra cuenta en una de las dos.</p>{/if}
      {#if c.esperando.includes(cuenta.id)}<p class="aj-aviso" role="status">{c.instruccion(cuenta)}</p>{/if}
      {#if c.proveedor === 'claude' && !cuenta.predeterminada && !cuenta.sesion_iniciada}
        <form class="aj-forma" onsubmit={e => { e.preventDefault(); void c.guardarToken(cuenta); }}>
          <input class="aj-campo" type="password" aria-label="Token de «claude setup-token»" placeholder="Token de «claude setup-token»" autocomplete="off" spellcheck="false" bind:value={c.tokens[cuenta.id]} disabled={c.ocupado} />
          <button type="submit" class="aj-b" disabled={c.ocupado || !(c.tokens[cuenta.id] ?? '').trim()}>Guardar token</button>
        </form>
      {/if}
      <div class="mas">
        {#if cuenta.sesion_iniciada}<button type="button" class="aj-b suelto" onclick={() => irSeccion('cuotas')}>Ver cuotas</button>{/if}
        {#if !cuenta.elegida}<button type="button" class="aj-b suelto" disabled={c.ocupado} onclick={() => c.elegir(cuenta)}>Usar por defecto</button>{/if}
        {#if c.proveedor !== 'agy'}<button type="button" class="aj-b suelto" disabled={c.ocupado} onclick={e => c.abrirTerminal(e, cuenta)}>Abrir terminal</button>{/if}
        {#if !cuenta.predeterminada}<button type="button" class="aj-b suelto rojo" disabled={c.ocupado} onclick={() => c.eliminar(cuenta)}>Eliminar cuenta</button>{/if}
      </div>
      <p class="ruta">{cuenta.ruta}{cuenta.predeterminada ? ' · Es la de esta compu, no se puede eliminar.' : ''}</p>
    </LineaAjuste>
  {:else if activo}
    <LineaAjuste titulo="Gemini CLI" mal={activo.situacion === 'pide'} detalle={falloGemini ? 'No se pudo consultar Gemini CLI.' : activo.situacion === 'falta' ? 'No está instalado. No hace falta para usar las demás.' : `${activo.dice}.`}>
      {#snippet control(cid, ayuda)}
        {#if activo.situacion !== 'falta' && !falloGemini}<button id={cid} aria-describedby={ayuda} type="button" class="aj-b" class:lleno={activo.situacion === 'pide'} disabled={iniciando} onclick={iniciarGemini}>Iniciar sesión</button>{/if}
        <button type="button" class="aj-b suelto" onclick={() => leerGemini(true)}>Comprobar</button>
      {/snippet}
      {#if avisoGemini}<p class="aj-aviso" role="status">{avisoGemini}</p>{/if}
      {#if errorGemini}<p class="aj-aviso mal" role="alert">No se pudo abrir Gemini CLI. Revisá la instalación y probá otra vez.</p><DetalleTecnico texto={errorGemini} />{/if}
    </LineaAjuste>
  {/if}
  {#each lista as c (c.proveedor)}
    {#if c.error}<p class="aj-aviso mal" role="alert">{c.error}</p>{/if}
    {#if c.aviso}<p class="aj-aviso" role="status">{c.aviso}</p>{/if}
  {/each}
  <LineaAjuste titulo="Acortar lo que lee Codex (RTK)" detalle={rtk?.disponible === false ? 'Necesita el programa que viene con Quimera y el aislamiento de macOS.' : 'Resume la salida de pruebas, compilación y Git para gastar menos.'}>
    {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={rtk?.activo ?? false} disabled={!rtk?.disponible || guardandoRtk} onchange={cambiarRtk} />{/snippet}
    {#if errorRtk}<p class="aj-aviso mal" role="alert">{errorRtk} {#if !rtk}<button type="button" class="aj-b" onclick={leerRtk}>Reintentar</button>{/if}</p>{/if}
  </LineaAjuste>
  {#if esMac}
    <LineaAjuste titulo="Dejar que Antigravity lea su sesión del llavero" detalle={llave?.fijado_por_entorno ? 'Lo controla la variable ORCHESTOR_AGY_KEYCHAIN_CLI.' : 'Las cuentas de Antigravity pueden compartir la misma sesión.'}>
      {#snippet control(cid, ayuda)}<input id={cid} aria-describedby={ayuda} class="aj-int" type="checkbox" role="switch" checked={llave?.activo ?? false} disabled={!llave || llave.fijado_por_entorno || guardandoLlave} onchange={cambiarLlave} />{/snippet}
      {#if errorLlave}<p class="aj-aviso mal" role="alert">{errorLlave} {#if !llave}<button type="button" class="aj-b" onclick={leerLlave}>Reintentar</button>{/if}</p>{/if}
    </LineaAjuste>
  {/if}
</PantallaAjuste>

<style>
  .plano { position:relative; }
  svg { display:block; overflow:visible; }
  .figura { position:absolute; display:grid; place-items:center; width:158px; transform:translate(-50%,-50%); }
  .figura > :global(*) { grid-area:1/1; }
  .figura b { font:700 48px/1 var(--titulo); color:var(--hoy-titulo); font-variant-numeric:tabular-nums; }
  .cuentas button { position:absolute; right:0; display:flex; flex-direction:column; gap:14px; height:auto; padding:0 26px 0 0; border-radius:0; font:400 14px/1.45 var(--sans); text-align:start; color:var(--txt2); }
  .cuentas button.izq { right:auto; left:0; padding:0 0 0 26px; text-align:end; align-items:flex-end; }
  .cuentas strong { max-width:100%; overflow:hidden; font-size:17px; font-weight:600; line-height:24px; color:var(--txt); text-overflow:ellipsis; white-space:nowrap; }
  .cuentas i { margin-inline-start:7px; font-size:14px; font-style:normal; font-weight:400; color:var(--txt2); }
  .cuentas span { max-width:100%; overflow:hidden; padding-bottom:3px; border-bottom:3px solid transparent; text-overflow:ellipsis; white-space:nowrap; }
  .cuentas button:hover span { border-color:var(--aj-hilo); }
  .cuentas button[aria-pressed='true'] span { border-color:var(--hoy-titulo); }
  .cuentas button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:3px; }
  .cuentas.lista { display:grid; grid-template-columns:repeat(auto-fill,minmax(170px,1fr)); gap:14px; margin-top:14px; }
  .cuentas.lista button { position:static; gap:0; padding:0; text-align:start; align-items:flex-start; }
  .rojo, .aj-b.rojo { color:var(--hoy-rojo-texto) !important; }
  .mas { display:flex; flex-wrap:wrap; gap:4px; margin:8px 0 0 -16px; }
  .ruta { margin:6px 0 0; font:13px/1.45 var(--mono); color:var(--txt2); overflow-wrap:anywhere; user-select:text; }
</style>
