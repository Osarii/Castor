<script lang="ts">
  import { proyectos, irProyecto, tareasVisibles } from '$lib/estado';
  import ModalCrearProyecto from '$lib/layout/ModalCrearProyecto.svelte';
  import NuevaTarea from '$lib/layout/NuevaTarea.svelte';
  let modalProyecto = $state(false), modalTarea = $state(false);
  const tareas = $derived(tareasVisibles());
</script>
<main class="inicio">
  <header><h1>{proyectos.lista.length ? 'Proyectos' : 'Empieza con una tarea'}</h1><p>Una tarea reúne el agente, su conversación, las fases y los cambios.</p></header>
  {#if !proyectos.lista.length}<ol class="guia"><li><strong>1. Añade un proyecto</strong><span>Elige el repositorio donde trabajarás.</span><button class="primario" onclick={() => modalProyecto = true}>Añadir proyecto</button></li><li><strong>2. Crea una tarea</strong><span>Elige un agente y define el resultado.</span></li><li><strong>3. Sigue el avance</strong><span>Revisa Fases, Diff y Diseño desde la tarea.</span></li></ol>
  {:else}<div class="acciones"><button class="primario" onclick={() => modalTarea = true}>Nueva tarea</button><button onclick={() => modalProyecto = true}>Añadir proyecto</button></div><section class="proyectos" aria-label="Proyectos">{#each proyectos.lista as p (p.id)}<button onclick={() => irProyecto(p.id)}><strong>{p.nombre}</strong><span>{tareas.filter((t) => t.proyecto.id === p.id).length} tareas</span><small>{p.estadoTexto}</small></button>{/each}</section>{/if}
</main>
<ModalCrearProyecto abierto={modalProyecto} alCerrar={() => modalProyecto = false} />
<NuevaTarea abierto={modalTarea} alCerrar={() => modalTarea = false} />
<style>
  .inicio{min-height:100vh;padding:90px 32px 48px 292px}.inicio header{max-width:680px}.inicio h1{margin:0 0 9px;font-size:clamp(30px,4vw,44px)}.inicio header p{color:var(--tx-2);font-size:14px;line-height:1.5}.guia{list-style:none;padding:0;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:13px;max-width:900px;margin:30px 0}.guia li{display:grid;align-content:start;gap:9px;min-height:170px;padding:18px;background:var(--bloque);border:1px solid var(--line);border-radius:13px}.guia li:first-child{border-color:var(--lima)}.guia span,.proyectos small{color:var(--tx-2);font-size:13px}.guia button{justify-self:start}.acciones{display:flex;gap:10px;margin:28px 0 16px}.acciones button,.guia button{padding:10px 14px;background:var(--bloque);border:1px solid var(--line);border-radius:9px;font-weight:700}.acciones .primario,.guia .primario{background:var(--lima);color:#0b2414;border-color:var(--lima)}.proyectos{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:12px}.proyectos button{display:grid;gap:8px;padding:17px;text-align:left;background:var(--bloque);border:1px solid var(--line);border-radius:12px}.proyectos button:hover{border-color:var(--lima)}.proyectos span{font-size:12px;color:var(--ac)}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@media(max-width:720px){.inicio{padding:86px 16px 32px}.guia{grid-template-columns:1fr}.guia li{min-height:0}}
  @media(max-width:600px){.inicio{padding-top:108px}}
</style>
