<script lang="ts">
  import { nav, irPestana, irProyecto, irSeccion, buscarProyecto, seleccionarChatProyecto, tareasUI, marcarVista, recordarPestana } from '$lib/estado';
  import IconoEstado from '$lib/shell/IconoEstado.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import VistaChat from '../chat/VistaChat.svelte';
  import DesignMode from '../design/DesignMode.svelte';
  import TrabajoPersistente from '../persistente/TrabajoPersistente.svelte';
  import TableroProyecto from './TableroProyecto.svelte';
  import PreparacionProyecto from './PreparacionProyecto.svelte';
  import DiffTarea from './DiffTarea.svelte';
  import { estadoTarea } from '$lib/estado/tareasModelo';
  import { chats } from '$lib/estado';

  const proyecto = $derived(nav.proyecto ? buscarProyecto(nav.proyecto) : null);
  const contextoReal = $derived.by(() => { if (!proyecto) return null; const c = chats.contextos[proyecto.id]; return { repo: proyecto.repo || c?.repo || "", base_commit: proyecto.base_commit || c?.base_commit || "", archivos: c?.archivos_codigo ?? [], pruebas: c?.archivos_pruebas ?? [], test_command: c?.test_command || "" }; });
  const tarea = $derived(tareasUI.objetivos.find((o) => o.id === nav.tarea));
  $effect(() => { if (proyecto) seleccionarChatProyecto(proyecto.id); });
  $effect(() => { if (nav.tarea && tarea) marcarVista(nav.tarea); });
  const etiquetas = { necesita: 'Te necesita', trabajando: 'Trabajando', hecha: 'Hecha', error: 'Error', dormida: 'En pausa' } as const;
  const nombres: Record<string, string> = { chat: 'Chat', fases: 'Fases', diff: 'Cambios', diseno: 'Diseño' };
  function cambiar(id: typeof nav.pestana) { irPestana(id); if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno'); }
  function teclas(e: KeyboardEvent) {
    if (!tarea || !(e.metaKey || e.ctrlKey) || e.shiftKey || e.altKey) return;
    const i = Number(e.key) - 1;
    if (i >= 0 && i < pestanasProyecto.length) { e.preventDefault(); cambiar(pestanasProyecto[i].id); }
  }
</script>

<svelte:window onkeydown={teclas} />

{#if proyecto}
  {@const estado = tarea ? estadoTarea(tarea) : null}
  <section class="proyecto-pagina">
    <header class="barra-vista cab">
      {#if tarea}
        <button class="b fantasma miga" onclick={() => irProyecto(proyecto.id)} title="Ver el tablero del proyecto">{proyecto.nombre}</button>
        <span class="sep" aria-hidden="true">/</span>
        <h1 title={tarea.titulo}>{tarea.titulo}</h1>
        {#if estado}<span class="pil {estado}"><IconoEstado estado={estado} />{etiquetas[estado]}</span>{/if}
      {:else}
        <h1>{proyecto.nombre}</h1><span class="sub">Proyecto</span>
      {/if}
    </header>
    {#if tarea}<nav class="pestanas" aria-label="Vistas de la tarea">{#each pestanasProyecto as p, i}<button type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} title={`${nombres[p.id] ?? p.titulo} · ⌘${i + 1}`} onclick={() => cambiar(p.id)}>{nombres[p.id] ?? p.titulo}</button>{/each}</nav>{/if}
    <div class="vista">
    {#if !tarea}<PreparacionProyecto repo={contextoReal?.repo ?? ''} />{#key proyecto.id}<TableroProyecto {proyecto} />{/key}
    {:else if nav.pestana === 'chat'}<VistaChat />
    {:else if nav.pestana === 'fases'}<PreparacionProyecto repo={contextoReal?.repo ?? ''} /><div class="tarea-fases"><TrabajoPersistente trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} inicial={tarea} contexto={contextoReal} /></div>
    {:else if nav.pestana === 'diff'}{#key tarea.id}<DiffTarea objetivo={tarea} />{/key}
    {:else}<DesignMode />{/if}
    </div>
  </section>
{:else}
  <div class="vacio"><span class="circ"><Icono nombre="maletin" /></span><strong>Este proyecto ya no está disponible</strong><p>Puede que se haya eliminado o que todavía no termine de cargar.</p><button class="b" onclick={() => irSeccion('proyectos')}>Volver a Trabajo</button></div>
{/if}

<style>
  .proyecto-pagina{display:flex;flex-direction:column;height:calc(100% + 42px);min-width:0;margin:-18px -24px -24px}
  .cab{gap:6px}.cab h1{min-width:0}.miga{color:var(--txt2);padding:0 6px;max-width:220px;overflow:hidden;text-overflow:ellipsis}.sep{color:var(--txt3)}
  .cab .pil{flex:none;margin-left:4px}.cab .pil :global(.estado){width:12px;height:12px}
  .pestanas{background:var(--panel);display:flex;gap:2px;flex:none;padding:0 12px;border-bottom:1px solid var(--linea);overflow-x:auto}
  .pestanas button{height:34px;padding:0 10px;white-space:nowrap;color:var(--txt2);font-size: var(--f-base);box-shadow:inset 0 -2px transparent}
  .pestanas button:hover{color:var(--txt)}
  .pestanas button[aria-current]{color:var(--txt);font-weight:600;box-shadow:inset 0 -2px var(--pri)}
  .vista{flex:1;min-height:0;overflow:auto;padding:20px 24px 24px}
  :global(.tarea-fases .cabecera),:global(.tarea-fases .herramientas),:global(.tarea-fases .col-lista){display:none}:global(.tarea-fases .modulo-persistente){padding:0}:global(.tarea-fases .panel-contenido){display:block}:global(.tarea-fases .fases),:global(.tarea-fases .banner-operador),:global(.tarea-fases .blq-cab){display:none}
  @media(max-width:720px){.proyecto-pagina{margin:-14px;height:calc(100% + 28px)}.vista{padding:12px}}
</style>
