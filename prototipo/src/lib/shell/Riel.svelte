<script lang="ts">
  import { mostrarPrincipal } from './escritorio.svelte';
  import { ir, irSeccion, nav, tareasVisibles } from '$lib/estado';
  import { apariencia, alternarMenuCompacto } from './apariencia.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  const movil = new MediaQuery('(max-width: 720px)');
  const arbolAbierto = $derived(movil.current ? nav.menuMovil : nav.arbolVisible);
  const necesitan = $derived(tareasVisibles().filter((t) => t.estado === 'necesita').length);
</script>
<nav class="riel" aria-label="Secciones" data-recorrido="riel">
  <span class="dock-title" aria-hidden="true">Vistas</span>
  <div class="accesos">
    <button class:on={nav.seccion === 'proyectos' || nav.seccion === 'hoy'} aria-label={necesitan ? `Trabajo, ${necesitan} te necesitan` : 'Trabajo'} aria-current={nav.seccion === 'proyectos' || nav.seccion === 'hoy' ? 'page' : undefined} title="Trabajo" onclick={() => { mostrarPrincipal(); irSeccion('proyectos'); }}><Icono nombre="maletin" /><span>Trabajo</span>{#if necesitan}<small>{necesitan}</small>{/if}</button>
    <button class="plegar-proyectos" aria-label={arbolAbierto ? 'Minimizar proyectos' : 'Expandir proyectos'} aria-expanded={arbolAbierto} title="Proyectos" onclick={() => { if (movil.current) nav.menuMovil = !nav.menuMovil; else nav.arbolVisible = !nav.arbolVisible; }}><Icono nombre={arbolAbierto ? 'atras' : 'sig'} /><span>Proyectos</span></button>
    <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reuniones'} aria-label="Reuniones" title="Reuniones" onclick={() => { mostrarPrincipal(); ir('reuniones'); }}><Icono nombre="video" /><span>Reuniones</span></button>
    <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reportes'} aria-label="Reportes" title="Reportes" onclick={() => { mostrarPrincipal(); ir('escucha'); }}><Icono nombre="chat" /><span>Reportes</span></button>
    <button class:on={nav.seccion === 'biblioteca'} aria-label="Biblioteca" title="Biblioteca" onclick={() => { mostrarPrincipal(); irSeccion('biblioteca'); }}><Icono nombre="libro" /><span>Biblioteca</span></button>
  </div>
  <div class="menu-footer">
    <button class:on={nav.seccion === 'ajustes'} aria-label="Ajustes" title="Accesibilidad y agentes" onclick={() => { mostrarPrincipal(); irSeccion('ajustes'); }}><Icono nombre="usuario" /><span>Ajustes</span></button>
    <button class="plegar-menu" aria-label={apariencia.menuCompacto ? 'Expandir menú' : 'Plegar menú'} title={apariencia.menuCompacto ? 'Expandir menú' : 'Plegar menú'} aria-expanded={!apariencia.menuCompacto} onclick={alternarMenuCompacto}><Icono nombre="panel" /><span>{apariencia.menuCompacto ? 'Expandir menú' : 'Plegar menú'}</span></button>
  </div>
</nav>
<style>
  .riel { display:flex; flex-direction:column; align-self:center; height:fit-content; max-height:100%; gap:10px; padding:11px 8px; background:var(--riel); border:1px solid var(--linea2); border-radius:16px; box-shadow:var(--sombra-ventana); min-height:0; color:var(--sidebar-texto); }
  .dock-title { padding:0 4px; font-size:.625rem; font-weight:650; color:var(--txt3); text-align:left; }
  .accesos { display:flex; flex-direction:column; gap:5px; flex:1; min-height:0; overflow:auto; }
  .riel button { position:relative; display:flex; align-items:center; gap:9px; width:100%; min-height:38px; padding:8px 10px; border:1px solid transparent; border-radius:9px; color:inherit; font-size: 0.8125rem; text-align:left; transition:background-color var(--t-rapido),color var(--t-rapido); }
  .riel button:hover { background:var(--hover); color:var(--txt); }
  .riel button.on { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); border-color:var(--linea2); font-weight:650; }
  .riel button.on::before { content:''; position:absolute; left:3px; top:9px; bottom:9px; width:2px; border-radius:2px; background:var(--focus-line); }
  .riel :global(.ic) { width:16px; height:16px; }
  .riel small { margin-left:auto; min-width:16px; height:16px; border-radius:8px; padding:0 4px; color:var(--sidebar-aviso-texto); background:var(--sidebar-aviso); font: 600 0.625rem/1rem var(--sans); text-align:center; }
  .menu-footer { display:grid; gap:4px; border-top:1px solid var(--linea); padding-top:7px; flex:none; }
  .plegar-menu { font-size: 0.75rem !important; color:var(--txt2) !important; }
  :global(.menu-compacto) .riel { padding-inline:6px; }
  :global(.menu-compacto) .riel button { justify-content:center; padding-inline:0; }
  :global(.menu-compacto) .riel button > span { display:none; }
  :global(.menu-compacto) .riel small { position:absolute; top:0; right:0; }
  @media(max-width:720px) {
    .dock-title { display:none; }
    .riel { height:100%; align-self:stretch; flex-direction:row; align-items:center; gap:2px; padding:3px 5px; border:1px solid var(--linea2); border-radius:14px; }
    .accesos { display:grid; grid-template-columns:repeat(5,minmax(0,1fr)); gap:2px; overflow:visible; }
    .menu-footer { display:flex; border:0; padding:0; }
    .riel button { flex-direction:column; justify-content:center; gap:3px; min-width:0; min-height:max(46px, calc(46px * var(--escala-texto, 1))); height:auto; padding:3px; font-size: 0.5625rem; }
    .riel button > span { max-width:100%; overflow-wrap:anywhere; line-height:1.1; }
    .menu-footer .plegar-menu { display:none; }
    :global(.menu-compacto) .riel button > span { display:inline; }
    .riel small { position:absolute; top:0; right:0; }
    .riel button.on::before { left:25%; right:25%; top:auto; bottom:2px; width:auto; height:2px; }
  }
</style>
