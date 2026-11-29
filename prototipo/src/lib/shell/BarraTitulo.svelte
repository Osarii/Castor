<script lang="ts">
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { escritorio, cerrarPanel, cerrarTrabajo } from './escritorio.svelte';
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import { nav, proyectos, tareasUI, tareasVisibles, retroceder, avanzar, historial, alternarMenuMovil, irTarea, irProyecto, cerrarPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import { abrirPestanaTarea } from '$lib/estado';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import UsoIa from './UsoIa.svelte';
  import { panda } from '$lib/modulos/asistente/preferencias.svelte';
  const tareas = $derived(tareasVisibles());
  const abiertas = $derived(tareasUI.abiertas.map((id) => tareas.find((t) => t.id === id)).filter((t): t is (typeof tareas)[number] => !!t));
  const necesitan = $derived(tareas.filter((t) => t.estado === 'necesita').length);
  function irANecesita() {
    const t = siguienteQueNecesita(tareas, nav.tarea) ?? tareas.find((x) => x.estado === 'necesita');
    if (!t) return;
    abrirPestanaTarea(t.id); irTarea(t.proyecto.id, t.id, 'fases');
  }
  const proyecto = $derived(proyectos.lista.find((p) => p.id === nav.proyecto));
  const miga = $derived(proyecto?.nombre ?? (nav.seccion === 'entradas' ? (nav.entrada === 'reportes' ? 'Reportes' : 'Reuniones') : nav.seccion === 'biblioteca' ? 'Biblioteca' : nav.seccion === 'ajustes' ? 'Ajustes' : 'Trabajo'));
  function alternarArbol() { if (window.matchMedia('(max-width: 720px)').matches) alternarMenuMovil(); else nav.arbolVisible = !nav.arbolVisible; }
  function cerrar(id: string) {
    const siguiente = cerrarPestanaTarea(id);
    const ventana = escritorio.trabajos.find(v => v.navegacion.nav.tarea === id && v.id !== 'principal');
    if (ventana) { cerrarTrabajo(ventana.id); return; }
    if (nav.tarea !== id) return;
    const tarea = tareas.find((t) => t.id === siguiente);
    if (tarea) irTarea(tarea.proyecto.id, tarea.id, 'chat');
    else if (nav.proyecto) irProyecto(nav.proyecto);
  }
</script>
<div class="titulo">
  <a class="marca-app" href="#contenido" aria-label="Quimera"><span><Logo /></span><strong><NombreMarca /></strong></a>
  <button class="ib menu" title="Mostrar u ocultar la barra lateral" aria-label={nav.menuMovil ? 'Cerrar navegación' : 'Mostrar u ocultar la barra lateral'} aria-expanded={nav.menuMovil || nav.arbolVisible} onclick={alternarArbol}><Icono nombre="menu" /></button>
  <button class="ib" title="Atrás" aria-label="Atrás" disabled={!historial.atras} onclick={retroceder}><Icono nombre="atras" /></button>
  <button class="ib" title="Adelante" aria-label="Adelante" disabled={!historial.adelante} onclick={avanzar}><Icono nombre="sig" /></button>
  <span class="miga" title={miga}>{miga}</span>
  <nav class="pestanas" aria-label="Tareas abiertas" data-recorrido="pestanas">{#if escritorio.paneles.some(p => p.id === 'navegador')}<div class="pestana" class:activa={escritorio.activa === 'navegador' && !escritorio.paneles.find(p => p.id === 'navegador')?.minimizada}><button class="abrir" title="Navegador" aria-label="Mostrar pestaña Navegador" onclick={() => buscarEnNavegador()}><Icono nombre="globo" /><span>Navegador</span></button><button class="cerrar" aria-label="Cerrar pestaña Navegador" onclick={() => cerrarPanel('navegador')}>×</button></div>{/if}{#each abiertas as t (t.id)}<div class:activa={nav.tarea === t.id} class="pestana"><button class="abrir" title={t.titulo} aria-label={`Mostrar ${t.titulo}`} aria-current={nav.tarea === t.id ? 'page' : undefined} onclick={() => irTarea(t.proyecto.id, t.id, 'chat')}><IconoEstado estado={t.estado} /><span>{t.titulo}</span></button><button class="cerrar" aria-label={`Cerrar ${t.titulo}`} onclick={() => cerrar(t.id)}>×</button></div>{/each}</nav><span class="uso-ia"><UsoIa /></span>
  <button class="buscar-internet" aria-label="Buscar en navegador" title="Buscar en navegador" onclick={() => buscarEnNavegador()}><Icono nombre="globo" /><span>Navegador</span></button>
  <button data-recorrido="buscar" class="buscar" aria-label="Buscar o ejecutar" title="Buscar o ejecutar · ⌘K" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /><span>Buscar o ejecutar…</span><kbd>⌘K</kbd></button>
  {#if necesitan}<button type="button" class="necesitan" data-recorrido="necesitan" aria-label={`${necesitan} tareas te necesitan. Ir a la siguiente`} title={`${necesitan} tareas te necesitan. Ir a la siguiente`} onclick={irANecesita}><Icono nombre="campana" /><span>{necesitan} te necesitan</span></button>{/if}
  {#if panda.disponible && (panda.oculto || panda.sinEspacio)}<button data-panda-acceso class="tema-control" title="Abrir asistente · Ctrl/⌘ + Alt + P" aria-label="Abrir asistente" aria-expanded={panda.abierto} aria-keyshortcuts="Control+Alt+P Meta+Alt+P" onclick={() => window.dispatchEvent(new Event('quimera:asistente'))}><Icono nombre="usuario" /></button>{/if}
  <button data-panda-tema class="tema-control" title={tema.actual === 'dark' ? 'Activar modo claro' : 'Activar modo oscuro'} aria-label={tema.actual === 'dark' ? 'Activar modo claro' : 'Activar modo oscuro'} onclick={(e) => cambiarTema(e.currentTarget)}><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} /></button>
  <span class="version" aria-label="Versión 0.1.0">v0.1.0</span>
</div>
<style>
.titulo{min-height:48px;min-width:0;display:flex;align-items:center;gap:8px;padding:0 14px;border:1px solid var(--linea2);border-radius:18px;background:color-mix(in srgb,var(--riel) 90%,var(--escritorio));}
.ib{display:grid;place-items:center;width:36px;height:36px;flex:none;border-radius:var(--r-control);color:var(--txt2)}.ib:hover:not(:disabled),.buscar:hover{background:var(--hover);color:var(--txt)}.ib:disabled{opacity:.35}.menu{display:none}
.miga{background:var(--panel-2);border:1px solid var(--linea);border-radius:7px;min-height:26px;display:flex;align-items:center;min-width:60px;max-width:160px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--txt);font-weight:600;padding:0 4px}
.pestanas{display:flex;align-items:center;gap:4px;min-width:0;flex:1;overflow-x:auto;padding:4px 2px 10px;scrollbar-width:thin}.pestana{display:flex;align-items:center;min-width:74px;flex:1 0 74px;max-width:200px;min-height:36px;border:1px solid transparent;border-radius:var(--r-control);color:var(--txt2);font-size:var(--f-sec)}.pestana:hover{background:var(--hover)}.pestana{transition:background-color .15s,color .15s}.pestana.activa{background:var(--panel);border-color:var(--linea2);color:var(--txt);box-shadow:var(--sombra-tarjeta)}.abrir{flex:1;display:flex;align-items:center;gap:6px;min-width:36px;min-height:36px;padding:5px 4px 5px 8px}.abrir :global(svg){flex:none}.abrir span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.cerrar{flex:none;min-width:36px;min-height:36px;display:grid;place-items:center;font-size:1rem;line-height:1;color:var(--txt2);opacity:0}.pestana:hover .cerrar,.pestana.activa .cerrar,.cerrar:focus-visible{opacity:1}.cerrar:hover{color:var(--txt)}@media(hover:none){.cerrar{opacity:1}}
.uso-ia{display:flex;flex:none;margin:auto;border-radius:999px}
.buscar-internet{min-width:36px;min-height:36px;display:flex;align-items:center;gap:6px;flex:none;padding:6px 8px;border:1px solid var(--linea2);border-radius:7px;font-size:.6875rem;color:var(--txt2)}
.buscar{min-height:36px;display:flex;align-items:center;gap:8px;width:min(240px,26%);flex:none;padding:0 8px;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--campo);color:var(--txt3);font-size: 0.75rem;white-space:nowrap}.buscar kbd{margin-left:auto;border:1px solid var(--linea2);border-radius:5px;padding:1px 5px}.necesitan{min-width:36px;justify-content:center;cursor:pointer;flex:none;box-shadow:0 0 0 1px color-mix(in srgb,var(--atn) 35%,transparent) inset;display:flex;align-items:center;gap:6px;min-height:36px;padding:3px 8px;border-radius:var(--r-control);font-size: var(--f-sec);font-weight:600;background:var(--atnf);color:var(--atn);white-space:nowrap}
.marca-app{display:flex;align-items:center;gap:10px;margin-right:10px;flex:none;color:var(--txt);text-decoration:none}.marca-app>span{width:25px;height:25px;display:block}.marca-app strong{font-size: 1.125rem;font-weight:650;letter-spacing:-.04em}.tema-control{height:36px;width:36px;display:grid;place-items:center;border:1px solid var(--linea2);border-radius:9px;color:var(--txt2);flex:none}.tema-control:hover{background:var(--hover)}
.version{font:0.625rem var(--mono);color:var(--txt3);white-space:nowrap}
.buscar-internet:hover{background:var(--hover)}
@container barra-titulo (max-width:118.75rem){.buscar-internet span,.buscar span,.buscar kbd{display:none}.buscar{width:36px;justify-content:center;padding:0}.pestana .abrir span{display:none}.pestana .abrir{justify-content:center;padding:0}.miga{max-width:100px}.necesitan span{display:none}}
@container barra-titulo (max-width:87.5rem){.miga,.version{display:none}.marca-app strong{display:none}.marca-app{margin-right:0}.titulo{gap:4px;padding-inline:8px}}
@container barra-titulo (max-width:720px){.menu{display:grid}.titulo{flex-wrap:wrap;padding-block:4px}.pestanas{order:1;flex-basis:100%}.uso-ia{margin-left:auto}.tema-control{width:36px;height:36px}}
</style>
