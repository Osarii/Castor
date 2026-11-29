<script lang="ts">
  import { mostrarPrincipal, abrirPanel, escritorio } from './escritorio.svelte';
  import { ir, irSeccion, nav, tareasVisibles, proyectos } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  const movil = new MediaQuery('(max-width: 720px)');
  const arbolAbierto = $derived(movil.current ? nav.menuMovil : nav.arbolVisible);
  const necesitan = $derived(tareasVisibles().filter((t) => t.estado === 'necesita').length);
  const trabajando = $derived(tareasVisibles().filter((t) => t.estado === 'trabajando').length);
</script>
<nav class="riel" aria-label="Secciones" data-recorrido="riel">
  <span class="dock-title" aria-hidden="true">Vistas</span>
  <div class="accesos">
    <button class:on={escritorio.activa === 'tablero'} aria-label={trabajando ? `Tablero, ${trabajando} tareas en curso` : 'Tablero'} aria-current={escritorio.activa === 'tablero' ? 'page' : undefined} title="Tablero de fases" onclick={() => abrirPanel('tablero')}><span class="miniatura mosaico" aria-hidden="true"><i></i><i></i><i></i></span><span>Tablero</span>{#if trabajando}<small title="Tareas en curso">{trabajando}</small>{/if}</button>
    <button class:on={nav.seccion === 'proyectos' || nav.seccion === 'hoy'} aria-label={necesitan ? `Trabajo, ${necesitan} te necesitan` : 'Trabajo'} aria-current={nav.seccion === 'proyectos' || nav.seccion === 'hoy' ? 'page' : undefined} title="Trabajo" onclick={() => { mostrarPrincipal(); irSeccion('proyectos'); }}><span class="miniatura trabajo" aria-hidden="true"><i></i><i></i><i></i></span><span>Trabajo</span>{#if necesitan}<small>{necesitan}</small>{/if}</button>
    <button data-proyectos class="plegar-proyectos" class:on={arbolAbierto} aria-label={arbolAbierto ? 'Minimizar proyectos' : 'Expandir proyectos'} aria-expanded={arbolAbierto} title="Proyectos" onclick={() => { if (movil.current) nav.menuMovil = !nav.menuMovil; else nav.arbolVisible = !nav.arbolVisible; }}><Icono nombre="maletin" /><span>Proyectos</span>{#if proyectos.lista.length}<small>{proyectos.lista.length}</small>{/if}</button>
    <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reuniones'} aria-label="Reuniones" title="Reuniones" onclick={() => { mostrarPrincipal(); ir('reuniones'); }}><Icono nombre="video" /><span>Reuniones</span></button>
    <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reportes'} aria-label="Reportes" title="Reportes" onclick={() => { mostrarPrincipal(); ir('escucha'); }}><Icono nombre="chat" /><span>Reportes</span></button>
    <button class:on={nav.seccion === 'biblioteca'} aria-label="Biblioteca" title="Biblioteca" onclick={() => { mostrarPrincipal(); irSeccion('biblioteca'); }}><Icono nombre="libro" /><span>Biblioteca</span></button>
  </div>
  <div class="menu-footer">
    <button class:on={nav.seccion === 'ajustes'} aria-current={nav.seccion === 'ajustes' ? 'page' : undefined} aria-label="Ajustes de la aplicación" title="Ajustes · Cuenta, apariencia y agentes" onclick={() => { mostrarPrincipal(); irSeccion('ajustes'); }}><Icono nombre="ajustes" /><span>Ajustes</span></button>
  </div>
</nav>
<style>
  .riel { display:flex; flex-direction:column; align-self:center; height:fit-content; max-height:100%; gap:12px; padding:12px 7px; background:var(--riel); border:1px solid var(--linea2); border-radius:16px; box-shadow:var(--sombra-ventana); min-height:0; color:var(--sidebar-texto); }
  .dock-title { padding:0 4px; font-size:.6875rem; font-weight:650; color:var(--txt3); text-align:left; }
  .accesos { display:flex; flex-direction:column; gap:5px; flex:1; min-height:0; overflow:auto; }
  .riel button { position:relative; display:flex; align-items:center; gap:9px; width:100%; min-height:46px; padding:8px 10px; border:1px solid transparent; border-radius:9px; color:inherit; font-size: 0.8125rem; text-align:left; transition:background-color var(--t-rapido),color var(--t-rapido); }
  .riel button:hover { background:var(--hover); color:var(--txt); }
  .riel button.on { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); border-color:var(--focus-line); font-weight:650; }

  .riel :global(.ic) { width:21px; height:21px; }
  .riel small { margin-left:auto; min-width:21px; height:21px; border-radius:8px; padding:0 4px; color:var(--sidebar-aviso-texto); background:var(--sidebar-aviso); font: 600 0.625rem/1rem var(--sans); text-align:center; }
  .miniatura{display:grid!important;grid-template-columns:1fr 1fr;gap:3px;width:2rem;height:1.6rem;padding:3px;border:1px solid currentColor;border-radius:4px;flex:none;opacity:.9}.miniatura i{border-radius:1px;background:currentColor;opacity:.55}.miniatura i:first-child{grid-row:span 2}.miniatura.trabajo{grid-template-columns:1fr}.miniatura.trabajo i:first-child{grid-row:auto}.miniatura.trabajo i{width:100%;height:3px}
  .menu-footer { display:grid; gap:4px; border-top:1px solid var(--linea); padding-top:7px; flex:none; }
  :global(.menu-compacto) .riel { padding-inline:6px; }
  :global(.menu-compacto) .riel button { flex-direction:column; justify-content:center; gap:6px; padding:8px 2px; font-size:.6875rem; }
  :global(.menu-compacto) .riel button > span { display:block; max-width:100%; overflow-wrap:anywhere; text-align:center; line-height:1.2; }
  :global(.menu-compacto) .riel small { position:absolute; top:0; right:0; }
  @media(max-width:720px) {
    .dock-title { display:none; }
    .riel { height:100%; align-self:stretch; flex-direction:row; align-items:center; gap:2px; padding:3px 5px; border:1px solid var(--linea2); border-radius:14px; }
    .accesos { display:grid; grid-template-columns:repeat(6,minmax(0,1fr)); gap:2px; overflow:visible; }
    .menu-footer { display:flex; border:0; padding:0; }
    .riel button { flex-direction:column; justify-content:center; gap:3px; min-width:0; min-height:max(46px, calc(46px * var(--escala-texto, 1))); height:auto; padding:3px; font-size: 0.5625rem; }
    .riel button > span { max-width:100%; overflow-wrap:anywhere; line-height:1.1; }
    :global(.menu-compacto) .riel button > span { display:inline; }
    .riel small { position:absolute; top:0; right:0; }
    .riel button.on::before { left:25%; right:25%; top:auto; bottom:2px; width:auto; height:2px; }
  }
</style>
