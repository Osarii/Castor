<script lang="ts">
  import { ir, irSeccion, nav, tareasVisibles } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  const movil = new MediaQuery('(max-width: 720px)');
  const arbolAbierto = $derived(movil.current ? nav.menuMovil : nav.arbolVisible);
  const necesitan = $derived(tareasVisibles().filter((t) => t.estado === 'necesita').length);
</script>
<nav class="riel" aria-label="Secciones" data-recorrido="riel">
  <button class="plegar-proyectos" aria-label={arbolAbierto ? 'Minimizar proyectos' : 'Expandir proyectos'} aria-expanded={arbolAbierto} onclick={() => { if (movil.current) nav.menuMovil = !nav.menuMovil; else nav.arbolVisible = !nav.arbolVisible; }}><Icono nombre={arbolAbierto ? 'atras' : 'sig'} /></button>
  <a class="logo" href="#contenido" aria-label="Castor">C</a>
  <div class="accesos">
  <button class:on={nav.seccion === 'proyectos' || nav.seccion === 'hoy'} aria-label={necesitan ? `Trabajo, ${necesitan} te necesitan` : 'Trabajo'} title="Trabajo" onclick={() => irSeccion('proyectos')}><Icono nombre="maletin" />{#if necesitan}<small>{necesitan}</small>{/if}</button>
  <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reuniones'} aria-label="Reuniones" title="Reuniones" onclick={() => ir('reuniones')}><Icono nombre="video" /></button>
  <button class:on={nav.seccion === 'entradas' && nav.entrada === 'reportes'} aria-label="Reportes" title="Reportes" onclick={() => ir('escucha')}><Icono nombre="chat" /></button>
  <button class:on={nav.seccion === 'biblioteca'} aria-label="Biblioteca" title="Biblioteca" onclick={() => irSeccion('biblioteca')}><Icono nombre="libro" /></button>
  <button class:on={nav.seccion === 'ajustes'} aria-label="Ajustes de agentes" title="Ajustes de agentes" onclick={() => irSeccion('ajustes')}><Icono nombre="usuario" /></button>
  </div>
</nav>
<style>
  .accesos{display:flex;flex-direction:column;align-items:center;gap:4px;margin-top:auto}
  .riel{display:flex;flex-direction:column;align-items:center;gap:4px;padding:9px 0;background:var(--riel);backdrop-filter:var(--blur) saturate(150%);-webkit-backdrop-filter:var(--blur) saturate(150%);border-right:1px solid var(--linea);min-height:0}.riel button,.logo{position:relative;width:36px;height:36px;display:grid;place-items:center;border-radius:var(--r-panel);color:var(--txt2);cursor:pointer}.riel button{transition:background-color .15s,color .15s,transform .15s var(--e-out)}.riel button:hover{background:var(--hover);color:var(--txt)}.riel button:active{transform:scale(.94)}.riel button.on{background:var(--hover);color:var(--txt);box-shadow:0 0 0 1px var(--linea2) inset}.logo{background:linear-gradient(135deg,#8BC34A,#1E6B43);box-shadow:0 1px 0 rgba(255,255,255,.2) inset;color:#10251c;font-weight:800;margin-bottom:7px}.riel small{position:absolute;right:2px;top:2px;min-width:14px;height:14px;border-radius:7px;background:var(--atn);color:#1a1205;padding:0 3px;font:700 9.5px/14px var(--sans);text-align:center;box-shadow:0 0 0 2px var(--bg);animation:aparecer .3s var(--e-resorte) both}
</style>
