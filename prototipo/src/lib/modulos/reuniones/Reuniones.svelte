<script lang="ts">
  import { onMount } from 'svelte';
  import { reuniones, cargarReuniones } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import Transcripciones from '../transcripciones/Transcripciones.svelte';
  let sesionAbierta = $state<string | null>(null);

  onMount(async () => {
    if (!reuniones.cargado) {
      await cargarReuniones();
    }
  });
</script>

<div class="tablero">
  <h1>Reuniones</h1>
  <p class="sub">El bot graba cada llamada en dos pistas: la tuya y la del empresario.</p>

  {#if reuniones.error}
    <div class="aviso-error-reu" role="alert">
      <Icono nombre="alerta" />
      <div class="info-error">
        <b>No se pudo conectar con el servidor de Castor</b>
        <p>{reuniones.error.mensaje || 'No fue posible obtener el listado de reuniones.'}</p>
      </div>
      <button
        type="button"
        class="btn-reintentar"
        onclick={() => void cargarReuniones()}
        disabled={reuniones.cargando}
      >
        <Icono nombre="girando" />
        <span>{reuniones.cargando ? 'Reintentando…' : 'Reintentar'}</span>
      </button>
    </div>
  {:else}
    <div class="reus">
      {#each reuniones.lista as r, i (r.id ?? `${r.cuando}|${r.hora}|${i}`)}
        <div class="reu" class:ahora={r.ahora}>
          <span class="d mono">{r.cuando}</span>
          <span class="h">{r.hora}</span>
          <b>{r.cliente}</b>
          <span class="det">{r.detalle}</span>
          {#if r.id}<button class="btn" aria-expanded={sesionAbierta === r.id} onclick={() => sesionAbierta = sesionAbierta === r.id ? null : (r.id ?? null)}>{sesionAbierta === r.id ? 'Ocultar transcripción' : 'Ver transcripción'}</button>{/if}
          {#if r.id && sesionAbierta === r.id}<div class="transcripcion"><Transcripciones sesionId={r.id} embebida /></div>{/if}
        </div>
      {/each}
      {#if reuniones.cargado && !reuniones.lista.length}
        <p class="vacio-r">Aún no hay sesiones. Aparecen cuando el bot envía una llamada transcrita.</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .reus { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 28px; }
  .reu { background: var(--bloque); border-radius: var(--r-lg); padding: 18px; box-shadow: var(--sombra-blq), 0 0 0 1px var(--line); display: flex; flex-direction: column; gap: 6px; }
  .h { font: 700 34px/1 var(--sans); letter-spacing: -0.04em; }
  .d { color: var(--tx-3); letter-spacing: 0.04em; }
  b { font-weight: 600; font-size: 15px; margin-top: 8px; }
  .det { color: var(--tx-3); }
  .btn { margin-top: 12px; align-self: flex-start; }
  .reu.ahora { background: var(--destacado); color: var(--destacado-tx); }
  .reu.ahora .d, .reu.ahora .det { color: var(--destacado-2); }
  .vacio-r { color: var(--tx-3); grid-column: 1 / -1; }
  .transcripcion{grid-column:1/-1;min-width:0;padding-top:16px}
  @media(max-width:900px){.reus{grid-template-columns:1fr}}

  .aviso-error-reu {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 28px;
    padding: 16px 20px;
    border-radius: var(--r-lg, 16px);
    background: var(--bloque);
    border: 1px solid rgba(217, 119, 111, 0.4);
    box-shadow: var(--sombra-blq), 0 0 0 1px var(--line);
  }
  .aviso-error-reu :global(.ic) {
    width: 24px;
    height: 24px;
    color: #d9776f;
    flex: none;
  }
  .info-error {
    flex: 1;
    min-width: 0;
  }
  .info-error b {
    display: block;
    font-size: 14px;
    color: var(--tx);
    margin: 0 0 4px;
  }
  .info-error p {
    margin: 0;
    font-size: 12.5px;
    color: var(--tx-3);
  }
  .btn-reintentar {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 8px 14px;
    border-radius: 10px;
    background: var(--bloque-2);
    color: var(--tx);
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: background-color 0.2s;
  }
  .btn-reintentar:hover:not(:disabled) {
    background: var(--line-2);
  }
  .btn-reintentar:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
  .btn-reintentar :global(.ic) {
    width: 14px;
    height: 14px;
  }
</style>
