<script lang="ts">
  import { onMount } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import type { Caso } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';
  import SinCaso from './SinCaso.svelte';

  let consulta = $state('');
  let recientes = $state<Caso[]>([]);
  let resultados = $state<Caso[] | null>(null); // null = sin búsqueda
  let turno = 0;

  onMount(async () => { recientes = await servicios.recientesCastor(); });

  // Búsqueda reactiva; descarta respuestas viejas si se sigue escribiendo
  $effect(() => {
    const q = consulta.trim();
    const mio = ++turno;
    if (!q) { resultados = null; return; }
    servicios.buscarCasos(q).then((r) => { if (mio === turno) resultados = r; });
  });

  const lista = $derived(resultados ?? recientes);
  const formato = (n: number) => n.toFixed(2).replace('.', ',');
  const sugerencias: string[] = [];
</script>

<div class="tablero">
  <h1>Castor <span>· biblioteca privada</span></h1>
  {#if !enTauri()}
    <p class="sub">Disponible en la app de escritorio de Castor.</p>
  {:else}
    <div class="hero">
      <label class="bus">
        <Icono nombre="buscar" />
        <input bind:value={consulta} placeholder="¿Qué problema tiene el cliente?" aria-label="Buscar en Castor" />
      </label>
      <div class="stat"><b>{recientes.length}</b><span>casos recientes, solo visibles para ti</span></div>
    </div>
    <div class="prueba">
      Sugerencias:
      {#each sugerencias as s (s)}<button onclick={() => (consulta = s)}>{s}</button>{/each}
      <span class="mono cuenta">{resultados ? `${resultados.length} ${resultados.length === 1 ? 'caso' : 'casos'}` : 'RECIENTES'}</span>
    </div>
  {/if}

  {#if resultados && resultados.length === 0}
    <SinCaso consulta={consulta.trim()} />
  {:else}
    <div class="res">
      {#each lista as c (c.titulo)}
        <div class="caso">
          <span class="sim">{formato(c.sim)}</span>
          <span class="bar"><i style:width="{c.sim * 100}%"></i></span>
          <b>{c.titulo}</b>
          <span class="meta">{c.meta}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .hero{margin-top:24px;display:grid;grid-template-columns:minmax(0,1fr) 240px;gap:12px}.bus{display:flex;align-items:center;gap:12px;min-height:56px;padding:0 16px;border-radius:9px;background:var(--superficie);border:1px solid var(--borde);color:var(--texto-secundario)}.bus:focus-within{border-color:var(--foco);outline:2px solid var(--foco);outline-offset:2px}.bus :global(.ic){width:20px;height:20px}.bus input{flex:1;min-width:0;border:0;background:none;outline:0;font-size:17px;color:var(--texto)}.bus input::placeholder{color:var(--texto-terciario)}.stat{border-radius:9px;background:var(--marca-bosque);color:var(--marca-crema);padding:12px 16px;display:flex;align-items:center;gap:12px}.stat b{font:700 28px/1 var(--sans)}.stat span{font-size:13px;color:#e0ebdf;line-height:1.35}.prueba{display:flex;gap:7px;align-items:center;flex-wrap:wrap;margin:12px 0 20px;color:var(--texto-secundario);font-size:13px}.prueba button{min-height:34px;padding:5px 10px;border-radius:7px;background:var(--superficie-secundaria);color:var(--texto-secundario)}.prueba button:hover{color:var(--texto)}.cuenta{margin-left:auto}.res{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,260px),1fr));gap:12px}.caso{min-width:0;background:var(--superficie);border:1px solid var(--borde);border-radius:10px;padding:16px;display:flex;flex-direction:column;gap:7px}.sim{font:700 30px/1 var(--sans);color:var(--acento)}.bar{height:5px;border-radius:3px;background:var(--superficie-secundaria);overflow:hidden;margin:3px 0 6px}.bar i{display:block;height:100%;background:var(--marca-hoja)}.caso b{font-weight:650;font-size:15px;line-height:1.35}.meta{color:var(--texto-secundario);font-size:13px}@media(max-width:700px){.hero{grid-template-columns:1fr}.stat{min-height:56px}}
</style>
