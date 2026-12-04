<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { cubrirSalida } from '$lib/shell/movimiento';
  import { expandirDesde, pastilla } from '$lib/ui/animar';
  import { esNavegacionEnfocada, usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, tareasUI, tareasVisibles, marcarVista, recordarPestana } from '$lib/estado';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext, type Snippet } from 'svelte';
  import DisenoVentana from '$lib/shell/DisenoVentana.svelte';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
  let { controlProyectos }: { controlProyectos?: Snippet } = $props();
  let errorTerminal = $state('');
  async function terminal(e: Event) {
    try { await abrirTerminalHumana(e, { repo: contextoReal?.repo }); errorTerminal = ''; }
    catch (e) { errorTerminal = String(e); }
  }
  let fasesAbiertas = $state(false);
  const visible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  function medirPagina(pagina: HTMLElement) {
    let ancha = pagina.clientWidth >= 760;
    const medir = () => {
      const siguiente = pagina.clientWidth >= 760;
      if (ancha && !siguiente) fasesAbiertas = false;
      ancha = siguiente;
    };
    medir(); const observer = new ResizeObserver(medir); observer.observe(pagina);
    return { destroy: () => observer.disconnect() };
  }
  import TableroProyecto from './TableroProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let modalTarea = $state(false);
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
  import { hayCorridaDetenida } from '../persistente/corridaDetenida';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import { estadoTarea } from '$lib/estado/tareasModelo';
  import { gitProyecto } from '$lib/estado/gitProyecto.svelte';
  import { usarMarcoVentana } from '$lib/shell/marcoVentana';
  const marco = usarMarcoVentana();
  $effect(() => marco.unificar());
  const CLAVE_INSPECTOR = 'quimera:inspector-proyecto';
  let inspector = $state(typeof localStorage === 'undefined' || localStorage.getItem(CLAVE_INSPECTOR) !== '0');
  function alternarInspector() {
    inspector = !inspector;
    try { localStorage.setItem(CLAVE_INSPECTOR, inspector ? '1' : '0'); } catch { /* Sin almacenamiento: solo esta sesión. */ }
  }

  const proyecto = $derived(nav.proyecto ? buscarProyecto(nav.proyecto) : null);
  const contextoReal = $derived.by(() => { if (!proyecto) return null; const c = chats.contextos[proyecto.id]; return { repo: proyecto.repo || c?.repo || "", base_commit: proyecto.base_commit || c?.base_commit || "", archivos: c?.archivos_codigo ?? [], pruebas: c?.archivos_pruebas ?? [], test_command: c?.test_command || "" }; });
  const tarea = $derived(tareasUI.objetivos.find((o) => o.id === nav.tarea));
  const estadoEnMarco = $derived(nav.pestana !== 'fases' && tareasVisibles().some(t => t.id === nav.tarea));

  $effect(() => { if (visible() && nav.tarea && tarea) marcarVista(nav.tarea); });
  const etiquetas = { necesita: 'Te necesita', trabajando: 'Trabajando', hecha: 'Hecha', error: 'Error', dormida: 'En pausa' } as const;
  const nombres: Record<string, string> = { chat: 'Chat', fases: 'Fases', diff: 'Cambios', diseno: 'Diseño' };
  function cambiar(id: typeof nav.pestana) { irPestana(id); if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno'); }
  function teclas(e: KeyboardEvent) {
    if (!visible() || !esNavegacionEnfocada(nav) || e.defaultPrevented || !tarea || !(e.metaKey || e.ctrlKey) || e.shiftKey || e.altKey) return;
    const i = Number(e.key) - 1;
    if (i >= 0 && i < pestanasProyecto.length) { e.preventDefault(); cambiar(pestanasProyecto[i].id); }
  }
</script>

<svelte:window onkeydown={teclas} />

{#if proyecto}
  {@const estado = tarea ? estadoTarea(tarea) : null}
  <section class="proyecto-pagina vista-escritorio" use:medirPagina use:expandirDesde>
    <header class="barra-vista-app" use:marco.arrastrar>
      {@render controlProyectos?.()}
      {#if tarea}<button class="control-vista icono-vista" onclick={() => irProyecto(proyecto.id)} aria-label="Ver el tablero del proyecto" title={proyecto.nombre}><Icono nombre="atras" /></button>
      {:else}<button class="control-vista icono-vista" onclick={() => irSeccion('proyectos')} aria-label="Volver a proyectos" title="Proyectos"><Icono nombre="atras" /></button>{/if}
      <h2 class="titulo-vista-app" title={tarea?.titulo ?? proyecto.nombre}>{tarea?.titulo ?? proyecto.nombre}</h2>
      {#if tarea && estado}<span class="pildora-vista estado-proyecto" class:estado-en-marco={estadoEnMarco}><IconoEstado estado={estado} />{hayCorridaDetenida(tarea) ? 'Detenida' : etiquetas[estado]}</span>{/if}
      <span class="relleno-vista"></span>
      {#if tarea}
        <nav class="pestanas" aria-label="Vistas de la tarea">
          {#each pestanasProyecto as p, i (p.id)}
            <button class="control-vista" type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} title={`${nombres[p.id] ?? p.titulo} · ⌘${i + 1}`} onclick={() => cambiar(p.id)}>{nombres[p.id] ?? p.titulo}</button>
          {/each}
        </nav>
      {:else}
        <div class="segmentado-vista" role="group" aria-label="Vista del proyecto" use:pastilla={nav.pestana === 'codigo'}>
          <button aria-pressed={nav.pestana !== 'codigo'} onclick={() => cambiar('lienzo')}>Tareas</button>
          <button aria-pressed={nav.pestana === 'codigo'} onclick={() => cambiar('codigo')}>Código</button>
        </div>
      {/if}
      <button class="control-vista icono-vista" aria-label="Abrir terminal" title="Abrir terminal" disabled={!contextoReal?.repo} onclick={terminal}><Icono nombre="portatil" /></button>
      {#if !tarea && nav.pestana !== 'codigo'}
        <button class="control-vista icono-vista" aria-pressed={inspector} aria-label={inspector ? 'Ocultar notas y pendientes' : 'Mostrar notas y pendientes'} title="Notas y pendientes" onclick={alternarInspector}><Icono nombre="notas" /></button>
        <button class="control-vista icono-vista primaria-vista" title="Nueva tarea (⌘N)" aria-label="Nueva tarea" onclick={() => (modalTarea = true)}><Icono nombre="mas" /></button>
      {/if}
      {#if marco.activo}{@render marco.controles()?.()}{/if}
    </header>
    {#if errorTerminal}<EstadoVacio tipo="error" titulo="No se pudo abrir la terminal" detalle={errorTerminal} />{/if}
    {#if tarea}<div hidden={nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto">
    <div class="vista desplazable-vista" class:codigo={nav.pestana === 'codigo'}>
    {#if nav.pestana === 'codigo'}{#key proyecto.id}{#await import('../inspector/Inspector.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo código…" />{:then modulo}<modulo.default repo={contextoReal?.repo ?? ''} />{:catch}<EstadoVacio tipo="error" titulo="No se pudo abrir el inspector." />{/await}{/key}
    {:else if !tarea}{#key proyecto.id}<TableroProyecto {proyecto} repo={contextoReal?.repo ?? ''} {inspector} />{/key}
    {:else if nav.pestana === 'chat'}<div class="contenido-pestana" use:cubrirSalida transition:suave={{ soloOpacidad:true }}><ChatTarea /></div>
    {:else if nav.pestana === 'fases'}<div class="contenido-pestana" in:suave={{ soloOpacidad:true }}><PreparacionProyecto repo={contextoReal?.repo ?? ''} /><div class="tarea-fases">{#await import('../persistente/TrabajoPersistente.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo fases…" />{:then modulo}<modulo.default trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} inicial={tarea} contexto={contextoReal} seguirNavegacion />{:catch}<EstadoVacio tipo="error" titulo="No se pudieron abrir las fases." />{/await}</div></div>
    {:else if nav.pestana === 'diff'}<div class="contenido-pestana" use:cubrirSalida transition:suave={{ soloOpacidad:true }}>{#key tarea.id}{#await import('./DiffTarea.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo cambios…" />{:then modulo}<modulo.default objetivo={tarea} />{:catch}<EstadoVacio tipo="error" titulo="No se pudieron abrir los cambios." />{/await}{/key}</div>
    {:else}<DisenoVentana />{/if}
    </div>
    {#if tarea && nav.pestana !== 'chat' && nav.pestana !== 'diff' && nav.pestana !== 'diseno' && nav.pestana !== 'fases' && nav.pestana !== 'codigo'}
      <details use:plegable class="fases-ventana" bind:open={fasesAbiertas}>
        <summary>Fases de la tarea</summary>
        {#if fasesAbiertas}{#await import('$lib/shell/PanelDerecho.svelte')}<EstadoVacio tipo="cargando" titulo="Abriendo fases…" />{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el panel de fases.</p>{/await}{/if}
      </details>
    {/if}
    </div>
    {#if !tarea && nav.pestana !== 'codigo'}
      {@const lista = tareasVisibles().filter((t) => t.proyecto.id === proyecto.id)}
      {@const git = gitProyecto[proyecto.id]}
      {@const necesitan = lista.filter((t) => t.estado === 'necesita').length}
      <footer class="barra-estado">
        <span>{lista.length} {lista.length === 1 ? 'tarea' : 'tareas'}</span>
        {#if necesitan}<span class="atn">{necesitan} te {necesitan === 1 ? 'necesita' : 'necesitan'}</span>{/if}
        {#if git}<span class="git" title={`${git.cambios} cambios sin guardar · ${git.adelante} por subir · ${git.atras} por bajar`}><Icono nombre="nodo" />{git.rama}{#if git.cambios} · {git.cambios} cambios{/if}{#if git.adelante} ↑{git.adelante}{/if}{#if git.atras} ↓{git.atras}{/if}</span>{/if}
      </footer>
    {/if}
  </section>
  <NuevaTarea abierto={modalTarea} proyectoInicial={proyecto.id} alCerrar={() => (modalTarea = false)} />
{:else}
  <EstadoVacio icono="maletin" titulo="Este proyecto ya no está disponible" detalle="Puede que se haya eliminado o que todavía no termine de cargar."><button class="b" onclick={() => irSeccion('proyectos')}>Volver a proyectos</button></EstadoVacio>
{/if}

<style>
  .proyecto-pagina { display:flex; flex-direction:column; height:100%; container:proyecto / inline-size; }
  .estado-proyecto :global(.estado) { width:12px; height:12px; }
  .estado-en-marco { display:none; }
  .pestanas { display:flex; gap:2px; min-width:0; }
  .barra-estado { flex:none; display:flex; align-items:center; gap:14px; min-height:24px; padding:0 30px 0 12px; border-top:1px solid var(--borde-vista); color:var(--txt3); font-size:var(--f-etiqueta); font-variant-numeric:tabular-nums; white-space:nowrap; overflow:hidden; }
  .barra-estado .atn { color:var(--atn); }
  .barra-estado .git { display:inline-flex; align-items:center; gap:4px; margin-left:auto; font-family:var(--mono); overflow:hidden; text-overflow:ellipsis; }
  .barra-estado :global(.ic) { width:11px; height:11px; }
  .cuerpo-proyecto { display:flex; flex:1; min-height:0; min-width:0; }
  .fases-ventana { flex:none; max-width:22rem; overflow:auto; border-left:1px solid var(--borde-vista); background:var(--lateral-vista); }
  .fases-ventana[open] { width:20rem; }
  .fases-ventana summary { cursor:pointer; padding:8px; font-size:var(--f-sec); color:var(--txt2); }
  .vista { display:grid; grid-template-columns:minmax(0,1fr); align-content:start; padding-inline:10px; padding-block-start:8px; }
  .vista.codigo { grid-template-rows:minmax(0,1fr); }
  .vista:has(> :global(.tablero)) { padding:0; overflow-x:hidden; }
  .vista.codigo > :global(*) { grid-area:1/1; }
  .contenido-pestana { grid-area:1/1; min-width:0; }
  .tarea-fases :global(.modulo-persistente) { padding:0; min-height:0; overflow-wrap:anywhere; }
  .tarea-fases :global(.panel-contenido) { display:block; }
  @container proyecto (max-width:740px) {
    .cuerpo-proyecto { flex-direction:column; }
    .fases-ventana, .fases-ventana[open] { width:auto; max-width:none; max-height:45%; border-left:0; border-top:1px solid var(--borde-vista); }
  }
  @container proyecto (max-width:500px) {
    .barra-vista-app:has(.pestanas) .estado-proyecto { display:none; }
    .barra-vista-app:has(.pestanas) .titulo-vista-app { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
    .pestanas button { padding-inline:5px; }
  }
  @media (any-pointer:coarse) { .fases-ventana summary { min-height:44px; } }
</style>
