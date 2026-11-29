<script lang="ts">
  import { buscarEnNavegador } from './estadoInternet.svelte';
  import { escritorio, cerrarPanel, cerrarTrabajo } from './escritorio.svelte';
  import NombreMarca from '$lib/ui/NombreMarca.svelte';
  import { nav, proyectos, tareasUI, tareasVisibles, retroceder, avanzar, historial, alternarMenuMovil, irTarea, irProyecto, cerrarPestanaTarea } from '$lib/estado';
  import { tema, cambiarTema } from '$lib/estado/tema.svelte';
  import Logo from '$lib/ui/Logo.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { abrirPestanaTarea } from '$lib/estado';
  const tareas = $derived(tareasVisibles());
  const abiertas = $derived(tareasUI.abiertas.map((id) => tareas.find((t) => t.id === id)).filter((t): t is (typeof tareas)[number] => !!t));
  const proyecto = $derived(proyectos.lista.find((p) => p.id === nav.proyecto));
  const rama = $derived(proyecto ? gitProyecto[proyecto.id]?.rama : undefined);
  const movil = new MediaQuery('(max-width: 720px)');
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
  <div class="capsula identidad">
    <a class="marca-app" href="#contenido" aria-label="Quimera"><Logo /><strong><NombreMarca /></strong></a>
    <button data-proyectos class="ib" title="Proyectos y filtros" aria-label="Mostrar u ocultar proyectos" aria-expanded={movil.current ? nav.menuMovil : nav.arbolVisible} onclick={alternarArbol}><Icono nombre="menu" /></button>
    <button class="ib historial" title="Atrás" aria-label="Atrás" disabled={!historial.atras} onclick={retroceder}><Icono nombre="atras" /></button>
    <button class="ib historial" title="Adelante" aria-label="Adelante" disabled={!historial.adelante} onclick={avanzar}><Icono nombre="sig" /></button>
    <Icono nombre="sig" /><span class="miga" title={miga}>{miga}</span>
    {#if rama || proyecto?.base_commit}<Icono nombre="sig" /><span class="base" title={rama ? `Rama: ${rama}. Última lectura al abrir el proyecto.` : `Referencia base: ${proyecto?.base_commit}`}><Icono nombre="nodo" /><span>{rama || `Base: ${proyecto?.base_commit}`}</span></span>{/if}
  </div>
  <div class="capsula acciones">
    <button class="ib" aria-label="Buscar en navegador" title="Buscar en navegador" onclick={() => buscarEnNavegador()}><Icono nombre="globo" /></button>
    <button data-recorrido="buscar" class="buscar" aria-label="Buscar o ejecutar" title="Buscar o ejecutar · ⌘K / Ctrl+K" onclick={() => tareasUI.buscarAbierto = true}><Icono nombre="buscar" /><span>Buscar</span><kbd>⌘K</kbd></button>
    <button class="ib" title={tema.actual === 'dark' ? 'Activar modo claro' : 'Activar modo oscuro'} aria-label={tema.actual === 'dark' ? 'Activar modo claro' : 'Activar modo oscuro'} onclick={(e) => cambiarTema(e.currentTarget)}><Icono nombre={tema.actual === 'dark' ? 'sol' : 'luna'} /></button>
  </div>
  {#if abiertas.length || escritorio.paneles.some(p => p.id === 'navegador')}
    <nav class="pestanas" aria-label="Tareas abiertas" data-recorrido="pestanas">
      {#if escritorio.paneles.some(p => p.id === 'navegador')}<div class="pestana" class:activa={escritorio.activa === 'navegador'}><button class="abrir" aria-label="Mostrar pestaña Navegador" onclick={() => buscarEnNavegador()}><Icono nombre="globo" /><span>Navegador</span></button><button class="cerrar" aria-label="Cerrar pestaña Navegador" onclick={() => cerrarPanel('navegador')}><Icono nombre="cerrar" /></button></div>{/if}
      {#each abiertas as t (t.id)}<div class:activa={nav.tarea === t.id} class="pestana"><button class="abrir" title={t.titulo} aria-label={`Mostrar ${t.titulo}`} aria-current={nav.tarea === t.id ? 'page' : undefined} onclick={() => irTarea(t.proyecto.id, t.id, 'chat')}><IconoEstado estado={t.estado} /><span>{t.titulo}</span></button><button class="cerrar" aria-label={`Cerrar ${t.titulo}`} onclick={() => cerrar(t.id)}><Icono nombre="cerrar" /></button></div>{/each}
    </nav>
  {/if}
</div>
<style>
  .titulo{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;min-width:0;max-height:30dvh;overflow:auto;scrollbar-width:thin;color:var(--txt)}
  .capsula{display:flex;align-items:center;gap:6px;min-height:3.25rem;padding:5px 10px;border:1px solid var(--linea2);border-radius:var(--r-capsula);background:var(--glass-reflejo,none),var(--barra-cristal);box-shadow:var(--sombra-tarjeta)}
  .identidad{min-width:0;max-width:100%;flex-wrap:wrap;row-gap:8px}.acciones{flex:none;margin-left:auto}
  .marca-app{display:flex;align-items:center;gap:8px;color:inherit;text-decoration:none;padding:0 6px;flex:none}.marca-app :global(.logo){width:1.6rem;height:1.6rem}.marca-app strong{font-size:1rem;font-weight:650;letter-spacing:-.025em}
  .ib,.buscar{display:flex;align-items:center;justify-content:center;gap:8px;min-width:2.25rem;min-height:2.25rem;border-radius:var(--r-control);color:var(--txt2);flex:none}.buscar{padding:4px 8px;font-size:var(--f-sec)}
  button:hover:not(:disabled){background:var(--hover);color:var(--txt)}button:disabled{opacity:.35}button:focus-visible,a:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  .miga{min-width:0;overflow-wrap:anywhere;font-size:var(--f-base);font-weight:650}.base{display:flex;align-items:center;gap:6px;min-width:0;max-width:100%;padding:6px 10px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:var(--f-sec) var(--mono)}.base span{overflow-wrap:anywhere;min-width:0}.identidad :global(> .ic){flex:none;color:var(--txt3);width:12px}
  .pestanas{display:flex;gap:6px;flex-basis:100%;min-width:0;overflow-x:auto;scrollbar-width:thin;padding:1px 2px 4px}
  .pestana{display:flex;align-items:center;flex:none;max-width:18rem;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--barra-cristal);color:var(--txt2);font-size:var(--f-sec)}.pestana.activa{border-color:var(--focus-line);color:var(--txt);background:var(--panel)}
  .abrir{display:flex;align-items:center;gap:6px;min-width:0;min-height:2.25rem;padding:4px 8px}.abrir :global(svg){flex:none}.abrir span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.cerrar{display:grid;place-items:center;min-width:2.25rem;min-height:2.25rem;border-radius:var(--r-control)}.cerrar :global(.ic){width:12px;height:12px}
  @media(max-width:1050px){.buscar kbd{display:none}.identidad{flex:1;flex-basis:60%}.acciones{margin-left:0}}
  @media(max-width:720px){.identidad{max-width:100%;flex:1}.acciones{padding:3px 5px}.marca-app strong,.buscar span{display:none}.capsula{min-height:2.75rem;padding-inline:5px}.historial{min-width:1.75rem}.miga{max-width:100%}}
  @media(max-width:420px){.titulo{gap:6px}.identidad{flex-basis:100%}.acciones{margin-left:0}.miga{max-width:none}}
</style>
