<script lang="ts">
  import { nav, irPestana, irProyecto, buscarProyecto, seleccionarChatProyecto, tareasUI, marcarVista, recordarPestana } from '$lib/estado';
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
</script>

{#if proyecto}
  <main class="proyecto-pagina">
    <header class="cab"><div><p class="mono">{tarea ? proyecto.nombre : 'Proyecto'}</p><h1>{tarea?.titulo ?? proyecto.nombre}</h1>{#if tarea}<span class="estado">{estadoTarea(tarea) === 'necesita' ? 'Te necesita' : estadoTarea(tarea) === 'trabajando' ? 'Trabajando' : estadoTarea(tarea) === 'hecha' ? 'Hecha' : estadoTarea(tarea) === 'error' ? 'Error' : 'Dormida'}</span>{/if}</div></header>
    {#if tarea}<nav class="pestanas" aria-label="Vistas de la tarea"><button type="button" onclick={() => irProyecto(proyecto.id)}>Tablero</button>{#each pestanasProyecto as p}<button type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} onclick={() => cambiar(p.id)}>{p.titulo}</button>{/each}</nav>{/if}
    {#if !tarea}{#key proyecto.id}<TableroProyecto {proyecto} />{/key}
    {:else if nav.pestana === 'chat'}<VistaChat />
    {:else if nav.pestana === 'fases'}<div class="tarea-fases"><TrabajoPersistente trabajoId={proyecto.trabajo_id} trabajoTitulo={proyecto.nombre} objetivoId={tarea.id} /></div>
    {:else if nav.pestana === 'diff'}{#key tarea.id}<DiffTarea objetivo={tarea} />{/key}
    {:else}<DesignMode />{/if}
  </main>
{/if}

<style>
  .proyecto-pagina{min-height:100vh;padding:74px 30px 48px 292px}.cab h1{font-size:clamp(26px,3.5vw,38px);margin:2px 0 8px;letter-spacing:-.025em}.cab p{color:var(--tx-3);margin:0}.estado{color:var(--ac);font-size:12px;font-weight:700}.pestanas{display:flex;gap:4px;overflow:auto;border-bottom:1px solid var(--line);margin:18px 0 23px}.pestanas button{padding:11px 14px;white-space:nowrap;color:var(--tx-2);border-bottom:3px solid transparent}.pestanas button:hover{color:var(--tx)}.pestanas button[aria-current]{color:var(--tx);border-color:var(--lima);font-weight:700}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}:global(.tarea-fases .cabecera),:global(.tarea-fases .herramientas),:global(.tarea-fases .col-lista){display:none}:global(.tarea-fases .modulo-persistente){padding:0}:global(.tarea-fases .panel-contenido){display:block}:global(.tarea-fases .fases){margin-top:0}@media(max-width:720px){.proyecto-pagina{padding:74px 16px 32px}.pestanas{margin:18px -16px 23px;padding:0 12px}}
  @media(max-width:600px){.proyecto-pagina{padding-top:104px}}
</style>
