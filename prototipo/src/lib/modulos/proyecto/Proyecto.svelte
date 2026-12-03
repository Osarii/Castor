<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { cubrirSalida } from '$lib/shell/movimiento';
  import { esNavegacionEnfocada, usarNavegacion } from '$lib/estado/navegacion.svelte';
  const { nav, irPestana, irProyecto, irSeccion } = usarNavegacion();

  import { buscarProyecto, chats, tareasUI, tareasVisibles, marcarVista, recordarPestana } from '$lib/estado';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import { getContext } from 'svelte';
  import DisenoVentana from '$lib/shell/DisenoVentana.svelte';
  import { abrirTerminalHumana } from '$lib/modulos/terminal/servicio';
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
  import ChatTarea from '../chat/ChatTarea.svelte';
  import CorridaDetenida from '../persistente/CorridaDetenida.svelte';
  import { hayCorridaDetenida } from '../persistente/corridaDetenida';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import { estadoTarea } from '$lib/estado/tareasModelo';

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
  <section class="proyecto-pagina" use:medirPagina>
    <header class="barra-vista cab">
      {#if tarea}
        <button class="b fantasma miga" onclick={() => irProyecto(proyecto.id)} title="Ver el tablero del proyecto">{proyecto.nombre}</button>
        <span class="sep" aria-hidden="true">/</span>
        <h1 title={tarea.titulo}>{tarea.titulo}</h1>
        {#if estado}<span class="pil {estado}" class:estado-en-marco={estadoEnMarco}><IconoEstado estado={estado} />{tarea && hayCorridaDetenida(tarea) ? 'Detenida' : etiquetas[estado]}</span>{/if}
      {:else}
        <h1>{proyecto.nombre}</h1>
      {/if}
      <div class="acciones">
        <button class="b" disabled={!contextoReal?.repo} onclick={terminal}>Abrir terminal</button>
        {#if !tarea}<button class="b" onclick={() => cambiar(nav.pestana === 'codigo' ? 'lienzo' : 'codigo')}>{nav.pestana === 'codigo' ? 'Volver al tablero' : 'Código'}</button>{/if}
      </div>
    </header>
    {#if errorTerminal}<p transition:suave|global role="alert">{errorTerminal}</p>{/if}
    {#if tarea}<nav class="pestanas" aria-label="Vistas de la tarea">{#each pestanasProyecto as p, i}<button type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} title={`${nombres[p.id] ?? p.titulo} · ⌘${i + 1}`} onclick={() => cambiar(p.id)}>{nombres[p.id] ?? p.titulo}</button>{/each}</nav>{/if}
    {#if tarea}<div hidden={nav.pestana !== 'chat' && nav.pestana !== 'fases'}><CorridaDetenida objetivo={tarea} /></div>{/if}
    <div class="cuerpo-proyecto">
    <div class="vista" class:codigo={nav.pestana === 'codigo'}>
    {#if nav.pestana === 'codigo'}{#key proyecto.id}{#await import('../inspector/Inspector.svelte')}<p role="status">Abriendo código…</p>{:then modulo}<modulo.default repo={contextoReal?.repo ?? ''} />{:catch}<p transition:suave|global role="alert">No se pudo abrir el inspector.</p>{/await}{/key}
    {:else if !tarea}<PreparacionProyecto repo={contextoReal?.repo ?? ''} />{#key proyecto.id}<TableroProyecto {proyecto} />{/key}
    {:else if nav.pestana === 'chat'}<div class="contenido-pestana" use:cubrirSalida transition:suave={{ soloOpacidad:true }}><ChatTarea /></div>
    {:else if nav.pestana === 'fases'}<div class="contenido-pestana" in:suave={{ soloOpacidad:true }}><PreparacionProyecto repo={contextoReal?.repo ?? ''} /><div class="tarea-fases">{#await import('../persistente/TrabajoPersistente.svelte')}<p role="status">Abriendo fases…</p>{:then modulo}<modulo.default trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} inicial={tarea} contexto={contextoReal} seguirNavegacion />{:catch}<p transition:suave role="alert">No se pudieron abrir las fases.</p>{/await}</div></div>
    {:else if nav.pestana === 'diff'}<div class="contenido-pestana" use:cubrirSalida transition:suave={{ soloOpacidad:true }}>{#key tarea.id}{#await import('./DiffTarea.svelte')}<p role="status">Abriendo cambios…</p>{:then modulo}<modulo.default objetivo={tarea} />{:catch}<p transition:suave|global role="alert">No se pudieron abrir los cambios.</p>{/await}{/key}</div>
    {:else}<DisenoVentana />{/if}
    </div>
    {#if tarea && nav.pestana !== 'chat' && nav.pestana !== 'diff' && nav.pestana !== 'diseno' && nav.pestana !== 'fases' && nav.pestana !== 'codigo'}
      <details use:plegable class="fases-ventana" bind:open={fasesAbiertas}>
        <summary>Fases de la tarea</summary>
        {#if fasesAbiertas}{#await import('$lib/shell/PanelDerecho.svelte')}<p role="status">Abriendo fases…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el panel de fases.</p>{/await}{/if}
      </details>
    {/if}
    </div>
  </section>
{:else}
  <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Este proyecto ya no está disponible</strong><p>Puede que se haya eliminado o que todavía no termine de cargar.</p><button class="b" onclick={() => irSeccion('proyectos')}>Volver a Trabajo</button></div>
{/if}

<style>
  .proyecto-pagina{display:flex;flex-direction:column;height:calc(100% + 42px);min-width:0;margin:-18px -24px -24px}
  .cab{gap:6px}.cab h1{min-width:0;flex-shrink:1;overflow-wrap:anywhere}.miga{color:var(--txt2);padding:0 6px;max-width:220px;overflow:hidden;text-overflow:ellipsis}.sep{color:var(--txt3)}
  .cab .pil{flex:none;margin-left:4px}.cab .pil :global(.estado){width:12px;height:12px}
  .cab .acciones{flex-wrap:wrap;min-width:0;max-width:100%;justify-content:flex-end}
  @media (width > 540px){.estado-en-marco{display:none}}
  .pestanas{background:transparent;display:flex;gap:2px;flex:none;padding:4px 16px;border-bottom:1px solid var(--linea);overflow-x:auto}
  .pestanas button{min-height:2.5rem;padding:4px 12px;border-radius:var(--r-control);white-space:nowrap;color:var(--txt2);font-size: var(--f-base);box-shadow:inset 0 -2px transparent}
  .pestanas button:hover{color:var(--txt)}
  .pestanas button[aria-current]{color:var(--txt);font-weight:600;background:var(--sel);box-shadow:none}
  .cuerpo-proyecto{display:flex;flex:1;min-height:0;min-width:0}
  .fases-ventana{flex:none;max-width:22rem;overflow:auto;border-left:1px solid var(--linea);background:var(--panel)}
  .fases-ventana[open]{width:20rem}
  .fases-ventana summary{cursor:pointer;padding:12px;font-size:var(--f-sec);color:var(--txt2)}
  @container ventana (max-width:759px){.cuerpo-proyecto{flex-direction:column}.fases-ventana,.fases-ventana[open]{width:auto;max-width:none;max-height:45%;border-left:0;border-top:1px solid var(--linea)}.cab{flex-wrap:wrap}.cab .pil{margin-left:auto}.miga{max-width:40%}.cab h1{flex:1}.vista{padding:12px}}
  .vista{display:grid;grid-template-columns:minmax(0,1fr);align-content:start;min-width:0;flex:1;min-height:0;overflow:auto;padding:20px 24px 24px}
  .vista.codigo{grid-template-rows:minmax(0,1fr)}
  .vista.codigo > :global(*){grid-area:1/1}
  .contenido-pestana{grid-area:1/1;min-width:0}
  .tarea-fases :global(.cabecera),.tarea-fases :global(.herramientas),.tarea-fases :global(.col-lista),.tarea-fases :global(.banner-operador),.tarea-fases :global(.blq-cab){display:none}
  .tarea-fases :global(.modulo-persistente){padding:0;min-height:0;overflow-wrap:anywhere}
  .tarea-fases :global(.panel-contenido){display:block}
  @container ventana (max-width:720px){.proyecto-pagina{margin:-14px;height:calc(100% + 28px)}.vista{padding:12px}}
</style>
