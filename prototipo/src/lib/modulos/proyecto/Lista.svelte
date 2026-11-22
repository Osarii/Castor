<script lang="ts">
  import { onMount } from 'svelte';
  import { nav, proyectos, trabajos, cargarTrabajos, irProyecto, crearProyectoPropio, enlazarProyectoConTrabajo } from '$lib/estado';
  let creando = $state<string | null>(null);
  let error = $state<string | null>(null);
  const sinProyecto = $derived(trabajos.lista.filter((t) => !proyectos.lista.some((p) => p.trabajo_id === t.id)));
  onMount(() => { void cargarTrabajos(); });
  async function convertir(trabajoId: string) {
    const trabajo = trabajos.lista.find((t) => t.id === trabajoId);
    if (!trabajo || creando) return;
    creando = trabajoId;
    error = null;
    try {
      const candidatos = proyectos.lista.filter((p) => !p.trabajo_id && p.nombre.trim().toLocaleLowerCase('es') === trabajo.titulo.trim().toLocaleLowerCase('es'));
      const proyecto = candidatos.length === 1 ? candidatos[0] : await crearProyectoPropio({ nombre: trabajo.titulo });
      const fallo = await enlazarProyectoConTrabajo(proyecto.id, trabajo.id);
      if (fallo) throw new Error(fallo);
      irProyecto(proyecto.id, 'fases');
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { creando = null; }
  }
</script>
<main class="tablero lista-proyectos"><header><h1>Proyectos</h1><p class="sub">Cada proyecto reúne el plan, las fases y el trabajo de los agentes.</p><button class="cambiar" onclick={() => nav.vistaProyectos = 'lienzo'}>Ver como lienzo</button></header>
  {#if error}<p role="alert">No se pudo crear o enlazar el proyecto: {error}</p>{/if}
  <section class="tarjetas" aria-label="Proyectos">
    {#each proyectos.lista as p}<button class="tarjeta" onclick={() => irProyecto(p.id)}><span class="monograma" style:background={p.color}>{p.iniciales}</span><strong>{p.nombre}</strong><small>{p.estadoTexto}</small></button>{:else}<p>No hay proyectos todavía. Usa el botón «+» de la barra lateral para crear uno.</p>{/each}
  </section>
  {#if sinProyecto.length}<section class="pendientes"><h2>Trabajos por convertir en proyecto</h2><p>Estos trabajos todavía no tienen un proyecto. Crea uno para reunir sus fases y agentes.</p>{#each sinProyecto as t}<div><span><strong>{t.titulo}</strong><small>{t.estadoDb ?? t.estado}</small></span><button disabled={!!creando} onclick={() => void convertir(t.id)}>{creando === t.id ? 'Creando…' : 'Crear proyecto de este trabajo'}</button></div>{/each}</section>{/if}
</main>
<style>
  .lista-proyectos{display:grid;align-content:start;gap:24px}.lista-proyectos header{display:grid;justify-items:start;gap:8px}.cambiar{color:var(--ac);text-decoration:underline;text-underline-offset:3px;margin-top:8px}.tarjetas{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:12px}.tarjeta{display:grid;justify-items:start;gap:8px;text-align:left;padding:18px;background:var(--bloque);border:1px solid var(--line);border-radius:13px}.tarjeta:hover{border-color:var(--lima)}.monograma{display:grid;place-items:center;width:36px;height:36px;border-radius:9px;color:#0b2414;font-weight:700}.tarjeta small,.pendientes small{color:var(--tx-2)}.pendientes{background:var(--bloque);border-radius:13px;padding:20px}.pendientes h2{font-size:18px}.pendientes p{color:var(--tx-2)}.pendientes div{display:flex;align-items:center;justify-content:space-between;gap:12px;border-top:1px solid var(--line);padding:12px 0}.pendientes span{display:grid;gap:4px}.pendientes button{background:var(--lima);color:#0b2414;border-radius:9px;padding:9px 12px;font-weight:700}.pendientes button:disabled{opacity:.5}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}@media(max-width:720px){.pendientes div{align-items:flex-start;flex-direction:column}}
</style>
