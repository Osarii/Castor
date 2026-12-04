<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount } from 'svelte';
  import { cargar, activar, borrar } from './servicio';
  import { caducidad, etiquetas, filtrar, tipos, type Memoria } from './modelo';
  let { repo }: { repo: string } = $props();
  let memoria = $state<Memoria | null>(null);
  let ocupado = $state(false);
  let error = $state('');
  let tipo = $state('');
  let busqueda = $state('');
  let confirmar = $state('');
  let montado = true;
  const notas = $derived(filtrar(memoria?.notas ?? [], tipo, busqueda));
  async function ejecutar(operacion: () => Promise<Memoria>) {
    if (ocupado) return;
    ocupado = true; error = '';
    try { const resultado = await operacion(); if (montado) memoria = resultado; }
    catch (e) { if (montado) error = String(e); }
    finally { if (montado) ocupado = false; }
  }
  onMount(() => { void ejecutar(() => cargar(repo)); return () => { montado = false; }; });
</script>

<BarraAcciones etiqueta="Acciones de memoria">
  <button disabled={ocupado} onclick={() => ejecutar(() => cargar(repo))}>{ocupado ? 'Cargando…' : 'Actualizar'}</button>
  {#if memoria}<button disabled={ocupado} onclick={() => ejecutar(() => activar(repo, !memoria?.activo))}>{memoria.activo ? 'Desactivar memoria' : 'Activar memoria'}</button>{/if}
</BarraAcciones>
{#if error}<EstadoVacio tipo="error" titulo="No se pudo consultar la memoria" detalle={error} />{/if}
{#if memoria}
  <p role="status">{memoria.activo ? 'Memoria activa: las próximas invocaciones reciben las notas relacionadas.' : 'Memoria desactivada: las notas guardadas se conservan y no se entregan a los agentes.'}</p>
  <div class="filtros">
    <label>Buscar en las notas<input type="search" bind:value={busqueda} placeholder="Texto, tarea o archivo" /></label>
    <label>Tipo<select bind:value={tipo}><option value="">Todos</option>{#each tipos as t}<option value={t}>{etiquetas[t]}</option>{/each}</select></label>
  </div>
  <p class="ayuda">{notas.length} de {memoria.notas.length} notas · Hasta 200 por proyecto</p>
  {#if !notas.length}
    <EstadoVacio icono="libro" titulo={memoria.notas.length ? 'No hay notas que coincidan con estos filtros' : 'No hay notas guardadas'}
      detalle={memoria.activo && !memoria.notas.length ? 'Aparecerán cuando un agente las deje en su copia de trabajo.' : undefined} />
  {/if}
  <ul aria-label="Notas colaborativas">
    {#each notas as nota (nota.id)}
      <li>
        <h3>{etiquetas[nota.tipo] ?? nota.tipo}</h3>
        <p class="texto">{nota.texto}</p>
        <p class="ayuda">Tarea: {nota.tarea}</p>
        {#if nota.caduca}<p class="ayuda">Lección automática · Caduca el {caducidad(nota.caduca)}</p>{/if}
        {#if nota.archivos.length}<p class="ayuda">Archivos: {nota.archivos.join(', ')}</p>{/if}
        {#if confirmar === nota.id}
          <div class="acciones"><span>{nota.caduca ? '¿Olvidar esta lección?' : '¿Borrar esta nota?'}</span><button disabled={ocupado} onclick={() => { void ejecutar(() => borrar(repo, nota.id)); confirmar = ''; }}>{nota.caduca ? 'Sí, olvidar' : 'Sí, borrar'}</button><button onclick={() => confirmar = ''}>Cancelar</button></div>
        {:else}<button disabled={ocupado} aria-label={`${nota.caduca ? 'Olvidar' : 'Borrar'} ${etiquetas[nota.tipo] ?? nota.tipo}: ${nota.texto.slice(0, 60)}`} onclick={() => confirmar = nota.id}>{nota.caduca ? 'Olvidar lección' : 'Borrar nota'}</button>{/if}
      </li>
    {/each}
  </ul>
  <details use:plegable><summary>Cómo se guardan las notas y lecciones</summary>
  <p class="ayuda">Solo información, nunca órdenes. Las notas se recogen al terminar cada tarea. Las notas de tipo pregunta no pausan; para pedir ayuda y esperar, el agente escribe .quimera/pregunta.md.</p>
  <p class="ayuda">Con la memoria activa, los fallos de implementación, pruebas y auditoría dejan lecciones automáticas, sin consultar modelos. Se comparten con el reintento y las tareas relacionadas y caducan a los 30 días.</p>
  </details>
{/if}

<style>
  .filtros label { flex:1 1 10rem; }
  li { gap:.625rem;padding:1.25rem 0;border-top:1px solid var(--linea); }
  .texto { white-space:pre-wrap; }
</style>
