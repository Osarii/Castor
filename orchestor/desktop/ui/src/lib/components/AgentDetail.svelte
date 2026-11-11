<script>
  import Estado from './Estado.svelte';
  import { Button } from './ui/button';
  import Paginacion from './Paginacion.svelte';
  import TerminalSquare from '@lucide/svelte/icons/square-terminal';
  let { agente, run } = $props();
  let terminal = $state(false);
  let pagina = $state(0);
</script>
<div class="agent-heading"><h2>{agente.nombre}</h2><Estado valor={agente.estado}/></div>
<p>{agente.rol}</p>
<dl class="agent-facts">
  <div><dt>Modelo</dt><dd>{agente.modelo ?? 'No expuesto por Fiber'}</dd></div>
  <div><dt>Esfuerzo</dt><dd>{agente.esfuerzo ?? 'No expuesto por Fiber'}</dd></div>
  <div><dt>Tokens</dt><dd>{agente.tokens?.toLocaleString('es') ?? 'Sin recibos'}</dd></div>
</dl>
<h3>Actividad registrada</h3><p>{agente.actividad}</p>
<h3>Archivos modificados</h3>
{#if agente.archivos.length}<ul>{#each agente.archivos.slice(pagina * 40, pagina * 40 + 40) as archivo (archivo)}<li><code>{archivo}</code></li>{/each}</ul><Paginacion total={agente.archivos.length} bind:pagina/>{:else}<p>Sin archivos atribuidos en la evidencia.</p>{/if}
<h3>Skills, plugins y scripts</h3>
{#if agente.lunas.length}<ul>{#each agente.lunas as luna (luna.id)}<li>{luna.nombre} · {luna.tipo} {luna.ejemplo ? '· Ejemplo' : ''}</li>{/each}</ul>{:else}<p>Disponible próximamente. Fiber aún no expone skills, plugins ni mods.</p>{/if}
<Button onclick={() => terminal = !terminal}><TerminalSquare size={16}/>{terminal ? 'Cerrar terminal' : 'Ver terminal'}</Button>
{#if terminal}
  {#await import('./ReadOnlyTerminal.svelte')}<p role="status">Cargando terminal…</p>{:then module}<module.default texto={agente.salida} id={`${run.id}/${agente.id}`}/>{:catch}<p role="alert">No se pudo cargar la terminal. Ciérrala y vuelve a abrirla.</p>{/await}
{/if}
