<script lang="ts">
  import { tick } from 'svelte';
  import { fade } from 'svelte/transition';
  import { irSeccion, nav } from '$lib/estado';
  import { aplicaciones, abrirPanel, enfocarVentanaActiva, mostrarPrincipal, type Aplicacion } from './escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import type { NombreIcono } from '$lib/iconos';

  type Opcion = { id: string; titulo: string; detalle: string; icono: NombreIcono; buscar: string; tono: string; abrir: () => void; logo?: boolean };

  let abierto = $state(false);
  let filtro = $state('');
  let raiz: HTMLDivElement;
  let superficie = $state<HTMLDialogElement>();
  let boton: HTMLButtonElement;
  let campo = $state<HTMLInputElement>();

  const tonos = ['#30a7ed', '#7864e8', '#34b889', '#ea9c38', '#eb6474', '#4d91d9', '#ba6ad8', '#26a9a2'];

  function abrirAplicacion(id: Aplicacion) {
    const actual = !nav.proyecto && (nav.seccion === id || (nav.seccion === 'entradas' && nav.entrada === id));
    if (actual) mostrarPrincipal();
    else abrirPanel(id);
    enfocarVentanaActiva();
  }

  function alternarProyectos() {
    mostrarPrincipal();
    irSeccion('proyectos');
    if (window.matchMedia('(max-width: 720px)').matches) nav.menuMovil = !nav.menuMovil;
    else nav.arbolVisible = !nav.arbolVisible;
  }

  const opciones: Opcion[] = [
    { id: 'trabajo-principal', titulo: 'Trabajo', detalle: 'Proyectos y tareas', icono: 'maletin', buscar: 'principal proyectos tareas', tono: tonos[0], abrir: () => { mostrarPrincipal(); irSeccion('proyectos'); } },
    { id: 'proyectos', titulo: 'Proyectos', detalle: 'Mostrar u ocultar proyectos', icono: 'maletin', buscar: 'árbol lista', tono: tonos[2], abrir: alternarProyectos },
    { id: 'bot-quimera', titulo: 'Bot Quimera', detalle: 'Abrir el asistente', icono: 'chat', buscar: 'asistente bot panda ayuda', tono: tonos[6], abrir: () => window.dispatchEvent(new Event('quimera:asistente')), logo: true },
    ...aplicaciones.map((app, indice) => ({
      id: app.id,
      titulo: app.nombre,
      detalle: app.id === 'terminal' ? 'Terminales locales y agentes' : app.id === 'navegador' ? 'Navegar desde Quimera' : `Abrir ${app.nombre}`,
      icono: app.icono,
      buscar: `${app.nombre} ${app.id} herramientas aplicaciones`,
      tono: tonos[indice % tonos.length],
      abrir: () => abrirAplicacion(app.id),
    })),
  ];

  const resultados = $derived(opciones.filter((opcion) => `${opcion.titulo} ${opcion.detalle} ${opcion.buscar}`.toLocaleLowerCase().includes(filtro.trim().toLocaleLowerCase())));

  async function alternar() {
    abierto = !abierto;
    if (abierto) {
      filtro = '';
      await tick();
      campo?.focus();
    }
  }

  async function cerrar(devolverFoco = false) {
    abierto = false;
    filtro = '';
    if (devolverFoco) {
      await tick();
      boton?.focus();
    }
  }

  function ejecutar(accion: () => void) {
    accion();
    void cerrar(true);
  }

  function cerrarFuera(evento: MouseEvent) {
    const destino = evento.target as Node;
    if (abierto && !raiz?.contains(destino) && !superficie?.contains(destino)) void cerrar();
  }

  function tecla(evento: KeyboardEvent) {
    if (abierto && evento.key === 'Escape') {
      evento.preventDefault();
      void cerrar(true);
    }
  }
</script>

<svelte:window onclick={cerrarFuera} onkeydown={tecla} />

<div class="launchpad-shell" bind:this={raiz}>
  {#if abierto}
    <Portal><dialog bind:this={superficie} class="launchpad-fondo" open aria-label="Launchpad de Quimera" aria-modal="true" transition:fade={{ duration: 180 }} onclick={(evento) => { if (evento.target === evento.currentTarget) void cerrar(true); }}>
      <section class="launchpad" aria-labelledby="titulo-launchpad">
        <header>
          <div class="identidad"><span class="logo-titulo"><Logo /></span><div><h2 id="titulo-launchpad">Launchpad</h2><p>Aplicaciones y opciones de Quimera</p></div></div>
          <label class="busqueda"><Icono nombre="buscar" /><input bind:this={campo} bind:value={filtro} type="search" placeholder="Buscar" aria-label="Buscar aplicaciones" /><kbd>Esc</kbd></label>
        </header>
        {#if resultados.length}
          <div class="rejilla" aria-label="Opciones de Quimera">
            {#each resultados as opcion, indice (opcion.id)}
              <button class="aplicacion" style={`--tono:${opcion.tono};--orden:${indice}`} title={opcion.detalle} onclick={() => ejecutar(opcion.abrir)}>
                <span class="icono-aplicacion">{#if opcion.logo}<Logo />{:else}<Icono nombre={opcion.icono} />{/if}</span>
                <span>{opcion.titulo}</span>
              </button>
            {/each}
          </div>
        {:else}
          <p class="vacio" role="status">No hay aplicaciones que coincidan.</p>
        {/if}
        <footer><span>Quimera</span><span class="puntos" aria-hidden="true"><i></i><i></i></span></footer>
      </section>
    </dialog></Portal>
  {/if}

  <button bind:this={boton} class="boton-launchpad" aria-label={abierto ? 'Cerrar Launchpad' : 'Abrir Launchpad'} aria-haspopup="dialog" aria-expanded={abierto} title={abierto ? 'Cerrar Launchpad' : 'Launchpad de Quimera'} onclick={() => void alternar()}>
    <Logo />
  </button>
</div>

<style>
  .launchpad-shell { position:fixed; z-index:120; left:14px; bottom:14px; color:var(--txt); font-family:var(--sans); }
  .boton-launchpad { display:grid; place-items:center; width:50px; height:50px; padding:7px; border:1px solid var(--linea2); border-radius:16px; background:var(--glass-reflejo,none),var(--barra-cristal); box-shadow:var(--sombra-ventana); transition:transform .16s ease, background .16s ease; }
  .boton-launchpad:hover { transform:translateY(-3px) scale(1.04); background:var(--hover); }
  .boton-launchpad :global(.logo) { width:100%; height:100%; border-radius:12px; }
  .boton-launchpad:focus-visible,.aplicacion:focus-visible { outline:2px solid var(--focus-line); outline-offset:4px; }
  .launchpad-fondo { position:fixed; inset:0; z-index:110; display:grid; place-items:center; width:100vw; height:100dvh; max-width:none; max-height:none; margin:0; padding:24px; border:0; overflow:auto; background:color-mix(in srgb,var(--bg) 48%,transparent); color:var(--txt); backdrop-filter:blur(25px) saturate(1.15); }
  .launchpad { display:grid; grid-template-rows:auto minmax(0,1fr) auto; gap:20px; width:min(1120px,100%); max-height:100%; animation:zoom-in .28s cubic-bezier(.2,.8,.2,1) both; }
  header { display:flex; align-items:center; justify-content:space-between; gap:24px; }
  .identidad { display:flex; align-items:center; gap:12px; }
  .logo-titulo { display:grid; place-items:center; width:42px; height:42px; padding:5px; border:1px solid var(--linea2); border-radius:13px; background:var(--panel); }
  .logo-titulo :global(.logo) { width:100%; height:100%; border-radius:9px; }
  h2,p { margin:0; }
  h2 { font-size:var(--f-titulo); font-weight:700; }
  .identidad p { margin-top:3px; color:var(--txt2); font-size:var(--f-sec); }
  .busqueda { display:flex; align-items:center; gap:10px; width:min(350px,48%); min-height:42px; padding:0 12px; border:1px solid var(--linea2); border-radius:12px; background:var(--glass-reflejo,none),var(--campo); color:var(--txt2); }
  .busqueda :global(.ic) { flex:none; width:18px; height:18px; }
  .busqueda input { flex:1; min-width:0; border:0; outline:0; background:transparent; color:var(--txt); font:var(--f-sec) var(--sans); }
  .busqueda input::placeholder { color:var(--txt3); }
  kbd { padding:2px 5px; border:1px solid var(--linea); border-radius:5px; color:var(--txt3); font:.625rem var(--mono); }
  .rejilla { display:grid; grid-template-columns:repeat(6,minmax(0,1fr)); align-content:center; gap:20px 12px; overflow:auto; padding:8px 10px; }
  .aplicacion { display:grid; justify-items:center; align-content:start; gap:9px; min-width:0; padding:10px 6px; border:1px solid transparent; border-radius:16px; color:var(--txt); font-size:var(--f-sec); text-align:center; overflow-wrap:anywhere; transition:transform .16s ease, background .16s ease; animation:icono-aparece .32s cubic-bezier(.2,.8,.2,1) both; animation-delay:calc(min(var(--orden),16) * 16ms); }
  .aplicacion:hover { transform:translateY(-4px) scale(1.04); border-color:var(--linea); background:color-mix(in srgb,var(--panel) 50%,transparent); }
  .icono-aplicacion { display:grid; place-items:center; width:68px; height:68px; padding:15px; border:1px solid color-mix(in srgb,var(--tono) 62%,white); border-radius:20px; background:linear-gradient(145deg,color-mix(in srgb,var(--tono) 92%,white),var(--tono)); color:#fff; box-shadow:0 9px 24px color-mix(in srgb,var(--tono) 34%,transparent),inset 0 1px 2px #ffffff88; }
  .icono-aplicacion :global(.ic) { width:34px; height:34px; stroke-width:1.7; }
  .icono-aplicacion :global(.logo) { width:100%; height:100%; border-radius:12px; }
  .vacio { align-self:center; justify-self:center; color:var(--txt2); }
  footer { display:flex; align-items:center; justify-content:center; gap:10px; padding-top:6px; color:var(--txt2); font-size:var(--f-sec); }
  .puntos { display:flex; gap:5px; }
  .puntos i { width:6px; height:6px; border-radius:50%; background:var(--txt3); }
  .puntos i:first-child { background:var(--txt); }
  @keyframes zoom-in { from { opacity:0; transform:scale(.88) translateY(16px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @keyframes icono-aparece { from { opacity:0; transform:scale(.76) translateY(10px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @media(prefers-reduced-motion:reduce) { .boton-launchpad,.aplicacion { transition:none; }.launchpad { animation:none; } }
  @media(max-width:850px) { .rejilla { grid-template-columns:repeat(5,minmax(0,1fr)); gap:12px 8px; }.launchpad-fondo { padding:20px; } }
  @media(max-width:620px) { .launchpad-shell { left:10px; bottom:10px; }.boton-launchpad { width:46px; height:46px; }.launchpad-fondo { padding:16px; }.launchpad { gap:14px; }.rejilla { grid-template-columns:repeat(4,minmax(0,1fr)); gap:8px 4px; }.icono-aplicacion { width:58px; height:58px; padding:12px; border-radius:17px; }.icono-aplicacion :global(.ic) { width:30px; height:30px; }.aplicacion { padding:8px 3px; font-size:.6875rem; }header { align-items:flex-start; flex-direction:column; gap:12px; }.busqueda { width:100%; } }
  @media(max-width:390px) { .rejilla { grid-template-columns:repeat(3,minmax(0,1fr)); } }
</style>
