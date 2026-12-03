<script lang="ts">
  import { tick } from 'svelte';
  import { ir, irSeccion, nav } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { suave } from '$lib/ui/transicion';
  import { abrirPanel, mostrarPrincipal } from './escritorio.svelte';

  let abierto = $state(false);
  let filtro = $state('');
  let raiz: HTMLDivElement;
  let boton: HTMLButtonElement;
  let campo = $state<HTMLInputElement>();

  const opciones = [
    { titulo: 'Tablero', detalle: 'Fases y avance', icono: 'mosaico', buscar: 'tareas fases', abrir: () => abrirPanel('tablero') },
    { titulo: 'Trabajo', detalle: 'Proyectos y tareas', icono: 'maletin', buscar: 'proyectos tareas', abrir: () => { mostrarPrincipal(); irSeccion('proyectos'); } },
    { titulo: 'Proyectos', detalle: 'Mostrar u ocultar proyectos', icono: 'maletin', buscar: 'lista árbol', abrir: alternarProyectos },
    { titulo: 'Reuniones', detalle: 'Abrir reuniones', icono: 'video', buscar: 'llamadas', abrir: () => { mostrarPrincipal(); ir('reuniones'); } },
    { titulo: 'Reportes', detalle: 'Abrir reportes', icono: 'chat', buscar: 'informes', abrir: () => { mostrarPrincipal(); ir('escucha'); } },
    { titulo: 'Biblioteca', detalle: 'Recursos y biblioteca', icono: 'libro', buscar: 'recursos', abrir: () => { mostrarPrincipal(); irSeccion('biblioteca'); } },
    { titulo: 'Ajustes', detalle: 'Preferencias de Quimera', icono: 'ajustes', buscar: 'configuración preferencias', abrir: () => { mostrarPrincipal(); irSeccion('ajustes'); } },
  ] as const;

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

  function alternarProyectos() {
    mostrarPrincipal();
    irSeccion('proyectos');
    if (window.matchMedia('(max-width: 720px)').matches) nav.menuMovil = !nav.menuMovil;
    else nav.arbolVisible = !nav.arbolVisible;
  }

  function cerrarFuera(evento: MouseEvent) {
    if (abierto && !raiz?.contains(evento.target as Node)) void cerrar();
  }

  function tecla(evento: KeyboardEvent) {
    if (abierto && evento.key === 'Escape') {
      evento.preventDefault();
      void cerrar(true);
    }
  }
</script>

<svelte:window onclick={cerrarFuera} onkeydown={tecla} />

<div class="inicio-shell" bind:this={raiz}>
  {#if abierto}
    <dialog class="menu-inicio" transition:suave|global open aria-labelledby="titulo-menu-inicio" aria-modal="false">
      <label class="busqueda">
        <Icono nombre="buscar" />
        <input bind:this={campo} bind:value={filtro} type="search" placeholder="Buscar opciones" aria-label="Buscar opciones" />
        <kbd>Esc</kbd>
      </label>
      <div class="encabezado"><h2 id="titulo-menu-inicio">Opciones</h2><span>Quimera</span></div>
      {#if resultados.length}
        <div class="opciones">
          {#each resultados as opcion (opcion.titulo)}
            <button class="opcion" onclick={() => ejecutar(opcion.abrir)}>
              <span class="icono-opcion"><Icono nombre={opcion.icono} /></span>
              <span class="texto-opcion"><strong>{opcion.titulo}</strong><small>{opcion.detalle}</small></span>
              <Icono nombre="sig" clase="flecha" />
            </button>
          {/each}
        </div>
      {:else}
        <p class="vacio" role="status">No hay opciones que coincidan.</p>
      {/if}
      <footer><span>Menú de página</span><span class="indicador"></span></footer>
    </dialog>
  {/if}

  <button bind:this={boton} class="boton-inicio" aria-label={abierto ? 'Cerrar opciones' : 'Abrir opciones'} aria-haspopup="dialog" aria-expanded={abierto} title={abierto ? 'Cerrar opciones' : 'Abrir opciones'} onclick={() => void alternar()}>
    <span class="marca-windows" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
  </button>
</div>

<style>
  .inicio-shell { position:fixed; z-index:90; left:14px; bottom:14px; color:var(--txt); font-family:var(--sans); }
  .boton-inicio { display:grid; place-items:center; width:48px; height:48px; border:1px solid var(--linea2); border-radius:14px; background:var(--glass-reflejo,none),var(--barra-cristal); box-shadow:var(--sombra-ventana); transition:transform .14s ease, background .14s ease; }
  .boton-inicio:hover { transform:translateY(-2px); background:var(--hover); }
  .boton-inicio:focus-visible,.opcion:focus-visible { outline:2px solid var(--focus-line); outline-offset:3px; }
  .marca-windows { display:grid; grid-template-columns:repeat(2,9px); grid-template-rows:repeat(2,9px); gap:2px; transform:skewY(-4deg); }
  .marca-windows i { display:block; border-radius:1px; background:linear-gradient(145deg,#55ddfa,#1689ef); box-shadow:0 0 5px #25b9f966; }
  .menu-inicio { position:absolute; left:0; bottom:60px; width:min(390px,calc(100vw - 28px)); max-height:min(620px,calc(100dvh - 92px)); overflow:auto; margin:0; padding:16px; border:1px solid var(--linea2); border-radius:20px; background:var(--glass-reflejo,none),var(--barra-cristal); color:inherit; box-shadow:0 18px 55px #0005,var(--sombra-ventana); backdrop-filter:blur(24px); animation:aparecer .16s ease-out; }
  .busqueda { display:flex; align-items:center; gap:10px; min-height:44px; padding:0 12px; border:1px solid var(--linea2); border-radius:12px; background:var(--campo); color:var(--txt2); }
  .busqueda :global(.ic) { flex:none; width:18px; height:18px; }
  .busqueda input { flex:1; min-width:0; border:0; outline:0; background:transparent; color:var(--txt); font:var(--f-sec) var(--sans); }
  .busqueda input::placeholder { color:var(--txt3); }
  kbd { padding:2px 5px; border:1px solid var(--linea); border-radius:5px; color:var(--txt3); font: .625rem var(--mono); }
  .encabezado { display:flex; align-items:baseline; justify-content:space-between; margin:18px 2px 8px; }
  h2 { margin:0; font-size:var(--f-base); font-weight:700; }
  .encabezado span,.vacio,footer { color:var(--txt3); font-size:var(--f-sec); }
  .opciones { display:grid; gap:4px; }
  .opcion { display:flex; align-items:center; gap:12px; width:100%; min-height:58px; padding:7px 9px; border:1px solid transparent; border-radius:12px; color:var(--txt); text-align:left; }
  .opcion:hover { border-color:var(--linea); background:var(--hover); }
  .icono-opcion { display:grid; place-items:center; width:38px; height:38px; flex:none; border:1px solid var(--linea); border-radius:11px; background:var(--panel); color:var(--pri-t); }
  .icono-opcion :global(.ic) { width:19px; height:19px; }
  .texto-opcion { display:grid; gap:2px; flex:1; min-width:0; }
  .texto-opcion strong { font-size:var(--f-sec); font-weight:650; }
  .texto-opcion small { color:var(--txt3); font-size:.6875rem; }
  .opcion :global(.flecha) { width:14px; height:14px; color:var(--txt3); transform:rotate(180deg); }
  .vacio { margin:20px 4px; text-align:center; }
  footer { display:flex; align-items:center; justify-content:space-between; margin-top:12px; padding:12px 4px 0; border-top:1px solid var(--linea); }
  .indicador { width:8px; height:8px; border-radius:50%; background:var(--pri); box-shadow:0 0 0 4px color-mix(in srgb,var(--pri) 15%,transparent); }
  @keyframes aparecer { from { opacity:0; transform:translateY(8px) scale(.985); } to { opacity:1; transform:none; } }
  @media(prefers-reduced-motion:reduce) { .boton-inicio,.menu-inicio { animation:none; transition:none; } }
  @media(max-width:420px) { .inicio-shell { left:10px; bottom:10px; }.boton-inicio { width:44px; height:44px; }.menu-inicio { bottom:54px; padding:12px; } }
</style>
