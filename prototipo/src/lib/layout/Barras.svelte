<script lang="ts">
  import { nav, irSeccion, irProyecto, ir, cerrarMenuMovil, proyectos, trabajos, avisos, tema, cambiarTema } from '$lib/estado';
  import { authFde, cerrarSesionEscritorio } from '$lib/estado/authEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import ListaProyectos from './ListaProyectos.svelte';
  import ModalCrearProyecto from './ModalCrearProyecto.svelte';
  let modalCrearAbierto = $state(false);
  let buscarAbierto = $state(false);
  let consulta = $state('');
  let campoBusqueda = $state<HTMLInputElement>();
  $effect(() => { if (buscarAbierto) queueMicrotask(() => campoBusqueda?.focus()); });
  const coincidencias = $derived(proyectos.lista.filter((p) => p.nombre.toLocaleLowerCase('es').includes(consulta.toLocaleLowerCase('es'))));
  const pendientes = $derived(trabajos.lista.filter((t) => t.esperandoFde).length + avisos.lista.filter((a) => !a.resuelto).length);
</script>

<svelte:window onkeydown={(e) => { if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); buscarAbierto = true; } else if (e.key === 'Escape' && buscarAbierto) { buscarAbierto = false; e.preventDefault(); } }} />

{#if nav.menuMovil}<button type="button" class="sb-fondo" aria-label="Cerrar menú" onclick={cerrarMenuMovil}></button>{/if}
<aside class="sb-wrap isla" class:menu-abierto={nav.menuMovil} aria-label="Navegación principal">
  <div class="marca"><span class="logo"><Logo /></span><b>Castor</b></div>
  <nav class="sb-cuerpo" aria-label="Secciones">
    <button class:activo={nav.seccion === 'hoy'} onclick={() => irSeccion('hoy')}><Icono nombre="panel" />Hoy {#if pendientes}<span class="cuenta">{pendientes}</span>{/if}</button>
    <span class="sec">Entradas</span>
    <button class:activo={nav.seccion === 'entradas' && nav.entrada === 'reuniones'} onclick={() => ir('reuniones')}><Icono nombre="cal" />Reuniones</button>
    <button class:activo={nav.seccion === 'entradas' && nav.entrada === 'reportes'} onclick={() => ir('escucha')}><Icono nombre="campana" />Reportes</button>
    <div class="sec con-accion"><span>Proyectos</span><button type="button" aria-label="Nuevo proyecto" title="Nuevo proyecto" onclick={() => modalCrearAbierto = true}><Icono nombre="mas" /></button></div>
    <button class:activo={nav.seccion === 'proyectos' && !nav.proyecto} onclick={() => irSeccion('proyectos')}><Icono nombre="maletin" />Todos los proyectos</button>
    <ListaProyectos onCrearProyecto={() => modalCrearAbierto = true} />
    <span class="sec">Biblioteca</span>
    <button class:activo={nav.seccion === 'biblioteca'} onclick={() => irSeccion('biblioteca')}><Icono nombre="libro" />Casos parecidos</button>
  </nav>
  <div class="pie">
    <button onclick={() => buscarAbierto = true}><Icono nombre="buscar" />Buscar <kbd>⌘K</kbd></button>
    <button onclick={() => cambiarTema(document.querySelector('.sb-wrap') as HTMLElement)}><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} />{tema.actual === 'dark' ? 'Modo claro' : 'Modo oscuro'}</button>
    <div class="cuenta-usuario"><span>{authFde.usuario?.correo ?? 'Cuenta FDE'}</span><button onclick={() => void cerrarSesionEscritorio()}>Cerrar sesión</button></div>
  </div>
</aside>
<ModalCrearProyecto abierto={modalCrearAbierto} alCerrar={() => modalCrearAbierto = false} />
{#if buscarAbierto}<div class="buscador-fondo"><button type="button" class="buscador-cerrar-fondo" aria-label="Cerrar búsqueda" onclick={() => buscarAbierto = false}></button><div class="buscador" role="dialog" tabindex="-1" aria-modal="true" aria-label="Buscar proyectos"><input bind:this={campoBusqueda} type="search" placeholder="Buscar proyecto…" aria-label="Buscar proyecto" bind:value={consulta} />{#each coincidencias as p}<button onclick={() => { irProyecto(p.id); buscarAbierto = false; consulta = ''; }}>{p.nombre}</button>{:else}<p>No hay proyectos que coincidan.</p>{/each}<button onclick={() => buscarAbierto = false}>Cerrar búsqueda</button></div></div>{/if}

<style>
  .sb-wrap{position:fixed;left:10px;top:10px;bottom:10px;width:252px;z-index:20;border-radius:18px;display:flex;flex-direction:column;padding:16px 10px 10px;background:var(--isla)}
  .marca{display:flex;align-items:center;gap:10px;padding:0 8px 20px}.logo{width:30px;height:30px;color:var(--ac)}.marca b{font-size:18px;letter-spacing:-.02em}
  .sb-cuerpo{min-height:0;overflow:auto;display:flex;flex-direction:column;gap:3px}.sb-cuerpo>button,.pie>button{display:flex;align-items:center;gap:10px;width:100%;min-height:38px;padding:8px 10px;border-radius:9px;text-align:left;color:var(--tx-2);font-size:13px}.sb-cuerpo>button:hover,.pie>button:hover,.sb-cuerpo>button.activo{background:var(--bloque-2);color:var(--tx)}.sb-cuerpo>button.activo{box-shadow:inset 3px 0 var(--lima)}.sb-cuerpo :global(.ic){width:17px;height:17px;flex:none}.sec{font:600 11px var(--mono);color:var(--tx-3);padding:18px 10px 5px}.con-accion{display:flex;justify-content:space-between;align-items:center}.con-accion button{width:28px;height:28px;display:grid;place-items:center;border-radius:8px}.con-accion button:hover{background:var(--hover)}.cuenta{margin-left:auto;background:var(--ambar-bg);color:var(--ambar);padding:1px 7px;border-radius:8px;font:600 11px var(--mono)}
  .pie{margin-top:auto;border-top:1px solid var(--line);padding-top:8px}.cuenta-usuario{padding:8px 10px;display:grid;gap:4px;font-size:12px;color:var(--tx-2);overflow-wrap:anywhere}.cuenta-usuario button{text-align:left;color:var(--ac);font-weight:600}.sb-fondo{display:none}
  .pie kbd{margin-left:auto;font:11px var(--mono)}.buscador-fondo{position:fixed;inset:0;z-index:50;background:#0b241478;display:grid;place-items:start center;padding:14vh 16px}.buscador{width:min(520px,100%);max-height:70vh;overflow:auto;background:var(--isla);border-radius:18px;padding:16px;box-shadow:var(--sombra);display:grid;gap:6px}.buscador input{width:100%;padding:12px;background:var(--bloque);border:1px solid var(--line-2);border-radius:9px;color:var(--tx);font:inherit}.buscador button{padding:10px;text-align:left;border-radius:9px}.buscador button:hover{background:var(--hover)}.buscador p{padding:10px;color:var(--tx-2)}
  .buscador-cerrar-fondo{position:absolute;inset:0;width:100%;height:100%;cursor:default}.buscador{position:relative}
  @media(max-width:720px){.sb-wrap{transform:translateX(calc(-100% - 24px));transition:transform .28s var(--e-out)}.sb-wrap.menu-abierto{transform:none}.sb-fondo{display:block;position:fixed;inset:0;z-index:19;background:#0b24146b}}
  @media(prefers-reduced-motion:reduce){.sb-wrap{transition:none}}
</style>
