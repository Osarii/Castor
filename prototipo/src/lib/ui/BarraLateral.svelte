<script module lang="ts">
  import type { NombreIcono } from '$lib/iconos';
  import type { VistaNavegacion } from '$lib/shell/navegacionModelo';

  export type FilaLateral = { id: string; titulo: string; icono: NombreIcono; cantidad?: number; atajo?: { texto: string; teclas: string }; avance?: { hechas: number; total: number }; atencion?: boolean; destino?: VistaNavegacion };
  export type GrupoLateral = FilaLateral & { hijos: readonly FilaLateral[] };
  export type SeccionLateral = { titulo?: string; filas: readonly (FilaLateral | GrupoLateral)[] };
</script>

<script lang="ts">
  import { flushSync, tick, untrack, type Snippet } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { nav } from '$lib/estado';
  import './panelEscritorio.css';
  import Icono from './Icono.svelte';
  import AcordeonLateral from './AcordeonLateral.svelte';
  import ProgresoProyecto from './ProgresoProyecto.svelte';
  import { navegarFilas } from './listaEscritorio';
  import { atajoLateral, guardarPlegada, leerPlegada } from './barraLateralModelo';
  import { inicialesCuenta, numeroCR } from '$lib/shell/navegacionModelo';
  import MenuTarea, { type DatosMenuTarea } from '$lib/shell/MenuTarea.svelte';
  import { cancelar, desde, duraciones, alternarMovimiento, flip, segmentado, type Movimiento } from './movimiento';

  let { secciones, activa, seleccionar, abiertos, cambiarGrupo, children, alBuscar, cuenta }: {
    secciones: readonly SeccionLateral[]; activa: string;
    seleccionar: (id: string, evento: MouseEvent) => void; children: Snippet; alBuscar?: (evento: MouseEvent) => void;
    cuenta?: string;
    abiertos: readonly string[]; cambiarGrupo: (id: string, abierto: boolean) => void;
  } = $props();

  const movil = new MediaQuery('(max-width: 720px)');
  const app = 'principal';
  const almacen = typeof window === 'undefined' ? undefined : {
    getItem: (key: string) => window.localStorage.getItem(key),
    setItem: (key: string, valor: string) => window.localStorage.setItem(key, valor),
  };
  let plegada = $state(untrack(() => leerPlegada(almacen, app)));
  let flotante = $state<string | null>(null);
  let lateral = $state<HTMLElement>();
  let contenido: HTMLElement;
  let movimiento: Movimiento | undefined;
  const id = $props.id();

  let botonMovil = $state<HTMLButtonElement>();
  let menuFijado = $state<DatosMenuTarea | null>(null);
  let animarMenu = false;
  const efectoMenu = { vars: { x: -280 }, dur: duraciones.control, habilitado: () => movil.current && animarMenu && !movimientoReducido() };
  function menu(abierto: boolean, animar: boolean) {
    animarMenu = animar;
    nav.menuMovil = abierto;
    void tick().then(() => abierto ? lateral?.querySelector<HTMLElement>('button')?.focus() : botonMovil?.focus());
  }

  function elegir(id: string, evento: MouseEvent) {
    const desdeMenu = movil.current && nav.menuMovil;
    seleccionar(id, evento);
    if (desdeMenu) void tick().then(() => {
      if (!nav.menuMovil && document.activeElement === document.body) botonMovil?.focus();
    });
  }

  function alternar(animar: boolean) {
    const padre = document.activeElement?.closest('[data-grupo-espacio]')?.querySelector<HTMLButtonElement>('[aria-expanded]');
    const cambiar = () => {
      flushSync(() => { plegada = !plegada; flotante = null; });
      if (document.activeElement === document.body) padre?.focus();
    };
    if (animar) {
      movimiento = flip(contenido, cambiar, { dur: duraciones.control, soloTrasladar: true });
      if (!plegada && lateral) desde(lateral.querySelectorAll<HTMLElement>('.texto-lateral'), { opacidad: 0 }, { dur: duraciones.control });
    } else {
      movimiento?.matar();
      cancelar(contenido);
      cambiar();
    }
    guardarPlegada(almacen, app, plegada);
  }

  $effect(() => () => movimiento?.matar());

  function tecla(e: KeyboardEvent) {
    if (e.defaultPrevented || menuFijado || document.querySelector('[aria-modal="true"], dialog[open]')) return;
    if (atajoLateral(e) || (e.key === 'Escape' && movil.current && nav.menuMovil)) {
      e.preventDefault();
      if (movil.current) menu(!nav.menuMovil, false);
      else alternar(false);
    }
  }

  function opcionesFijado(fila: FilaLateral, e: MouseEvent | KeyboardEvent) {
    e.preventDefault();
    const origen = e.currentTarget as HTMLElement;
    const caja = origen.getBoundingClientRect();
    const contextual = e instanceof MouseEvent && e.type === 'contextmenu';
    const teclado = e instanceof KeyboardEvent || e.type === 'click' && e.detail === 0;
    const id = fila.id.slice(fila.id.indexOf(':') + 1);
    menuFijado = { id, proyecto: id, destino: fila.destino, titulo: fila.titulo, tipo: 'proyecto', soloFijados: true, fijada: true, origen, teclado,
      x: contextual ? e.clientX : caja.left, y: contextual ? e.clientY : caja.bottom };
  }

  function cerrarMenuFijado() {
    const origen = menuFijado?.origen;
    menuFijado = null;
    void tick().then(() => {
      if (!origen?.isConnected && document.activeElement === document.body) {
        (lateral?.querySelector<HTMLElement>('[data-lateral-id="proyectos"]') ?? botonMovil)?.focus();
      }
    });
  }
</script>

{#snippet filaDestino(fila: FilaLateral, hija: boolean, alElegir: (evento: MouseEvent) => void, alTeclear?: (evento: KeyboardEvent) => void)}
  <button type="button" class="fila-lateral" class:hija data-fila data-lateral-id={fila.id}
    aria-pressed={hija ? undefined : activa === fila.id} aria-current={hija && activa === fila.id ? 'page' : undefined}
    aria-keyshortcuts={fila.atajo?.teclas}
    data-recorrido={fila.id === 'proyectos' ? 'arbol' : undefined}
    aria-label={fila.avance
      ? `${fila.titulo}, ${fila.avance.total ? `${numeroCR.format(fila.avance.hechas)} de ${numeroCR.format(fila.avance.total)} fases verificadas` : 'sin fases registradas'}`
      : fila.cantidad === undefined ? fila.titulo : `${fila.titulo}, ${numeroCR.format(fila.cantidad)} que te ${fila.cantidad === 1 ? 'necesita' : 'necesitan'}`}
    title={plegada && !movil.current && !hija ? fila.titulo : undefined} onclick={alElegir}
    oncontextmenu={fila.avance || fila.destino ? e => opcionesFijado(fila, e) : undefined} onkeydown={alTeclear}
    data-medicion={`Cambiar de sección · ${fila.titulo}`}>
    {#if fila.avance}<ProgresoProyecto {...fila.avance} />{:else}<Icono nombre={fila.icono} tamano={16} trazo={1.5} />{/if}
    <span class="nombre" class:texto-lateral={!hija}>{fila.titulo}</span>
    {#if fila.atajo}<kbd class:texto-lateral={!hija}>{fila.atajo.texto}</kbd>{/if}
    {#if fila.cantidad !== undefined}<small class="contador" data-recorrido={fila.atencion ? 'necesitan' : undefined} class:atencion={fila.atencion} class:sin-registros={!fila.cantidad}><span class:texto-lateral={!hija}>{numeroCR.format(fila.cantidad)}</span></small>{/if}
  </button>
{/snippet}

<svelte:window onkeydowncapture={tecla} />
<div class="estructura-lateral vista-escritorio" class:plegada={plegada && !movil.current}>
  {#if movil.current}
    <div class="barra-movil">
      <button class="control-vista" aria-controls={id} aria-expanded={nav.menuMovil} bind:this={botonMovil} onclick={e => menu(!nav.menuMovil, e.detail > 0)}>
        <Icono nombre="panel" />{nav.menuMovil ? 'Cerrar menú' : 'Menú'}
      </button>
    </div>
    {#if nav.menuMovil}<button class="velo-menu" aria-label="Cerrar menú" onclick={e => menu(false, e.detail > 0)}></button>{/if}
  {/if}
  {#if !movil.current || nav.menuMovil}
  <nav bind:this={lateral} {id} class="barra-lateral-app" data-recorrido="riel" aria-label="Navegación de Quimera"
    inert={movil.current && !nav.menuMovil} data-superpuesta={movil.current ? '' : undefined}
    transition:alternarMovimiento={efectoMenu}>
    <div class="marca">
      <span class="texto-lateral">Quimera</span>
      <button class="buscar-lateral control-vista" data-recorrido="buscar" aria-keyshortcuts="Meta+K" aria-label="Paleta de comandos (⌘K)" title="Paleta de comandos (⌘K)" onclick={alBuscar}>
        <Icono nombre="buscar" /><kbd class="texto-lateral">⌘K</kbd>
      </button>
      {#if !movil.current}
        <button class="control-vista icono-vista plegar-lateral" aria-label={plegada ? 'Expandir barra lateral' : 'Plegar barra lateral'} title="Barra lateral (⌘⇧S)"
          aria-keyshortcuts="Meta+Shift+S" aria-expanded={!plegada} onclick={e => alternar(e.detail > 0)}><Icono nombre="panel" /></button>
      {/if}
    </div>
    <div class="filas-lateral" use:navegarFilas={'button[data-fila]:not([inert] *)'} use:segmentado={{ valor: activa, lateral: true }}>
    {#each secciones as seccion (seccion.titulo ?? 'principal')}
      <div>
      {#if seccion.titulo}<h3 class="texto-lateral" class:espacio={seccion.titulo === 'Espacio'}>{seccion.titulo}</h3>{/if}
      {#each seccion.filas as fila (fila.id)}
        {#if 'hijos' in fila}
          <AcordeonLateral grupo={fila} {activa} abierto={abiertos.includes(fila.id)}
            plegado={plegada && !movil.current} flotante={flotante === fila.id}
            alAlternar={abierto => cambiarGrupo(fila.id, abierto)}
            alFlotar={abierto => { if (abierto || flotante === fila.id) flotante = abierto ? fila.id : null; }}
            {elegir} {filaDestino} />
        {:else}
        {@const fijada = !!(fila.avance || fila.destino)}
        <div class="contenedor-fila" class:fijada>
        {@render filaDestino(fila, false, e => elegir(fila.id, e), fijada ? e => {
          if (e.key === 'ContextMenu' || e.shiftKey && e.key === 'F10') opcionesFijado(fila, e);
        } : undefined)}
        {#if fijada}<button type="button" class="control-vista icono-vista menu-fijado" aria-label={`Opciones de ${fila.titulo}`} aria-haspopup="menu"
          aria-expanded={menuFijado?.id === fila.id.slice(fila.id.indexOf(':') + 1)} onclick={e => opcionesFijado(fila, e)}><Icono nombre="ordenar" /></button>{/if}
        </div>
        {/if}
      {/each}
      </div>
    {/each}
    </div>
    <footer>
      {#if cuenta}<span class="identidad-cuenta" title={cuenta}><span class="iniciales" aria-hidden="true">{inicialesCuenta(cuenta)}</span><span class="texto-lateral nombre">{cuenta}</span></span>{/if}
      <button class="control-vista icono-vista" aria-pressed={activa === 'cuenta'} aria-label="Cuenta y uso" title="Cuenta y uso" onclick={e => elegir('cuenta', e)}><Icono nombre="ajustes" /></button>
    </footer>
  </nav>
  {/if}
  <div class="contenido-lateral" bind:this={contenido} inert={movil.current && nav.menuMovil}>{@render children()}</div>
</div>
<MenuTarea menu={menuFijado} alCerrar={cerrarMenuFijado} />

<style>
  .estructura-lateral { display:grid; flex:1; min-height:0; min-width:0; overflow:hidden; }
  .estructura-lateral.plegada { grid-template-columns:52px minmax(0,1fr); }
  .barra-lateral-app { contain:layout paint; min-width:0; min-height:0; padding:8px 6px; background:var(--lado); border-inline-end:1px solid var(--linea); }
  .contenido-lateral:not(:has([aria-modal="true"])) { contain:layout paint; }
  .contenido-lateral { display:flex; flex-direction:column; min-width:0; min-height:0; overflow:hidden; }
  h3 { padding:0 10px; margin:12px 0 4px; color:var(--txt3); font-size:calc(11px * var(--escala-texto,1)); font-weight:600; }
  h3.espacio { text-transform:uppercase; letter-spacing:.06em; }
  .barra-lateral-app :global(.fila-lateral) { display:flex; justify-content:flex-start; align-items:center; gap:8px; padding:7px 10px; padding-inline-start:var(--inicio-fila-lateral,10px); width:100%; min-height:32px; border:0; border-radius:6px; position:relative; background:transparent; color:var(--txt2); font-size:var(--f-base); line-height:16px; text-align:start; }
  .barra-lateral-app :global(.fila-lateral:hover) { background:var(--hover); color:var(--txt); }
  .barra-lateral-app :global(.fila-lateral[data-grupo-activo]) { color:var(--txt); }
  .barra-lateral-app :global(.fila-lateral:is([aria-current='page'],[aria-pressed='true'])) { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); font-weight:550; }
  .filas-lateral:global([data-pastilla]) .fila-lateral[aria-pressed='true'] { background:transparent; }
  .nombre { flex:1; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .fila-lateral kbd { margin-inline-start:auto; visibility:hidden; }
  .fila-lateral:global(:hover) kbd { visibility:visible; }
  .contador { margin-inline-start:auto; color:var(--txt3); font:inherit; font-size:var(--f-etiqueta); font-variant-numeric:tabular-nums; }
  .plegada .texto-lateral { display:none; }
  .plegada .barra-lateral-app :global(.fila-lateral:not(.hija)) { justify-content:center; padding-inline:0; }
  .plegada .fila-lateral:not(.hija) kbd { display:none; }
  .plegada .contador { position:absolute; inset:6px 4px auto auto; width:4px; height:4px; border-radius:50%; background:currentColor; }
  .plegada .contador.sin-registros { display:none; }
  .barra-lateral-app:has(.marca) { display:flex; flex-direction:column; }
  .marca { display:flex; align-items:center; min-height:42px; gap:6px; justify-content:space-between; padding-inline:8px 4px; font-size:15px; font-weight:650; letter-spacing:-.025em; }
  .marca .buscar-lateral { padding:0 4px; }
  .marca .plegar-lateral { flex:none; }
  .plegada .marca { flex-direction:column; align-items:center; padding:0 0 4px; gap:2px; }
  .filas-lateral { flex:1; min-height:0; overflow:auto; }
  footer { display:flex; align-items:center; justify-content:space-between; gap:4px; padding:8px 4px 0; border-block-start:1px solid var(--linea); }
  .identidad-cuenta { display:flex; align-items:center; min-width:0; gap:6px; white-space:nowrap; font-size:var(--f-sec); }
  .iniciales { display:grid; place-items:center; width:24px; height:24px; flex:none; border-radius:50%; background:var(--sel); font-weight:600; }
  .plegada footer { flex-direction:column; }
  footer button[aria-pressed='true'] { color:var(--atn); background:var(--sidebar-activo); }
  .contenedor-fila { position:relative; }
  .contenedor-fila.fijada > .fila-lateral { padding-inline-end:34px; }
  .menu-fijado { position:absolute; inset:2px 2px auto auto; }
  .plegada .contenedor-fila.fijada > .fila-lateral { padding-inline-end:0; }
  .plegada .menu-fijado:not(:focus-visible,[aria-expanded="true"]) { clip-path:inset(50%); }
  .contador.atencion { color:var(--atn); }
  .contador.atencion.sin-registros { display:none; }
  .barra-lateral-app :global(.fila-lateral .ic) { flex:none; opacity:.78; }
  .barra-lateral-app :global(.fila-lateral:is([aria-current='page'],[aria-pressed='true']) .ic) { opacity:1; }
  .barra-lateral-app :global(.fila-lateral:focus-visible) { outline-offset:-2px; }
  .estructura-lateral:not(.plegada) { grid-template-columns:clamp(160px,20vw,224px) minmax(0,1fr); }
  .barra-movil,.velo-menu { display:none; }
  @media (max-width:720px) {
    .estructura-lateral:not(.plegada) { position:relative; grid-template-columns:minmax(0,1fr); grid-template-rows:auto minmax(0,1fr); }
    .barra-movil { display:flex; padding:4px 8px; background:var(--lado); border-bottom:1px solid var(--linea); }
    .barra-lateral-app { position:absolute; grid-area:2 / 1; z-index:42; inset:0 auto 0 0; width:min(280px,85vw); box-shadow:var(--shadow-raised); }
    .barra-lateral-app :global(button) { min-height:36px; }
    .velo-menu { display:block; position:absolute; grid-area:2 / 1; z-index:41; inset:0; background:var(--velo-menu); }
  }
</style>
