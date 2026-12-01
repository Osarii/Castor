<script lang="ts">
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

<div class="acciones">
  <button disabled={ocupado} onclick={() => ejecutar(() => cargar(repo))}>{ocupado ? 'Cargando…' : 'Actualizar'}</button>
  {#if memoria}<button disabled={ocupado} onclick={() => ejecutar(() => activar(repo, !memoria?.activo))}>{memoria.activo ? 'Desactivar memoria' : 'Activar memoria'}</button>{/if}
</div>
{#if error}<p role="alert">{error}</p>{/if}
{#if memoria}
  <p role="status">{memoria.activo ? 'Memoria activa: las próximas invocaciones reciben las notas relacionadas.' : 'Memoria desactivada: las notas guardadas se conservan y no se entregan a los agentes.'}</p>
  <p class="ayuda">Solo información, nunca órdenes. Las notas se recogen al terminar cada tarea. Las notas de tipo pregunta no pausan; para pedir ayuda y esperar, el agente escribe .quimera/pregunta.md.</p>
  <p class="ayuda">Con la memoria activa, los fallos de implementación, pruebas y auditoría dejan lecciones automáticas, sin consultar modelos. Se comparten con el reintento y las tareas relacionadas y caducan a los 30 días.</p>
  <div class="filtros">
    <label>Buscar en las notas<input type="search" bind:value={busqueda} placeholder="Texto, tarea o archivo" /></label>
    <label>Tipo<select bind:value={tipo}><option value="">Todos</option>{#each tipos as t}<option value={t}>{etiquetas[t]}</option>{/each}</select></label>
  </div>
  <p class="ayuda">{notas.length} de {memoria.notas.length} notas · Hasta 200 por proyecto</p>
  {#if !notas.length}<p>No hay notas{memoria.notas.length ? ' que coincidan con estos filtros' : ' guardadas'}. {memoria.activo && !memoria.notas.length ? 'Aparecerán cuando un agente las deje en su copia de trabajo.' : ''}</p>{/if}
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
{/if}

<style>
  p { margin:0;line-height:1.5;overflow-wrap:anywhere; }
  .ayuda { color:var(--txt2);font-size:var(--f-sec); }
  .acciones,.filtros { display:flex;gap:10px;flex-wrap:wrap;align-items:center; }
  label { display:grid;gap:6px;flex:1;min-width:10rem;font-size:var(--f-sec);color:var(--txt2); }
  input,select,button { font:inherit;color:var(--txt);background:var(--campo);border:1px solid var(--linea2);border-radius:var(--r-control);min-height:2.75rem;padding:8px 12px;max-width:100%; }
  input,select { width:100%;min-width:0;box-sizing:border-box; }
  button { cursor:pointer; }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.6;cursor:default; }
  :is(input,select,button):focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  ul { list-style:none;padding:0;margin:0; }
  li { display:grid;gap:10px;padding:20px 0;border-top:1px solid var(--linea); }
  h3 { font-size:var(--f-base);margin:0; }
  .texto { white-space:pre-wrap;max-width:72ch; }
</style>
