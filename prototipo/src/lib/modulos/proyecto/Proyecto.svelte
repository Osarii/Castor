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
  <section class="proyecto-pagina">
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
  .proyecto-pagina{display:grid;align-content:start;gap:20px;min-width:0}.cab{padding-bottom:4px}.cab>div{display:grid;justify-items:start;gap:5px}.cab h1{font-size:30px;line-height:1.15;margin:0;letter-spacing:-.025em}.cab .contexto{color:var(--texto-secundario);margin:0;font-size:13px}.estado{display:inline-flex;align-items:center;gap:7px;color:var(--texto-secundario);font-size:13px;font-weight:650}.estado-punto{width:9px;height:9px;border-radius:50%;background:var(--exito)}.estado-punto.alerta{background:var(--atencion)}.estado-punto.error{background:var(--error)}.pestanas{display:flex;gap:4px;overflow:auto;border-bottom:1px solid var(--borde);margin:0}.pestanas button{min-height:44px;padding:0 14px;white-space:nowrap;color:var(--texto-secundario);border-bottom:3px solid transparent}.pestanas button:hover{color:var(--texto);background:var(--superficie-hover)}.pestanas button[aria-current]{color:var(--texto);border-color:var(--acento);font-weight:700}:global(.tarea-fases .cabecera),:global(.tarea-fases .herramientas),:global(.tarea-fases .col-lista){display:none}:global(.tarea-fases .modulo-persistente){padding:0}:global(.tarea-fases .panel-contenido){display:block}:global(.tarea-fases .fases){margin-top:0}
</style>
