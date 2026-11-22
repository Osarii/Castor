<script lang="ts">
  import { proyectos, irProyecto, tareasVisibles } from '$lib/estado';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  let modalProyecto = $state(false), modalTarea = $state(false);
  const tareas = $derived(tareasVisibles());
</script>
<main class="inicio tablero">
  <header><h1>{proyectos.lista.length ? 'Proyectos' : 'Empieza con un proyecto'}</h1><p class="sub">Cada proyecto reúne tareas, fases y cambios en un mismo lugar.</p></header>
  {#if !proyectos.lista.length}<section class="guia" aria-labelledby="guia-titulo"><div><h2 id="guia-titulo">Tu primera tarea empieza aquí</h2><p>1. Añade un proyecto y elige su repositorio. 2. Crea una tarea en pausa. 3. Revisa sus fases antes de iniciar un agente.</p></div><button class="btn btn-pri" onclick={() => modalProyecto = true}>Añadir proyecto</button></section>
  {:else}<div class="acciones"><button class="btn btn-pri" onclick={() => modalTarea = true}>Empezar tarea</button></div><section class="proyectos" aria-label="Proyectos">{#each proyectos.lista as p (p.id)}<button onclick={() => irProyecto(p.id)}><span class="proyecto-icono"><Icono nombre="maletin" /></span><strong>{p.nombre}</strong><span>{tareas.filter((t) => t.proyecto.id === p.id).length} tareas</span><small>{p.estadoTexto}</small></button>{/each}</section>{/if}
</main>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} />
<NuevaTarea abierto={modalTarea} alCerrar={() => modalTarea = false} />
<style>
  .inicio{display:grid;align-content:start;gap:24px}.inicio header{max-width:720px}.guia{display:flex;align-items:center;justify-content:space-between;gap:24px;max-width:860px;padding:24px;background:var(--superficie);border:1px solid var(--borde);border-radius:var(--r-panel)}.guia p{max-width:68ch;margin:8px 0 0;color:var(--texto-secundario);line-height:1.55}.acciones{display:flex;gap:10px}.proyectos{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,250px),1fr));gap:12px}.proyectos button{display:grid;grid-template-columns:36px 1fr;align-items:center;column-gap:12px;row-gap:4px;min-height:78px;padding:14px;text-align:left;background:var(--superficie);border:1px solid var(--borde);border-radius:10px}.proyectos button:hover{border-color:var(--acento)}.proyecto-icono{grid-row:span 3;width:36px;height:36px;display:grid;place-items:center;border-radius:8px;background:var(--acento-fondo);color:var(--acento)}.proyectos strong{font-size:15px}.proyectos span:not(.proyecto-icono){font-size:13px;color:var(--texto-secundario)}.proyectos small{font-size:12px;color:var(--texto-terciario)}@media(max-width:600px){.guia{align-items:flex-start;flex-direction:column}}
</style>
