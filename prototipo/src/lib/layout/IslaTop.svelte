<script lang="ts">
  import { nav, proyectos, tareasUI, tareasVisibles, marcarVista, recordarPestana, irTarea, alternarMenuMovil, irProyecto } from '$lib/estado';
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
<div class="isla-top isla" aria-label="Estado global y ubicación">
  <button type="button" class="btn-menu" aria-label={nav.menuMovil ? 'Cerrar menú' : 'Abrir menú'} aria-expanded={nav.menuMovil} onclick={alternarMenuMovil}><Icono nombre={nav.menuMovil ? 'cerrar' : 'menu'} /></button>
  <div class="miga">{#if tarea}<button onclick={() => irProyecto(tarea.proyecto.id)}>{tarea.proyecto.nombre}</button><span aria-hidden="true">›</span><strong>{tarea.titulo}</strong>{:else}<strong>{proyecto?.nombre ?? 'Proyectos'}</strong>{/if}</div>
  <div class="global" role="status"><span><i class="vivo"></i>{trabajando} trabajando</span><span><i class="atencion"></i>{necesitan} te necesitan</span></div>
  <button type="button" class="buscar" aria-label="Buscar tareas" title="Buscar tareas" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /></button>
  <div class="avisos"><button type="button" aria-label={`Notificaciones: ${conteo} sin leer`} aria-expanded={avisosAbiertos} onclick={() => avisosAbiertos = !avisosAbiertos}><Icono nombre="campana" />{#if conteo}<b>{conteo}</b>{/if}</button>
    {#if avisosAbiertos}<div class="lista-avisos" role="group" aria-label="Tareas sin leer"><h2>Sin leer</h2>{#each noLeidas as t (t.id)}<button onclick={() => abrir(t)}><strong>{t.titulo}</strong><small>{t.proyecto.nombre} · {t.estado}</small></button>{:else}<p>Ya viste todas las tareas.</p>{/each}</div>{/if}
  </div>
</div>
<style>
  .isla-top{position:fixed;top:10px;right:10px;z-index:15;display:flex;align-items:center;gap:14px;padding:6px 12px;border-radius:13px;max-width:calc(100vw - 290px);font-size:12px}.miga{display:flex;align-items:center;gap:7px;min-width:0;overflow:hidden;white-space:nowrap}.miga button{color:var(--tx-2);text-decoration:underline;text-underline-offset:3px}.miga strong{overflow:hidden;text-overflow:ellipsis}.global{display:flex;gap:12px;white-space:nowrap;color:var(--tx-2);margin-left:auto}.global span{display:flex;align-items:center;gap:5px}.global i{width:7px;height:7px;border-radius:50%;background:var(--lima)}.global i.atencion{background:var(--ambar)}.buscar,.avisos>button{width:34px;height:34px;display:grid;place-items:center;border-radius:9px}.buscar:hover,.avisos>button:hover{background:var(--hover)}.buscar :global(.ic){width:17px;height:17px}.avisos{position:relative}.avisos>button{position:relative}.avisos :global(.ic){width:17px;height:17px}.avisos b{position:absolute;top:-3px;right:-5px;min-width:17px;padding:2px 4px;border-radius:9px;background:var(--ambar);color:#fff;font:700 10px var(--sans)}.lista-avisos{position:absolute;right:0;top:42px;width:min(320px,calc(100vw - 28px));max-height:60vh;overflow:auto;padding:10px;background:var(--isla);border:1px solid var(--line);border-radius:13px;box-shadow:var(--sombra)}h2{margin:2px 8px 7px;font-size:14px}.lista-avisos button{display:grid;gap:3px;width:100%;padding:9px;border-radius:8px;text-align:left;font-size:12px}.lista-avisos button:hover{background:var(--hover)}.lista-avisos small,.lista-avisos p{color:var(--tx-2)}.btn-menu{display:none}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@media(max-width:900px){.global{display:none}}@media(max-width:720px){.isla-top{left:10px;right:10px;max-width:none}.btn-menu{display:grid;width:36px;height:36px;place-items:center;flex:none}}
  @media(max-width:900px){.global{display:flex;font-size:10px;gap:6px}.isla-top{gap:6px}}
  @media(max-width:600px){.isla-top{flex-wrap:wrap}.miga{flex:1}.global{order:5;width:100%;justify-content:flex-end;margin-left:0}}
</style>
