<script lang="ts">
  import type { Snippet } from 'svelte';
  import Tarjeta from './Tarjeta.svelte';
  let { nombre, activo, detalle, revision, deshabilitado = false, alternar, accion }: {
    nombre: string; activo: boolean; detalle: string; revision?: string; deshabilitado?: boolean;
    alternar?: () => void; accion?: Snippet;
  } = $props();
</script>

<Tarjeta>
  <div class="estado">
    <div>
      <h3>{#if accion}<i class="punto" class:activo aria-hidden="true"></i>{/if}{nombre}</h3>
      <p>{detalle}</p>
      {#if revision}<small>{revision}</small>{/if}
    </div>
    {#if alternar}
      <button type="button" class="b control-vista interruptor" role="switch" aria-checked={activo} aria-label={nombre}
        disabled={deshabilitado} onclick={alternar}>
        <span class="pista" aria-hidden="true"></span><span aria-hidden="true">{activo ? 'Activo' : 'Inactivo'}</span>
      </button>
    {:else}
      {@render accion?.()}
    {/if}
  </div>
</Tarjeta>

<style>
  .estado { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:8px 16px; }
  h3,p { margin:0; }
  h3 { font-size:var(--f-base); }
  .punto { display:inline-block; width:7px; height:7px; border-radius:50%; margin-inline-end:7px; background:var(--txt3); }
  .punto.activo { background:var(--txt2); }
  p,small { color:var(--txt2); font-size:var(--f-sec); }
  .pista { display:flex; align-items:center; width:28px; height:16px; border:1px solid var(--linea2); border-radius:10px; padding:2px; background:var(--campo); }
  .pista::before { content:''; display:block; width:10px; height:10px; border-radius:50%; background:var(--txt3); }
  [aria-checked='true'] .pista { justify-content:end; border-color:var(--acento-texto); }
  [aria-checked='true'] .pista::before { background:var(--acento-texto); }
</style>
