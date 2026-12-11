<script lang="ts">
  import { RegistroActividad } from './actividadVisibleModelo';
  import DetalleTecnico from './DetalleTecnico.svelte';
  let { modelo, revision }: { modelo: RegistroActividad; revision: number } = $props();
  let fin = $state<number>();
  let abiertas = $state<Record<string, boolean>>({});
  let ocurrencia = $state<Record<string, number>>({});
  const pagina = $derived.by(() => { void revision; return modelo.pagina(fin); });
</script>

<section aria-label="Registro completo de actividad">
  <div class="barra">
    <span>Registros {pagina.desde + 1} a {pagina.hasta} de {pagina.total} grupos</span>
    <button class="control-vista" disabled={!pagina.desde} onclick={() => fin = pagina.desde}>Ver anteriores</button>
    <button class="control-vista" disabled={fin === undefined} onclick={() => fin = pagina.hasta + 60 >= pagina.total ? undefined : pagina.hasta + 60}>Ver siguientes</button>
  </div>
  <ol>
    {#each pagina.grupos as grupo (grupo.id)}
      {@const paso = grupo.eventos[ocurrencia[grupo.id] ?? grupo.eventos.length - 1]}
      <li>
        <button class="control-vista" aria-expanded={!!abiertas[grupo.id]} onclick={() => abiertas[grupo.id] = !abiertas[grupo.id]}>
          Ver registro · {paso.ruta ?? paso.titulo}{grupo.eventos.length > 1 ? ` · ${grupo.eventos.length} repeticiones` : ''}
        </button>
        {#if abiertas[grupo.id]}
          {#if grupo.eventos.length > 1}
            <label>Ocurrencia <input type="number" required min="1" max={grupo.eventos.length} step="1"
              value={(ocurrencia[grupo.id] ?? grupo.eventos.length - 1) + 1}
              onchange={e => { if (e.currentTarget.validity.valid) ocurrencia[grupo.id] = e.currentTarget.valueAsNumber - 1; }} /> de {grupo.eventos.length}</label>
          {/if}
          <DetalleTecnico texto={JSON.stringify(paso, null, 2)} abierto />
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .barra { display:flex; align-items:center; flex-wrap:wrap; gap:8px; margin-block:8px; color:var(--txt2); }
  ol { margin:0; padding-left:24px; }
  li { padding-block:3px; overflow-wrap:anywhere; }
  input { width:80px; background:var(--campo); color:var(--txt); }
</style>
