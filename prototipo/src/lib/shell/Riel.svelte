<script lang="ts">
  import { ir, irSeccion, nav, tareasVisibles } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  const necesitan = $derived(tareasVisibles().filter((t) => t.estado === 'necesita').length);
</script>
<nav class="riel" aria-label="Secciones">
  <a class="logo" href="#contenido" aria-label="Castor">C</a>
  <button class:on={nav.seccion === 'proyectos'} aria-label="Proyectos" title="Proyectos" onclick={() => irSeccion('proyectos')}><Icono nombre="maletin" /></button>
  <button class:on={nav.seccion === 'entradas'} aria-label={`Te necesitan: ${necesitan}`} title="Te necesitan" onclick={() => ir('reuniones')}><Icono nombre="campana" />{#if necesitan}<small>{necesitan}</small>{/if}</button>
  <button aria-label="Reuniones" title="Reuniones" onclick={() => ir('reuniones')}><Icono nombre="cal" /></button>
  <button aria-label="Reportes" title="Reportes" onclick={() => ir('escucha')}><Icono nombre="chat" /></button>
  <button class:on={nav.seccion === 'biblioteca'} aria-label="Biblioteca" title="Biblioteca" onclick={() => irSeccion('biblioteca')}><Icono nombre="libro" /></button>
  <span class="sp"></span><button aria-label="Uso" title="Uso"><Icono nombre="onda" /></button><button aria-label="Ajustes" title="Ajustes"><Icono nombre="ajustar" /></button>
</nav>
<style>
  .riel{display:flex;flex-direction:column;align-items:center;gap:4px;padding:9px 0;background:var(--riel);border-right:1px solid var(--linea);min-height:0}.riel button,.logo{position:relative;width:38px;height:38px;display:grid;place-items:center;border-radius:10px;color:var(--txt2);cursor:pointer}.riel button:hover,.riel button.on{background:var(--sel);color:var(--txt)}.riel button.on:before{content:'';position:absolute;left:-7px;width:3px;height:20px;border-radius:2px;background:var(--pri)}.logo{background:linear-gradient(135deg,#8BC34A,#1E6B43);color:#10251c;font-weight:800;margin-bottom:7px}.riel small{position:absolute;right:0;top:0;border-radius:10px;background:var(--atn);color:#111;padding:0 4px;font:10px var(--mono)}.sp{flex:1}
</style>
