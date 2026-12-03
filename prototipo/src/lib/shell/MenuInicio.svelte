<script lang="ts">
  import { tick } from 'svelte';
  import { fade } from 'svelte/transition';
  import { irSeccion, nav } from '$lib/estado';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import { aplicaciones, abrirPanel, enfocarVentanaActiva, mostrarPrincipal, type Aplicacion } from './escritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import Portal from '$lib/ui/Portal.svelte';
  import type { NombreIcono } from '$lib/iconos';

  type Opcion = { id: string; titulo: string; detalle: string; icono: NombreIcono; buscar: string; tono: string; abrir: () => void; logo?: boolean };
  type Orden = 'alfabetico' | 'favoritos';
  const CLAVE_FAVORITOS = 'quimera-launchpad-favoritos-v1';

  function leerFavoritos(): string[] {
    try {
      const datos: unknown = JSON.parse(localStorage.getItem(CLAVE_FAVORITOS) ?? '[]');
      return Array.isArray(datos) ? datos.filter((id): id is string => typeof id === 'string') : [];
    } catch { return []; }
  }

  let abierto = $state(false);
  let filtro = $state('');
  let orden = $state<Orden>('alfabetico');
  let favoritos = $state(leerFavoritos());
  let raiz: HTMLDivElement;
  let superficie = $state<HTMLDialogElement>();
  let boton: HTMLButtonElement;
  let campo = $state<HTMLInputElement>();
  let botonSalir = $state<HTMLButtonElement>();
  let errorSalida = $state<string | null>(null);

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

  const resultados = $derived(opciones
    .filter((opcion) => `${opcion.titulo} ${opcion.detalle} ${opcion.buscar}`.toLocaleLowerCase().includes(filtro.trim().toLocaleLowerCase()))
    .sort((a, b) => {
      if (orden === 'favoritos') {
        const diferencia = Number(favoritos.includes(b.id)) - Number(favoritos.includes(a.id));
        if (diferencia) return diferencia;
      }
      return a.titulo.localeCompare(b.titulo, 'es', { sensitivity: 'base' });
    }));

  function alternarFavorito(id: string) {
    favoritos = favoritos.includes(id) ? favoritos.filter(actual => actual !== id) : [...favoritos, id];
    try { localStorage.setItem(CLAVE_FAVORITOS, JSON.stringify(favoritos)); } catch { /* El orden de favoritos se mantiene durante esta sesión. */ }
  }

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

  async function salir() {
    if (authFde.cerrandoSesion || !window.confirm('¿Cerrar sesión? Guarda tu trabajo antes de continuar.')) return;
    errorSalida = null;
    await cerrarSesionEscritorio();
    errorSalida = authFde.error;
    await tick();
    if (abierto && errorSalida && (document.activeElement === document.body || document.activeElement === superficie)) botonSalir?.focus();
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
    <Portal><dialog bind:this={superficie} class="launchpad-fondo" open aria-label="Launchpad de Quimera" aria-modal="true" transition:fade={{ duration: 180 }} onclick={(evento) => { if (abierto && evento.target === evento.currentTarget) void cerrar(true); }}>
      <section class="launchpad" aria-labelledby="titulo-launchpad">
        <header>
          <div class="identidad"><span class="logo-titulo"><Logo /></span><div><h2 id="titulo-launchpad">Launchpad</h2><p>Aplicaciones y opciones de Quimera</p></div></div>
          <div class="controles">
            <label class="busqueda"><Icono nombre="buscar" /><input bind:this={campo} bind:value={filtro} type="search" placeholder="Buscar" aria-label="Buscar aplicaciones" /><kbd>Esc</kbd></label>
            <label class="ordenar">Ordenar
              <select bind:value={orden} aria-label="Ordenar opciones">
                <option value="alfabetico">Alfabéticamente</option>
                <option value="favoritos">Favoritos primero</option>
              </select>
            </label>
          </div>
        </header>
        {#if resultados.length}
          <div class="rejilla" aria-label="Opciones de Quimera">
            {#each resultados as opcion, indice (opcion.id)}
              <article class="aplicacion" style={`--tono:${opcion.tono};--orden:${indice}`}>
                <button class="abrir-aplicacion" title={opcion.detalle} onclick={() => ejecutar(opcion.abrir)}>
                  <span class="icono-aplicacion">{#if opcion.logo}<Logo />{:else}<Icono nombre={opcion.icono} />{/if}</span>
                  <span class="nombre-aplicacion">{opcion.titulo}</span>
                </button>
                <button class="favorito" class:marcado={favoritos.includes(opcion.id)} aria-label={favoritos.includes(opcion.id) ? `Quitar ${opcion.titulo} de favoritos` : `Añadir ${opcion.titulo} a favoritos`} aria-pressed={favoritos.includes(opcion.id)} title={favoritos.includes(opcion.id) ? 'Quitar de favoritos' : 'Añadir a favoritos'} onclick={() => alternarFavorito(opcion.id)}><span aria-hidden="true">{favoritos.includes(opcion.id) ? '★' : '☆'}</span></button>
              </article>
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
  </dialog></Portal>
  {/if}

  <button bind:this={boton} class="boton-launchpad" aria-label={abierto ? 'Cerrar Launchpad' : 'Abrir Launchpad'} aria-haspopup="dialog" aria-expanded={abierto} title={abierto ? 'Cerrar Launchpad' : 'Launchpad de Quimera'} onclick={() => void alternar()}>
    <svg class="icono-launchpad" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id="launchpad-rojo" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#f27950" /><stop offset="1" stop-color="#bb332b" /></linearGradient>
        <linearGradient id="launchpad-ambar" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#f4c27c" /><stop offset="1" stop-color="#d56a3d" /></linearGradient>
        <linearGradient id="launchpad-vino" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#dc5941" /><stop offset="1" stop-color="#79251f" /></linearGradient>
        <linearGradient id="launchpad-oro" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#f0a05f" /><stop offset="1" stop-color="#ad3c2b" /></linearGradient>
      </defs>
      <rect x="5" y="5" width="25" height="25" rx="7" fill="url(#launchpad-rojo)" />
      <rect x="34" y="5" width="25" height="25" rx="7" fill="url(#launchpad-ambar)" />
      <rect x="5" y="34" width="25" height="25" rx="7" fill="url(#launchpad-vino)" />
      <rect x="34" y="34" width="25" height="25" rx="7" fill="url(#launchpad-oro)" />
      <path d="M12 8h11M41 8h11M12 37h11M41 37h11" stroke="#fff4e8" stroke-opacity=".58" stroke-width="2" stroke-linecap="round" />
      <rect x="4.5" y="4.5" width="55" height="55" rx="11.5" fill="none" stroke="#fff4e8" stroke-opacity=".36" />
    </svg>
  </button>
</div>

<style>
  .launchpad-shell { position:fixed; z-index:120; left:14px; bottom:14px; color:var(--txt); font-family:var(--sans); }
  .boton-launchpad { display:grid; place-items:center; width:50px; height:50px; padding:7px; border:1px solid var(--linea2); border-radius:16px; background:var(--glass-reflejo,none),var(--barra-cristal); box-shadow:var(--sombra-ventana); transition:transform .16s ease, background .16s ease; }
  .boton-launchpad:hover { transform:translateY(-3px) scale(1.04); background:var(--hover); }
  .icono-launchpad { width:100%; height:100%; filter:drop-shadow(0 2px 5px #451b1c66); }
  .boton-launchpad:focus-visible,.abrir-aplicacion:focus-visible,.favorito:focus-visible { outline:2px solid var(--focus-line); outline-offset:4px; }
  .launchpad-fondo { position:fixed; inset:0; z-index:110; display:grid; place-items:center; width:100vw; height:100dvh; max-width:none; max-height:none; margin:0; padding:24px; border:0; overflow:auto; background:color-mix(in srgb,var(--bg) 48%,transparent); color:var(--txt); backdrop-filter:blur(25px) saturate(1.15); }
  .launchpad { display:grid; grid-template-rows:auto minmax(0,1fr) auto; gap:20px; width:min(1120px,100%); max-height:100%; animation:zoom-in .28s cubic-bezier(.2,.8,.2,1) both; }
  header { display:flex; align-items:center; justify-content:space-between; gap:24px; }
  .identidad { display:flex; align-items:center; gap:12px; }
  .logo-titulo { display:grid; place-items:center; width:42px; height:42px; padding:5px; border:1px solid var(--linea2); border-radius:13px; background:var(--panel); }
  .logo-titulo :global(.logo) { width:100%; height:100%; border-radius:50%; box-shadow:0 2px 8px #0003; }
  h2,p { margin:0; }
  h2 { font-size:var(--f-titulo); font-weight:700; }
  .identidad p { margin-top:3px; color:var(--txt2); font-size:var(--f-sec); }
  .controles { display:flex; align-items:center; justify-content:flex-end; gap:10px; width:min(540px,58%); }
  .busqueda { display:flex; align-items:center; gap:10px; flex:1; min-width:140px; min-height:44px; padding:0 12px; border:1px solid color-mix(in srgb,var(--linea2) 65%,white); border-radius:14px; background:var(--glass-reflejo,none),color-mix(in srgb,var(--campo) 72%,transparent); color:var(--txt2); backdrop-filter:blur(16px) saturate(1.35); box-shadow:inset 0 1px 1px #ffffff55,0 5px 14px #0002; }
  .busqueda :global(.ic) { flex:none; width:18px; height:18px; }
  .busqueda input { flex:1; min-width:0; min-height:44px; border:0; outline:0; background:transparent; color:var(--txt); font:var(--f-sec) var(--sans); }
  .busqueda input::placeholder { color:var(--txt3); }
  kbd { padding:2px 5px; border:1px solid var(--linea); border-radius:5px; color:var(--txt3); font:.625rem var(--mono); }
  .ordenar { display:flex; align-items:center; gap:7px; color:var(--txt2); font-size:var(--f-sec); white-space:nowrap; }
  .ordenar select { max-width:170px; min-height:42px; padding:0 30px 0 11px; border:1px solid color-mix(in srgb,var(--linea2) 65%,white); border-radius:14px; outline:0; background:var(--glass-reflejo,none),color-mix(in srgb,var(--campo) 72%,transparent); color:var(--txt); font:inherit; backdrop-filter:blur(16px) saturate(1.35); box-shadow:inset 0 1px 1px #ffffff55,0 5px 14px #0002; }
  .ordenar select:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .rejilla { display:grid; grid-template-columns:repeat(6,minmax(0,1fr)); align-content:center; gap:20px 12px; overflow:auto; padding:8px 10px; }
  .aplicacion { position:relative; display:grid; justify-items:center; min-width:0; border:1px solid transparent; border-radius:20px; animation:icono-aparece .32s cubic-bezier(.2,.8,.2,1) both; animation-delay:calc(min(var(--orden),16) * 16ms); }
  .aplicacion:hover { border-color:var(--linea); background:color-mix(in srgb,var(--panel) 40%,transparent); }
  .abrir-aplicacion { display:grid; justify-items:center; align-content:start; gap:9px; width:100%; min-width:0; padding:10px 6px; border:0; border-radius:inherit; background:transparent; color:var(--txt); font:var(--f-sec) var(--sans); text-align:center; overflow-wrap:anywhere; transition:transform .16s ease; }
  .abrir-aplicacion:hover { transform:translateY(-3px); }
  .nombre-aplicacion { max-width:100%; }
  .favorito { position:absolute; top:4px; right:4px; display:grid; place-items:center; width:28px; height:28px; border:1px solid color-mix(in srgb,var(--linea2) 55%,white); border-radius:50%; background:color-mix(in srgb,var(--panel) 42%,transparent); color:var(--txt2); font-size:1.05rem; line-height:1; opacity:0; backdrop-filter:blur(12px); transition:opacity .14s ease,transform .14s ease,color .14s ease; }
  .aplicacion:hover .favorito,.favorito:focus-visible,.favorito.marcado { opacity:1; }
  .favorito:hover { transform:scale(1.12); color:var(--pri-t); }
  .favorito.marcado { color:var(--pri-t); }
  .icono-aplicacion { position:relative; isolation:isolate; display:grid; place-items:center; width:68px; height:68px; padding:15px; overflow:hidden; border:1px solid #ffffff75; border-radius:23px; background:radial-gradient(ellipse at 28% 5%,#ffffff38,transparent 38%),linear-gradient(145deg,#424750a8,#15181ddd 50%,#30353dcc),color-mix(in srgb,var(--tono) 13%,#101216); color:#f4f7fb; backdrop-filter:blur(18px) saturate(1.2); box-shadow:inset 0 1px 2px #ffffffa8,inset 0 -9px 18px #0009,0 10px 24px #0005; }
  .icono-aplicacion::before { content:''; position:absolute; inset:0 0 46%; z-index:2; border-radius:inherit; background:linear-gradient(#ffffff3b,transparent); pointer-events:none; }
  .icono-aplicacion :global(.ic) { width:34px; height:34px; color:#f5f8fc; stroke-width:2; filter:drop-shadow(0 1px 2px #0009); }
  .icono-aplicacion :global(.logo) { width:100%; height:100%; border-radius:18px; box-shadow:0 2px 8px #0008; }
  .icono-aplicacion :global(.logo img) { border-radius:inherit; }
  .vacio { align-self:center; justify-self:center; color:var(--txt2); }
  footer { display:flex; flex-wrap:wrap; align-items:center; gap:8px 12px; padding-top:8px; border-top:1px solid var(--linea2); color:var(--txt2); font-size:var(--f-sec); }
  .marca { margin-inline-end:auto; }
  .salir { min-height:44px; white-space:normal; }
  .error-sesion { flex-basis:100%; padding:8px 12px; border-radius:var(--r-control); color:var(--rojo); background:var(--rojof); overflow-wrap:anywhere; }
  @keyframes zoom-in { from { opacity:0; transform:scale(.88) translateY(16px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @keyframes icono-aparece { from { opacity:0; transform:scale(.76) translateY(10px); } to { opacity:1; transform:scale(1) translateY(0); } }
  @media(prefers-reduced-motion:reduce) { .boton-launchpad,.abrir-aplicacion,.favorito { transition:none; }.launchpad,.aplicacion { animation:none; } }
  @media(max-width:850px) { .rejilla { grid-template-columns:repeat(5,minmax(0,1fr)); gap:12px 8px; }.launchpad-fondo { padding:20px; } }
  @media(max-width:620px) { .launchpad-shell { left:10px; bottom:10px; }.boton-launchpad { width:46px; height:46px; }.launchpad-fondo { padding:16px; }.launchpad { gap:14px; }.rejilla { grid-template-columns:repeat(4,minmax(0,1fr)); gap:8px 4px; }.icono-aplicacion { width:58px; height:58px; padding:12px; border-radius:20px; }.icono-aplicacion :global(.ic) { width:30px; height:30px; }.icono-aplicacion :global(.logo) { border-radius:15px; }.aplicacion { border-radius:18px; }header { align-items:flex-start; flex-direction:column; gap:12px; }.controles { align-items:stretch; flex-direction:column; width:100%; gap:8px; }.busqueda { width:100%; }.ordenar { justify-content:space-between; }.ordenar select { flex:1; max-width:none; } }
  @media(hover:none) { .favorito { opacity:.85; } }
  @media(max-width:390px) { .rejilla { grid-template-columns:repeat(3,minmax(0,1fr)); } }
</style>
