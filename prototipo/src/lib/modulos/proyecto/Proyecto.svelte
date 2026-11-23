<script lang="ts">
  import { nav, irPestana, irProyecto, irTarea, buscarProyecto, seleccionarChatProyecto, tareasUI, tareasVisibles, marcarVista, recordarPestana, abrirPestanaTarea, cerrarPestanaTarea } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import VistaChat from '../chat/VistaChat.svelte';
  import DesignMode from '../design/DesignMode.svelte';
  import TrabajoPersistente from '../persistente/TrabajoPersistente.svelte';
  import TableroProyecto from './TableroProyecto.svelte';
  import DiffTarea from './DiffTarea.svelte';
  import { estadoTarea } from '$lib/estado/tareasModelo';

  const proyecto = $derived(nav.proyecto ? buscarProyecto(nav.proyecto) : null);
  const tarea = $derived(tareasUI.objetivos.find((o) => o.id === nav.tarea));
  $effect(() => { if (proyecto) seleccionarChatProyecto(proyecto.id); });
  $effect(() => { if (nav.tarea && tarea) marcarVista(nav.tarea); });
  function cambiar(id: typeof nav.pestana) { irPestana(id); if (nav.tarea && ['chat','fases','diff','diseno'].includes(id)) recordarPestana(nav.tarea, id as 'chat' | 'fases' | 'diff' | 'diseno'); }
  const abiertas = $derived(tareasUI.abiertas.map((id) => tareasVisibles().find((t) => t.id === id)).filter((t) => !!t));
  function cerrar(id: string) { const vecino = cerrarPestanaTarea(id); if (vecino) { const tareaVecina = tareasVisibles().find((t) => t.id === vecino); if (tareaVecina) irTarea(tareaVecina.proyecto.id, vecino, tareasUI.pestanas[vecino] ?? 'chat'); } else irProyecto(proyecto!.id); }
</script>

{#if proyecto}
  <section class="proyecto-pagina">
    {#if abiertas.length}<div class="pestanas-tarea" aria-label="Tareas abiertas" role="tablist">{#each abiertas as abierta (abierta!.id)}<div class:activa={nav.tarea === abierta!.id} role="presentation"><button role="tab" aria-selected={nav.tarea === abierta!.id} onclick={() => irTarea(abierta!.proyecto.id, abierta!.id, tareasUI.pestanas[abierta!.id] ?? 'chat')}><span>{abierta!.titulo}</span><span class="estado-tab">{abierta!.estado}</span></button><button class="cerrar-tab" aria-label={`Cerrar ${abierta!.titulo}`} onclick={() => cerrar(abierta!.id)}><Icono nombre="cerrar" /></button></div>{/each}</div>{/if}
    <header class="cab"><div><p class="contexto">{tarea ? proyecto.nombre : 'Proyecto'}</p><h1>{tarea?.titulo ?? proyecto.nombre}</h1>{#if tarea}<span class="estado"><span class="estado-punto" class:alerta={estadoTarea(tarea) === 'necesita'} class:error={estadoTarea(tarea) === 'error'}></span>{estadoTarea(tarea) === 'necesita' ? 'Te necesita' : estadoTarea(tarea) === 'trabajando' ? 'Trabajando' : estadoTarea(tarea) === 'hecha' ? 'Hecha' : estadoTarea(tarea) === 'error' ? 'Error' : 'Dormida'}</span>{/if}</div></header>
    {#if tarea}<nav class="pestanas" aria-label="Vistas de la tarea"><button type="button" onclick={() => irProyecto(proyecto.id)}>Tablero</button>{#each pestanasProyecto as p}<button type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} onclick={() => cambiar(p.id)}>{p.id === 'chat' ? 'Chat' : p.id === 'diseno' ? 'Diseño' : p.titulo}</button>{/each}</nav>{/if}
    {#if !tarea}{#key proyecto.id}<TableroProyecto {proyecto} />{/key}
    {:else if nav.pestana === 'chat'}<VistaChat />
    {:else if nav.pestana === 'fases'}<div class="tarea-fases"><TrabajoPersistente trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} /></div>
    {:else if nav.pestana === 'diff'}{#key tarea.id}<DiffTarea objetivo={tarea} />{/key}
    {:else}<DesignMode />{/if}
  </section>
{/if}

<style>
  .proyecto-pagina{display:grid;align-content:start;gap:14px;min-width:0}.pestanas-tarea{display:flex;overflow:auto;background:var(--panel);border-bottom:1px solid var(--linea);margin:-18px -24px 0}.pestanas-tarea>div{display:flex;align-items:center;border-right:1px solid var(--linea)}.pestanas-tarea>div.activa{background:var(--centro);box-shadow:inset 0 -2px var(--pri)}.pestanas-tarea button{display:flex;align-items:center;gap:8px;min-width:0;min-height:36px;padding:0 12px;color:var(--txt2);white-space:nowrap}.pestanas-tarea button span:first-child{max-width:180px;overflow:hidden;text-overflow:ellipsis}.pestanas-tarea .cerrar-tab{padding:0 6px}.pestanas-tarea :global(.ic){width:14px;height:14px}.estado-tab{font-size:10px;color:var(--txt3)}.cab{padding-bottom:4px}.cab>div{display:grid;justify-items:start;gap:5px}.cab h1{font-size:30px;line-height:1.15;margin:0;letter-spacing:-.025em}.cab .contexto{color:var(--txt2);margin:0;font-size:13px}.estado{display:inline-flex;align-items:center;gap:7px;color:var(--txt2);font-size:13px;font-weight:650}.estado-punto{width:9px;height:9px;border-radius:50%;background:var(--ok)}.estado-punto.alerta{background:var(--atn)}.estado-punto.error{background:var(--rojo)}.pestanas{display:flex;gap:4px;overflow:auto;border-bottom:1px solid var(--linea);margin:0}.pestanas button{min-height:44px;padding:0 14px;white-space:nowrap;color:var(--txt2);border-bottom:3px solid transparent}.pestanas button:hover{color:var(--txt);background:var(--hover)}.pestanas button[aria-current]{color:var(--txt);border-color:var(--pri);font-weight:700}:global(.tarea-fases .cabecera),:global(.tarea-fases .herramientas),:global(.tarea-fases .col-lista){display:none}:global(.tarea-fases .modulo-persistente){padding:0}:global(.tarea-fases .panel-contenido){display:block}:global(.tarea-fases .fases){margin-top:0}
</style>
