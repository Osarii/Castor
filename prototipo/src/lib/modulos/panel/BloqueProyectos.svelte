<script lang="ts">
  import { duracionAccesible } from '$lib/estado/accesibilidad.svelte';
  import { flip } from 'svelte/animate';
  import { fly } from 'svelte/transition';
  import { proyectos, abrirEnLienzo, irSeccion, nav } from '$lib/estado';

  const ETAPAS = ['ENTREVISTA', 'REQUISITOS', 'SOLUCIÓN', 'LANZAMIENTO'];
  // Estado de cada columna a partir de cuántas etapas lleva el proyecto
  const celda = (pasos: number, k: number) =>
    k < pasos ? { clase: 'ok', texto: 'Hecha' } : k === pasos ? { clase: 'now', texto: 'En curso' } : { clase: '', texto: '—' };
</script>

<div class="blq proyectos">
  <div class="blq-cab"><h2>Proyectos</h2><button class="mono" onclick={() => { irSeccion('proyectos'); nav.vistaProyectos = 'lienzo'; }}>Abrir lienzo</button></div>
  <div class="carril cab"><span></span>{#each ETAPAS as e (e)}<span class="mono">{e}</span>{/each}</div>
  {#each proyectos.lista as p (p.id)}
    <div class="carril" animate:flip={{ duration: duracionAccesible(450) }} in:fly={{ y: -8, duration: duracionAccesible(500) }}>
      <button onclick={() => abrirEnLienzo(p.id)}>{p.nombre}<small>{p.nuevo ? 'recién creado' : p.estadoTexto}</small></button>
      {#each ETAPAS as e, k (e)}
        {@const c = celda(p.resumen.pasos, k)}
        <span class="fase {c.clase}">{c.texto}</span>
      {/each}
    </div>
  {/each}
</div>

<style>
  .proyectos { grid-column: span 12; }
  .carril { display: grid; grid-template-columns: 200px repeat(4, 1fr); gap: 6px; align-items: center; padding: 4px 0; }
  .cab .mono { color: var(--txt3); letter-spacing: 0.04em; }
  .carril button { text-align: left; font-weight: 600; }
  .carril button:hover { color: var(--pri); }
  small { display: block; color: var(--txt3); font-weight: 400; font-size: 0.75rem; }
  .fase { height: 30px; border-radius: 9px; background: var(--panel); display: flex; align-items: center; padding: 0 10px; font-size: 0.75rem; color: var(--txt3); }
  .fase.ok { background: rgba(124, 179, 66, 0.18); color: var(--pri); }
  .fase.now { background: var(--atnf); color: var(--atn); font-weight: 600; }
</style>
