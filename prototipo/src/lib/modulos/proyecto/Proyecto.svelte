<script lang="ts">
  import { nav, irPestana, buscarProyecto, trabajos, cargarTrabajos, abrirTrabajo, seleccionarChatProyecto, dispositivos, chats, enlazarProyectoConTrabajo } from '$lib/estado';
  import { pestanasProyecto } from '$lib/modulos/registro';
  import VistaChat from '../chat/VistaChat.svelte';
  import VistaProyecto from '../lienzo/VistaProyecto.svelte';
  import DesignMode from '../design/DesignMode.svelte';
  import DetalleTrabajo from '../trabajos/DetalleTrabajo.svelte';
  import TrabajoPersistente from '../persistente/TrabajoPersistente.svelte';
  const proyecto = $derived(nav.proyecto ? buscarProyecto(nav.proyecto) : null);
  const trabajo = $derived(trabajos.lista.find((t) => t.id === proyecto?.trabajo_id));
  const equipo = $derived(dispositivos.lista.find((d) => d.id === (proyecto?.dispositivo_id ?? proyecto?.dispositivo))?.nombre ?? proyecto?.dispositivo);
  $effect(() => {
    if (!proyecto) return;
    seleccionarChatProyecto(proyecto.id);
    if (!trabajos.cargado) void cargarTrabajos();
    if (proyecto.trabajo_id) abrirTrabajo(proyecto.trabajo_id);
  });
  $effect(() => {
    if (!proyecto || proyecto.trabajo_id || !trabajos.cargado) return;
    const iguales = trabajos.lista.filter((t) => t.titulo.trim().toLocaleLowerCase('es') === proyecto.nombre.trim().toLocaleLowerCase('es'));
    if (iguales.length === 1) void enlazarProyectoConTrabajo(proyecto.id, iguales[0].id);
  });
</script>

{#if proyecto}
  <main class="proyecto-pagina">
    <header class="cab"><div><p class="mono">Proyecto</p><h1>{proyecto.nombre}</h1><span class="estado">{proyecto.estadoTexto}</span></div></header>
    <nav class="pestanas" aria-label="Vistas del proyecto">
      {#each pestanasProyecto as p}<button type="button" aria-current={nav.pestana === p.id ? 'page' : undefined} onclick={() => irPestana(p.id)}>{p.titulo}</button>{/each}
    </nav>
    {#if nav.pestana === 'resumen'}
      <section class="resumen blq"><h2>Estado y siguiente paso</h2><p>{proyecto.resumen.texto || proyecto.estadoTexto}</p><dl><div><dt>Equipo</dt><dd>{equipo}</dd></div><div><dt>Repositorio</dt><dd>{proyecto.repo || chats.contextos[proyecto.id]?.repo || 'Sin configurar'}</dd></div><div><dt>Trabajo</dt><dd>{trabajo?.titulo ?? (proyecto.trabajo_id ? 'Cargando trabajo…' : 'Sin trabajo asociado')}</dd></div></dl>
        {#if trabajo}<button class="primario" onclick={() => irPestana('fases')}>Ver fases y decidir el siguiente paso</button>{:else}<button class="primario" onclick={() => irPestana('chat')}>Preparar plan en Chat</button>{/if}
      </section>
    {:else if nav.pestana === 'chat'}<VistaChat />
    {:else if nav.pestana === 'fases'}
      {#if trabajo && chats.porProyecto[proyecto.id]?.objetivoActivoId}<TrabajoPersistente trabajoId={trabajo.id} trabajoTitulo={trabajo.titulo} objetivoId={chats.porProyecto[proyecto.id].objetivoActivoId} />
      {:else if trabajo}<DetalleTrabajo />
      {:else}<section class="resumen blq"><h2>Sin fases todavía</h2><p>Prepara un plan en Chat para crear un objetivo en pausa.</p><button class="primario" onclick={() => irPestana('chat')}>Abrir Chat</button></section>{/if}
    {:else if nav.pestana === 'lienzo'}<VistaProyecto {proyecto} />
    {:else}<DesignMode />{/if}
  </main>
{/if}

<style>
  .proyecto-pagina{min-height:100vh;padding:74px 30px 48px 292px}.cab h1{font-size:clamp(28px,4vw,44px);margin:2px 0 10px}.cab p{color:var(--tx-3);margin:0}.estado{color:var(--ac);font-weight:600}.pestanas{display:flex;gap:4px;overflow:auto;border-bottom:1px solid var(--line);margin:24px 0}.pestanas button{padding:11px 15px;white-space:nowrap;color:var(--tx-2);border-bottom:3px solid transparent}.pestanas button[aria-current]{color:var(--tx);border-color:var(--lima);font-weight:700}.resumen{max-width:800px}.resumen h2{font-size:20px}.resumen p{line-height:1.5;color:var(--tx-2)}dl{display:grid;gap:12px;margin:24px 0}dl div{display:grid;grid-template-columns:130px 1fr;gap:12px}dt{color:var(--tx-3)}dd{margin:0;overflow-wrap:anywhere}.primario{background:var(--lima);color:#0b2414;font-weight:700;border-radius:9px;padding:10px 16px}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}:global(.proyecto-pagina .tablero){padding:0}:global(.proyecto-pagina .vista){position:relative;inset:auto;min-height:650px;padding:14px;border-radius:18px}:global(.proyecto-pagina .vista .volver){display:none}@media(max-width:720px){.proyecto-pagina{padding:74px 16px 32px}.pestanas{margin:20px -16px;padding:0 12px}dl div{grid-template-columns:1fr;gap:2px}}
</style>
