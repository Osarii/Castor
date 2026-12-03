<script lang="ts">
  import { tick } from 'svelte';
  import { irSeccion, nav } from '$lib/estado';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { aplicaciones, abrirPanel, enfocarVentanaActiva, mostrarPrincipal, type Aplicacion } from './escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import { modalNativo, suave } from '$lib/ui/transicion';
  import type { NombreIcono } from '$lib/iconos';

  type Opcion = { id: string; titulo: string; detalle: string; icono: NombreIcono; buscar: string; tono: string; abrir: () => void; logo?: boolean };

  let abierto = $state(false);
  let filtro = $state('');
  let superficie = $state<HTMLDialogElement>();
  let boton: HTMLButtonElement;
  let campo = $state<HTMLInputElement>();
  let botonSalir = $state<HTMLButtonElement>();
  let errorSalida = $state<string | null>(null);

  const tonos = ['celeste', 'indigo', 'verde', 'ambar', 'rosa', 'azul', 'violeta', 'turquesa'];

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

  async function abrir() {
    abierto = true;
    await tick();
    // Svelte puede reutilizar el diálogo si se vuelve a abrir durante la transición de salida.
    if (superficie && !superficie.open) superficie.showModal();
    campo?.focus();
  }

  function cerrar(accion?: () => void) {
    if (!abierto) return;
    superficie?.close();
    boton.focus();
    abierto = false;
    filtro = '';
    accion?.();
  }

  async function salir() {
    if (authFde.cerrandoSesion || !window.confirm('¿Cerrar sesión? Guarda tu trabajo antes de continuar.')) return;
    errorSalida = null;
    await cerrarSesionEscritorio();
    errorSalida = authFde.error;
    await tick();
    if (abierto && errorSalida && (document.activeElement === document.body || document.activeElement === superficie)) botonSalir?.focus();
  }
</script>

<div class="launchpad-shell">
  {#if abierto}
    <dialog bind:this={superficie} use:modalNativo transition:suave|global={{ soloOpacidad: true }}
      class="launchpad-fondo" aria-label="Launchpad de Quimera" aria-modal={abierto}
      oncancel={(evento) => { evento.preventDefault(); cerrar(); }}
      onclick={(evento) => { if (evento.target === evento.currentTarget) cerrar(); }}>
      <section class="launchpad" aria-labelledby="titulo-launchpad">
        <header>
          <div class="identidad"><span class="logo-titulo"><Logo /></span><div><h2 id="titulo-launchpad">Launchpad</h2><p>Aplicaciones y opciones de Quimera</p></div></div>
          <label class="busqueda"><Icono nombre="buscar" /><input bind:this={campo} bind:value={filtro} type="search" placeholder="Buscar" aria-label="Buscar aplicaciones" /><kbd>Esc</kbd></label>
        </header>
        {#if resultados.length}
          <div class="rejilla" role="group" aria-label="Opciones de Quimera">
            {#each resultados as opcion, indice (opcion.id)}
              <button type="button" class="aplicacion" style:--tono={`var(--launchpad-${opcion.tono})`} style:--orden={indice} title={opcion.detalle} onclick={() => cerrar(opcion.abrir)}>
                <span class="icono-aplicacion">{#if opcion.logo}<Logo />{:else}<Icono nombre={opcion.icono} />{/if}</span>
                <span>{opcion.titulo}</span>
              </button>
            {/each}
          </div>
        {:else}
          <p class="vacio" role="status">No hay aplicaciones que coincidan.</p>
        {/if}
        <footer>
          <span class="marca">Quimera</span>
          {#if authFde.usuario}
            <button bind:this={botonSalir} type="button" class="b peligro salir" disabled={authFde.cerrandoSesion} onclick={salir}>
              {#if authFde.cerrandoSesion}<span role="status">Cerrando sesión…</span>{:else}Cerrar sesión{/if}
            </button>
            {#if errorSalida && !authFde.cerrandoSesion}
              <p class="error-sesion" role="alert">{errorSalida}</p>
            {/if}
          {/if}
        </footer>
      </section>
    </dialog>
  {/if}

  <button bind:this={boton} type="button" class="boton-launchpad" aria-label="Abrir Launchpad" aria-haspopup="dialog" aria-expanded={abierto} title="Launchpad de Quimera" onclick={abrir}>
    <Logo />
  </button>
</div>

<style>
  .launchpad-shell { position:fixed; z-index:120; left:14px; bottom:14px; color:var(--txt); font-family:var(--sans); }
  .boton-launchpad { display:grid; place-items:center; width:50px; height:50px; padding:7px; border:1px solid var(--linea2); border-radius:16px; background:var(--glass-reflejo,none),var(--barra-cristal); box-shadow:var(--sombra-ventana); transition:transform .16s ease, background .16s ease; }
  .boton-launchpad:hover { transform:translateY(-3px) scale(1.04); background:var(--hover); }
  .boton-launchpad :global(.logo) { width:100%; height:100%; border-radius:12px; }
  .boton-launchpad:focus-visible,.aplicacion:focus-visible { outline:2px solid var(--focus-line); outline-offset:4px; }
  .launchpad-fondo { position:fixed; inset:0; display:grid; place-items:safe center; width:100%; height:100dvh; max-width:none; max-height:none; margin:0; padding:24px; border:0; overflow:auto; background:color-mix(in srgb,var(--bg) 92%,transparent); color:var(--txt); backdrop-filter:blur(25px) saturate(1.15); }
  .launchpad-fondo:not([open]) { pointer-events:none; }
  .launchpad-fondo::backdrop { background:transparent; }
  .launchpad {
    --launchpad-celeste:#30a7ed; --launchpad-indigo:#7864e8; --launchpad-verde:#34b889; --launchpad-ambar:#ea9c38;
    --launchpad-rosa:#eb6474; --launchpad-azul:#4d91d9; --launchpad-violeta:#ba6ad8; --launchpad-turquesa:#26a9a2;
    --launchpad-tinta:white;
    display:grid; grid-template-rows:auto minmax(8rem,1fr) auto; gap:20px; width:min(1120px,100%); max-height:100%;
    animation:zoom-in .28s cubic-bezier(.2,.8,.2,1) both;
  }
  header { display:flex; align-items:center; justify-content:space-between; gap:24px; }
  .identidad { display:flex; align-items:center; gap:12px; }
  .logo-titulo { display:grid; place-items:center; width:42px; height:42px; padding:5px; border:1px solid var(--linea2); border-radius:13px; background:var(--panel); }
  .logo-titulo :global(.logo) { width:100%; height:100%; border-radius:9px; }
  h2,p { margin:0; }
  h2 { font-size:var(--f-titulo); font-weight:700; }
  .identidad p { margin-top:3px; color:var(--txt2); font-size:var(--f-sec); }
  .busqueda { display:flex; align-items:center; gap:10px; width:min(350px,48%); min-height:44px; padding:0 12px; border:1px solid var(--linea2); border-radius:12px; background:var(--glass-reflejo,none),var(--campo); color:var(--txt2); }
  .busqueda:focus-within { outline:2px solid var(--focus-line); outline-offset:2px; }
  .busqueda :global(.ic) { flex:none; width:18px; height:18px; }
  .busqueda input { flex:1; min-width:0; min-height:44px; border:0; outline:0; background:transparent; color:var(--txt); font:var(--f-base) var(--sans); }
  .busqueda input::placeholder { color:var(--txt3); }
  kbd { padding:2px 5px; border:1px solid var(--linea); border-radius:5px; color:var(--txt3); font:.625rem var(--mono); }
  .rejilla { display:grid; grid-template-columns:repeat(6,minmax(0,1fr)); align-content:safe center; gap:20px 12px; overflow:auto; padding:8px 10px; }
  .aplicacion { display:grid; justify-items:center; align-content:start; gap:9px; min-width:0; padding:10px 6px; border:1px solid transparent; border-radius:16px; color:var(--txt); font-size:var(--f-sec); text-align:center; overflow-wrap:anywhere; transition:transform .16s ease, background .16s ease; animation:icono-aparece .32s cubic-bezier(.2,.8,.2,1) both; animation-delay:calc(min(var(--orden),16) * 16ms); }
  .aplicacion:hover { transform:translateY(-4px) scale(1.04); border-color:var(--linea); background:color-mix(in srgb,var(--panel) 50%,transparent); }
  .icono-aplicacion { display:grid; place-items:center; width:68px; height:68px; padding:15px; border:1px solid color-mix(in srgb,var(--tono) 62%,var(--launchpad-tinta)); border-radius:20px; background:linear-gradient(145deg,color-mix(in srgb,var(--tono) 92%,var(--launchpad-tinta)),var(--tono)); color:var(--launchpad-tinta); box-shadow:0 9px 24px color-mix(in srgb,var(--tono) 34%,transparent),inset 0 1px 2px color-mix(in srgb,var(--launchpad-tinta) 53%,transparent); }
  .icono-aplicacion :global(.ic) { width:34px; height:34px; stroke-width:1.7; }
  .icono-aplicacion :global(.logo) { width:100%; height:100%; border-radius:12px; }
  .vacio { align-self:center; justify-self:center; color:var(--txt2); }
  footer { display:flex; flex-wrap:wrap; align-items:center; gap:8px 12px; padding-top:8px; border-top:1px solid var(--linea2); color:var(--txt2); font-size:var(--f-sec); }
  .marca { margin-inline-end:auto; }
  .salir { min-height:44px; white-space:normal; }
  .error-sesion { flex-basis:100%; padding:8px 12px; border-radius:var(--r-control); color:var(--rojo); background:var(--rojof); overflow-wrap:anywhere; }
  @keyframes zoom-in { from { opacity:0; transform:scale(.88) translateY(16px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @keyframes icono-aparece { from { opacity:0; transform:scale(.76) translateY(10px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @media(prefers-reduced-motion:reduce) { .boton-launchpad,.aplicacion { transition:none; transform:none; }.launchpad,.aplicacion { animation:none; } }
  @media(max-width:850px) { .rejilla { grid-template-columns:repeat(5,minmax(0,1fr)); gap:12px 8px; }.launchpad-fondo { padding:20px; } }
  @media(max-width:620px) { .launchpad-shell { left:10px; bottom:10px; }.boton-launchpad { width:46px; height:46px; }.launchpad-fondo { padding:16px; }.launchpad { gap:14px; }.rejilla { grid-template-columns:repeat(4,minmax(0,1fr)); gap:8px 4px; }.icono-aplicacion { width:58px; height:58px; padding:12px; border-radius:17px; }.icono-aplicacion :global(.ic) { width:30px; height:30px; }.aplicacion { padding:8px 3px; font-size:var(--f-sec); }header { align-items:flex-start; flex-direction:column; gap:12px; }.busqueda { width:100%; } }
  @media(max-width:390px) { .rejilla { grid-template-columns:repeat(3,minmax(0,1fr)); } }
</style>
