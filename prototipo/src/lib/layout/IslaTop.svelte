<script lang="ts">
  import { nav, proyectos, tareasUI, tareasVisibles, marcarVista, recordarPestana, irTarea, alternarMenuMovil, irProyecto, tema, cambiarTema } from '$lib/estado';
  import { contarNoLeidas } from '$lib/estado/tareasModelo';
  import Icono from '$lib/ui/Icono.svelte';
  let avisosAbiertos = $state(false);
  const tareas = $derived(tareasVisibles());
  const noLeidas = $derived(tareas.filter((t) => tareasUI.vistas[t.id] !== t.firma));
  const conteo = $derived(contarNoLeidas(tareas, tareasUI.vistas));
  const trabajando = $derived(tareas.filter((t) => t.estado === 'trabajando').length);
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);
  const proyecto = $derived(proyectos.lista.find((p) => p.id === nav.proyecto));
  const tarea = $derived(tareas.find((t) => t.id === nav.tarea));
  function abrir(t: (typeof tareas)[number]) { irTarea(t.proyecto.id, t.id, 'fases'); recordarPestana(t.id, 'fases'); marcarVista(t.id); avisosAbiertos = false; }
</script>
<div class="topbar app-topbar" aria-label="Estado global y ubicación">
  <button type="button" class="btn-menu" aria-label={nav.menuMovil ? 'Cerrar menú' : 'Abrir menú'} aria-expanded={nav.menuMovil} onclick={alternarMenuMovil}><Icono nombre={nav.menuMovil ? 'cerrar' : 'menu'} /></button>
  <div class="miga">{#if tarea}<button onclick={() => irProyecto(tarea.proyecto.id)}>{tarea.proyecto.nombre}</button><span aria-hidden="true">›</span><strong>{tarea.titulo}</strong>{:else}<strong>{proyecto?.nombre ?? 'Proyectos'}</strong>{/if}</div>
  <div class="global" role="status"><span><i class="vivo"></i><b>{trabajando}</b> trabajando</span><span><i class="atencion"></i><b>{necesitan}</b> te necesitan</span></div>
  <button type="button" class="buscar" aria-label="Buscar tareas" title="Buscar tareas · ⌘J" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /><span>Buscar</span><kbd>⌘J</kbd></button>
  <button type="button" class="tema" aria-label={tema.actual === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'} onclick={(e) => cambiarTema(e.currentTarget as HTMLElement)}><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} /><span>{tema.actual === 'dark' ? 'Claro' : 'Oscuro'}</span></button>
  <div class="avisos"><button type="button" aria-label={`Notificaciones: ${conteo} sin leer`} aria-expanded={avisosAbiertos} onclick={() => avisosAbiertos = !avisosAbiertos}><Icono nombre="campana" /><span>Avisos</span>{#if conteo}<b>{conteo}</b>{/if}</button>
    {#if avisosAbiertos}<div class="lista-avisos" role="group" aria-label="Tareas sin leer"><h2>Sin leer</h2>{#each noLeidas as t (t.id)}<button onclick={() => abrir(t)}><strong>{t.titulo}</strong><small>{t.proyecto.nombre} · {t.estado}</small></button>{:else}<p>Ya viste todas las tareas.</p>{/each}</div>{/if}
  </div>
</div>
<style>
  .topbar{grid-column:2;position:relative;min-width:0;display:flex;align-items:center;gap:16px;padding:0 24px;background:var(--superficie);border-bottom:1px solid var(--borde)}.miga{display:flex;align-items:center;gap:9px;min-width:100px;flex:1;overflow:hidden;white-space:nowrap}.miga button{color:var(--texto-secundario);text-decoration:underline;text-underline-offset:3px}.miga strong{overflow:hidden;text-overflow:ellipsis;font-size:15px}.global{display:flex;gap:14px;white-space:nowrap;color:var(--texto-secundario);font-size:13px}.global span{display:flex;align-items:center;gap:6px}.global b{font-variant-numeric:tabular-nums;color:var(--texto)}.global i{width:8px;height:8px;border-radius:50%;background:var(--exito)}.global i.atencion{background:var(--atencion)}.buscar,.tema,.avisos>button{min-height:38px;display:flex;align-items:center;justify-content:center;gap:7px;padding:0 9px;border-radius:7px;color:var(--texto-secundario);white-space:nowrap}.buscar:hover,.tema:hover,.avisos>button:hover{background:var(--superficie-hover);color:var(--texto)}.buscar :global(.ic),.tema :global(.ic),.avisos :global(.ic){width:17px;height:17px}.buscar kbd{font:11px var(--mono);color:var(--texto-terciario)}.avisos{position:relative}.avisos>button{position:relative}.avisos b{position:absolute;top:-4px;right:-4px;min-width:18px;padding:1px 4px;border-radius:9px;background:var(--atencion);color:#fff;font:700 11px var(--sans)}.lista-avisos{position:absolute;right:0;top:46px;width:min(360px,calc(100vw - 28px));max-height:60vh;overflow:auto;padding:12px;background:var(--superficie);border:1px solid var(--borde);border-radius:10px;box-shadow:var(--sombra-panel);z-index:20}.lista-avisos h2{margin:2px 8px 7px;font-size:15px}.lista-avisos button{display:grid;gap:3px;width:100%;min-height:48px;padding:9px;border-radius:7px;text-align:left;font-size:13px}.lista-avisos button:hover{background:var(--superficie-hover)}.lista-avisos small,.lista-avisos p{color:var(--texto-secundario)}.btn-menu{display:none}
  @media(max-width:1100px){.topbar{gap:9px;padding:0 16px}.global{gap:8px;font-size:12px}.buscar span,.tema span{display:none}.buscar kbd{display:none}}
  @media(max-width:900px){.topbar{grid-column:1;position:fixed;top:0;left:0;right:0;z-index:15;height:58px;padding:0 14px}.btn-menu{display:grid;width:38px;height:38px;place-items:center;flex:none}.global{margin-left:auto}}
  @media(max-width:720px){.topbar{gap:5px;padding:0 8px}.miga{min-width:0}.global{display:none}.buscar,.tema,.avisos>button{width:38px;padding:0}.buscar span,.tema span{display:none}}
</style>
