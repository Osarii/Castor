<script lang="ts">
  import { nav, proyectos, alternarMenuMovil, irSeccion } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  const nombre = $derived(proyectos.lista.find((p) => p.id === nav.proyecto)?.nombre);
  const titulo = $derived(nav.seccion === 'hoy' ? 'Hoy' : nav.seccion === 'biblioteca' ? 'Biblioteca' : nav.seccion === 'entradas' ? nav.entrada === 'reportes' ? 'Reportes' : 'Reuniones' : 'Proyectos');
</script>
<div class="isla-top isla" aria-label="Ubicación actual">
  <button type="button" class="btn-ic btn-menu" aria-label={nav.menuMovil ? 'Cerrar menú' : 'Abrir menú'} aria-expanded={nav.menuMovil} onclick={alternarMenuMovil}><Icono nombre={nav.menuMovil ? 'cerrar' : 'menu'} /></button>
  {#if nav.proyecto}
    <button class="miga-enlace" onclick={() => irSeccion('proyectos')}>Proyectos</button><span aria-hidden="true">›</span><span class="miga">{nombre ?? 'Proyecto'} › {nav.pestana === 'diseno' ? 'Diseño' : nav.pestana[0].toUpperCase() + nav.pestana.slice(1)}</span>
  {:else}<span class="miga">{titulo}</span>{/if}
</div>
<style>
  .isla-top{position:fixed;top:10px;right:10px;z-index:15;display:flex;align-items:center;gap:6px;padding:6px 12px;border-radius:13px;max-width:calc(100vw - 290px);font-size:13px}.miga{font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.miga-enlace{color:var(--tx-2);text-decoration:underline;text-underline-offset:3px}.btn-menu{display:none}@media(max-width:720px){.isla-top{left:10px;right:10px;max-width:none}.btn-menu{display:grid;width:36px;height:36px;flex:none}}
</style>
