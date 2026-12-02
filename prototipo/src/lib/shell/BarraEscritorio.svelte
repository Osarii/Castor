<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { suave } from '$lib/ui/transicion';
  import FlotanteBarra from '$lib/modulos/escritorio/FlotanteBarra.svelte';
  import { entrarFlotante } from '$lib/modulos/escritorio/flotanteServicio';
  import { alternarBarra, CLAVE_ATENCION, textoVentanas } from '$lib/modulos/escritorio/barraModelo';
  import { cargarBarra, guardarBarra } from '$lib/modulos/escritorio/barraServicio';
  import { barra } from '$lib/modulos/escritorio/barraEstado.svelte';
  import type { Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { nav, tareasUI, tareasVisibles, abrirPestanaTarea, irTarea } from '$lib/estado';
  import { aplicaciones, datosPanel, escritorio, abrirPanel, minimizarVentana, mostrarPrincipal, type Aplicacion, mostrarVentana, abrirVentanaVacia, enfocarVentanaActiva } from './escritorio.svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { olvidarVentanas, MAX_TRABAJO } from './ventanasModelo';
  let { mascota }: { mascota: Snippet } = $props();
  let abierto = $state(false);
  let desplegada = $state(cargarBarra());
  let plegar = $state<HTMLButtonElement>();
  let atencionDesplegada = $state(cargarBarra(CLAVE_ATENCION));
  let plegarAtencion = $state<HTMLButtonElement>();
  let usoSolicitado = $state(untrack(() => atencionDesplegada));
  function alternarAtencion(evento?: MouseEvent) {
    atencionDesplegada = alternarBarra(atencionDesplegada);
    if (import.meta.env.VITE_DIAG !== '1' || evento?.isTrusted !== false) guardarBarra(atencionDesplegada, CLAVE_ATENCION);
    if (atencionDesplegada) usoSolicitado = true;
    plegarAtencion?.focus({ preventScroll: true });
  }
  const cantidadVentanas = $derived(escritorio.trabajos.length + escritorio.paneles.length);
  const resumenVentanas = $derived(textoVentanas(cantidadVentanas));
  const avisosPaneles = $derived(escritorio.paneles.map(p => datosPanel(p.id)).filter(p => p.estado).map(p => `${p.nombre}: ${p.estado}`).join(' · '));
  function alternarDespliegue(evento?: MouseEvent) {
    abierto = false;
    desplegada = alternarBarra(desplegada);
    if (import.meta.env.VITE_DIAG !== '1' || evento?.isTrusted !== false) guardarBarra(desplegada);
    plegar?.focus({ preventScroll: true });
  }
  const trabajando = $derived(tareasVisibles().filter(t => t.estado === 'trabajando').length);
  const necesitan = $derived(tareasVisibles().filter(t => t.estado === 'necesita').length);
  const resumenAtencion = $derived(!tareasUI.cargado ? 'Cargando tareas…' : `${necesitan} te necesitan${tareasUI.error ? ' · Sin actualizar' : ''}`);
  function irANecesita() {
    const tarea = siguienteQueNecesita(tareasVisibles(), nav.tarea);
    if (tarea) { abrirPestanaTarea(tarea.id); irTarea(tarea.proyecto.id, tarea.id, 'fases'); }
  }
  let lanzador = $state<HTMLDivElement>();
  let menu = $state<HTMLDivElement>();
  let boton = $state<HTMLButtonElement>();
  $effect(() => {
    if (!barra.panelesSolicitados) return;
    desplegada = true;
    abierto = true;
    let vigente = true;
    void tick().then(() => { if (vigente) menu?.querySelector<HTMLButtonElement>('[role="menuitem"]')?.focus(); });
    return () => { vigente = false; };
  });
  async function alternar() {
    abierto = !abierto;
    if (abierto) { await tick(); menu?.querySelector<HTMLButtonElement>('[role="menuitem"]')?.focus(); }
  }
  function abrir(id: Aplicacion) {
    abierto = false;
    const actual = !nav.proyecto && (nav.seccion === id || (nav.seccion === 'entradas' && nav.entrada === id));
    if (actual) mostrarPrincipal(); else abrirPanel(id);
    enfocarVentanaActiva();
  }
  function teclado(e: KeyboardEvent) {
    const bs = [...(menu?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? [])];
    const i = bs.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape') { e.preventDefault(); abierto = false; boton?.focus(); }
    if (e.key === 'Tab') abierto = false;
    if (e.key === 'Home' || e.key === 'End') { e.preventDefault(); (e.key === 'Home' ? bs[0] : bs.at(-1))?.focus(); }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); bs[(i + (e.key === 'ArrowDown' ? 1 : bs.length - 1)) % bs.length]?.focus(); }
  }
  function mostrarEscritorio() {
    minimizarVentana('principal');
    for (const p of [...escritorio.trabajos, ...escritorio.paneles]) minimizarVentana(p.id);
  }
  function abrirDesdeBarra(id: string) { mostrarVentana(id); }
</script>

<svelte:window onpointerdown={(e) => { if (abierto && !lanzador?.contains(e.target as Node) && !menu?.contains(e.target as Node)) abierto = false; }} />
<nav class="barra-escritorio" aria-label="Ventanas del escritorio">
  <div class="grupo-lanzador" class:plegada={!desplegada}>
  <div class="superficie-plegado" aria-hidden="true"></div>
  <button class="plegar-barra" bind:this={plegar} aria-expanded={desplegada} aria-controls="contenido-barra-inferior" aria-label={`${desplegada ? 'Plegar' : 'Desplegar'} barra de ventanas. ${resumenVentanas}${avisosPaneles ? ` · ${avisosPaneles}` : ''}`} title={avisosPaneles || 'Barra de ventanas'} onclick={alternarDespliegue} onkeydown={(e) => entrarFlotante(e, desplegada, 'contenido-barra-inferior')}>
    <Icono nombre="ventanas" /><span>{resumenVentanas}</span>{#if avisosPaneles}<Icono nombre="onda" />{/if}
    <span class="chevron" aria-hidden="true"><Icono nombre="sig" /></span>
  </button>
  <FlotanteBarra id="contenido-barra-inferior" ancla={plegar} abierta={desplegada} cerrar={() => { if (desplegada) alternarDespliegue(); }}>
  <div class="contenido-barra">
  <div class="lanzador" bind:this={lanzador}>
    <button class="anadir-panel" bind:this={boton} aria-label="Añadir panel" title="Añadir panel" aria-haspopup="menu" aria-expanded={abierto} onclick={alternar}><Icono nombre="mas" /><span>Añadir panel</span></button>
    {#if abierto}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <Portal><div transition:suave|global bind:this={menu} class="menu-paneles" role="menu" aria-label="Paneles disponibles" onkeydown={teclado}>
        <button role="menuitem" aria-disabled={escritorio.trabajos.length >= MAX_TRABAJO} onclick={() => { abierto = false; abrirVentanaVacia(); enfocarVentanaActiva(); }}><Icono nombre="ventanas" />Nueva ventana de trabajo</button>
        {#each aplicaciones as app (app.id)}<button role="menuitem" onclick={() => abrir(app.id)}><Icono nombre={app.icono} />{app.nombre}</button>{/each}
      </div></Portal>
    {/if}
  </div>
  <div class="herramientas" role="group" aria-label="Herramientas">
    {#each aplicaciones.filter(a => ['terminal', 'navegador', 'inspector', 'notas'].includes(a.id)) as app (app.id)}
      <button class="herramienta" title={app.nombre} aria-label={app.nombre} aria-pressed={escritorio.paneles.some(p => p.id === app.id && !p.minimizada)} onclick={() => abrir(app.id)}><Icono nombre={app.icono} /><span>{app.nombre}</span></button>
    {/each}
  </div>
  <div class="ventanas-abiertas">
    {#each escritorio.trabajos as ventana (ventana.id)}
      {@const titulo = tareasVisibles().find(t => t.id === ventana.navegacion.nav.tarea)?.titulo ?? 'Área de trabajo'}
      <button transition:suave={{ lista:escritorio.trabajos.length + escritorio.paneles.length }} data-ventana={ventana.id} title={titulo} class="abierta" class:seleccionada={escritorio.activa === ventana.id && !ventana.minimizada} aria-label="Mostrar {titulo}" aria-pressed={escritorio.activa === ventana.id && !ventana.minimizada} onclick={() => mostrarVentana(ventana.id)}><Icono nombre="maletin" /><span>{titulo}</span></button>
    {/each}
    {#each escritorio.paneles as panel (panel.id)}
      {@const app = datosPanel(panel.id)}
      <button transition:suave={{ lista:escritorio.trabajos.length + escritorio.paneles.length }} data-ventana={panel.id} title={[app.nombre, app.estado].filter(Boolean).join(' · ')} class="abierta" class:seleccionada={escritorio.activa === panel.id && !panel.minimizada} aria-label={`Mostrar ${app.nombre}${app.estado ? ` · ${app.estado}` : ''}`} aria-pressed={escritorio.activa === panel.id && !panel.minimizada} onclick={() => abrirDesdeBarra(panel.id)}><Icono nombre={app.icono} /><span>{app.nombre}{#if app.estado}<small>{panel.minimizada ? 'Minimizada · ' : ''}{app.estado}</small>{/if}</span></button>
    {/each}
  </div>
  <button class="ordenar herramienta" aria-label="Organizar ventanas" title="Repartir ventanas en mosaico" onclick={() => { olvidarVentanas(); escritorio.organizar++; }}><Icono nombre="mosaico" /><span>Organizar</span></button>
  <button class="herramienta" aria-label="Mostrar escritorio" title="Minimizar todas las ventanas" onclick={mostrarEscritorio}><Icono nombre="monitor" /><span>Escritorio</span></button>
  </div>
  </FlotanteBarra>
  </div>
  <div class="centro-asistente">{@render mascota()}</div>
  <div class="grupo-atencion" class:plegada={!atencionDesplegada}>
  <div class="superficie-plegado" aria-hidden="true"></div>
  <button class="plegar-barra resumen-atencion" bind:this={plegarAtencion} aria-expanded={atencionDesplegada} aria-controls="contenido-barra-atencion" aria-label={`${atencionDesplegada ? 'Plegar' : 'Desplegar'} atención y uso de IA. ${resumenAtencion}. ${trabajando} trabajando`} onpointerenter={() => usoSolicitado = true} onfocus={() => usoSolicitado = true} onclick={alternarAtencion} onkeydown={(e) => entrarFlotante(e, atencionDesplegada, 'contenido-barra-atencion')}>
    <span class="chevron" aria-hidden="true"><Icono nombre="sig" /></span>
    <span class="resumen-etiquetas">
      <span class="resumen-abierto" aria-hidden={!atencionDesplegada}><Icono nombre="campana" /><span>Atención y uso de IA</span></span>
      <span class="resumen-cerrado" aria-hidden={atencionDesplegada}>
        <span class="necesitan" data-recorrido={!atencionDesplegada ? 'necesitan' : undefined}><Icono nombre="campana" />{resumenAtencion}</span>
        <span class="trabajando" data-recorrido={!atencionDesplegada ? 'trabajando' : undefined} role="status"><Icono nombre="onda" />{trabajando} trabajando</span>
      </span>
    </span>
  </button>
  <FlotanteBarra id="contenido-barra-atencion" ancla={plegarAtencion} abierta={atencionDesplegada} cerrar={() => { if (atencionDesplegada) alternarAtencion(); }}>
  <div class="contenido-atencion">
  <button class="necesitan" data-recorrido={atencionDesplegada ? 'necesitan' : undefined} disabled={!necesitan} aria-label={tareasUI.cargado ? `${necesitan} tareas te necesitan. Ir a la siguiente` : 'Tareas todavía sin cargar'} onclick={irANecesita}><Icono nombre="campana" /><span>{!tareasUI.cargado ? 'Cargando tareas…' : necesitan ? `${necesitan} te necesitan` : tareasUI.error ? 'Sin actualizar' : 'Todo al día'}</span></button>
  {#if usoSolicitado}
    {#await import('./UsoIa.svelte')}
      <button class="b" onclick={() => abrirPanel('cuotas')}>Abrir cuotas de IA</button>
    {:then modulo}
      <modulo.default visible={atencionDesplegada} />
    {:catch}
      <button class="b" onclick={() => abrirPanel('cuotas')}>Abrir cuotas de IA</button>
    {/await}
  {/if}
  <span title={`${trabajando} agentes trabajando`} class="trabajando" data-recorrido={atencionDesplegada ? 'trabajando' : undefined} role="status" aria-label={`${trabajando} agentes trabajando`}><Icono nombre="onda" /><span>{trabajando} trabajando</span></span>
  </div>
  </FlotanteBarra>
  </div>
</nav>

<style>
  .barra-escritorio { position:relative; z-index:45; display:grid; grid-template-columns:minmax(0,1fr) minmax(16rem,24rem) minmax(0,1fr); align-items:end; gap:12px; width:100%; min-width:0; max-height:42dvh; overflow-y:auto; scrollbar-width:thin; padding:3px; }
  .grupo-lanzador,.grupo-atencion { display:flex; align-items:center; gap:4px; min-width:0; padding:6px; border:1px solid var(--linea); border-radius:var(--r-capsula); position:relative; isolation:isolate; border-color:transparent; }
  .superficie-plegado { position:absolute; inset:-1px; z-index:-1; pointer-events:none; border:1px solid var(--linea); border-radius:inherit; background:var(--barra-cristal); box-shadow:var(--sombra-tarjeta); transform-origin:bottom; }
  .grupo-lanzador{flex-direction:column;align-items:stretch;justify-content:flex-start;justify-self:start;width:100%}.contenido-barra{display:flex;flex-wrap:wrap;align-items:center;gap:4px;min-width:0}.plegar-barra{align-self:flex-start}.grupo-atencion{display:grid;grid-template-columns:minmax(0,1fr);justify-self:end;width:min(100%,24rem);gap:6px}.centro-asistente{min-width:0;align-self:end}.herramientas{display:flex;flex-wrap:wrap;gap:3px;min-width:0}.grupo-lanzador .ventanas-abiertas{flex-basis:100%}.necesitan{justify-content:flex-start;white-space:normal;text-align:left}.grupo-atencion :global(.isla){width:100%;min-width:0}
  /* El ancho y el resumen estables evitan saltos al invertir el despliegue. */
  .grupo-lanzador,.grupo-atencion{gap:0}
  .contenido-atencion{display:grid;gap:6px;min-width:0}
  .resumen-atencion{justify-self:start;flex-wrap:wrap;white-space:normal;text-align:left}
  .resumen-etiquetas{display:grid;min-width:0}
  .resumen-abierto,.resumen-cerrado{grid-area:1/1;display:flex;align-items:center;flex-wrap:wrap;gap:6px}
  .resumen-cerrado,.plegada .resumen-abierto{visibility:hidden}
  .plegada .resumen-cerrado{visibility:visible}
  .resumen-atencion .necesitan{display:flex;align-items:center;gap:6px}
  .necesitan{color:var(--atn)}.necesitan:disabled{color:var(--txt2);cursor:default}
  button { position:relative; display:flex; align-items:center; justify-content:center; gap:6px; min-height:2.75rem; min-width:2.75rem; padding:6px 9px; border:1px solid transparent; border-radius:9px; font-size:var(--f-sec); color:var(--txt2); white-space:nowrap; transition:transform var(--t-rapido) var(--e-out),opacity var(--t-rapido) var(--e-out); }
  button:hover { background:var(--hover); color:var(--txt); border-color:var(--linea2); }
  .plegar-barra { background:var(--panel); border-color:var(--linea2); color:var(--txt); cursor:pointer; }
  .plegar-barra:hover { background:var(--hover); border-color:var(--focus-line); }
  .chevron { display:flex; flex:none; transform:rotate(-90deg); transition:transform var(--t-rapido) var(--e-out); }
  .plegar-barra[aria-expanded='true'] .chevron { transform:rotate(90deg); }
  @media (prefers-reduced-motion:reduce) { .chevron { transition:none; } }
  .seleccionada { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); border-color:var(--linea2); font-weight:650; }
  .abierta::after { content:''; position:absolute; left:calc(50% - 2px); bottom:1px; width:4px; height:4px; border-radius:50%; background:var(--focus-line); }
  .abierta small { display:block; overflow:hidden; text-overflow:ellipsis; font-size:var(--f-etiqueta); font-weight:400; text-align:left; }
  button :global(.ic) { width:1.125rem; height:1.125rem; flex:none; pointer-events:none; }
  .anadir-panel { border-color:var(--linea2); background:var(--panel); }
  .lanzador { flex:none; }
  .ventanas-abiertas { display:flex; flex:1; gap:4px; min-width:0; overflow-x:auto; padding:3px 2px 10px; scrollbar-width:thin; }
  .ventanas-abiertas button { flex:1 0 36px; min-width:36px; max-width:15rem; }
  .ventanas-abiertas button span { min-width:0; overflow:hidden; text-overflow:ellipsis; }
  .ventanas-abiertas button :global(.ic) { flex:none; }
  .menu-paneles { position:fixed; z-index:55; bottom:var(--borde-barra-inferior,84px); left:12px; min-width:200px; max-width:calc(100vw - 40px); max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px)); overflow:auto; padding:6px; background:var(--panel); border:1px solid var(--linea2); border-radius:11px; box-shadow:var(--sombra-menu); transform-origin:bottom left; }
  .menu-paneles button { width:100%; justify-content:flex-start; min-height:36px; }
  .trabajando { display:flex; align-items:center; gap:5px; flex:none; padding:0 5px; font:0.6875rem var(--mono); color:var(--ok); white-space:nowrap; }
  .trabajando :global(.ic) { width:14px; height:14px; }
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  @container barra-ventanas (max-width:90rem){.herramienta{flex-direction:column;gap:3px;font-size:.6875rem}.ventanas-abiertas button{flex-shrink:0}}
  @container barra-ventanas (max-width:68rem){.barra-escritorio{grid-template-columns:minmax(0,1fr) minmax(0,1fr)}.centro-asistente{grid-column:1/-1;grid-row:1;justify-self:center;width:min(100%,30rem)}.grupo-lanzador{align-content:start}}
  @container barra-ventanas (max-width:38rem){.barra-escritorio{grid-template-columns:minmax(0,1fr)}.grupo-atencion{justify-self:stretch;width:100%}.herramienta{flex-direction:row}.menu-paneles{max-width:calc(100vw - 24px)}}
</style>
