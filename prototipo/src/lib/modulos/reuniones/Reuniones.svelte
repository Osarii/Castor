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
  .reus{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,270px),1fr));gap:12px;margin-top:24px}.reu{min-width:0;background:var(--superficie);border:1px solid var(--borde);border-radius:10px;padding:18px;display:flex;flex-direction:column;gap:7px}.h{font:650 26px/1.15 var(--sans);letter-spacing:-.02em}.d{color:var(--texto-secundario)}.reu b{font-weight:650;font-size:15px;margin-top:4px}.det{color:var(--texto-secundario)}.reu .btn{margin-top:10px;align-self:flex-start}.reu.ahora{background:var(--marca-bosque);color:var(--marca-crema);border-color:var(--marca-bosque)}.reu.ahora .d,.reu.ahora .det{color:#d2dfd3}.vacio-r{color:var(--texto-secundario);grid-column:1/-1}.transcripcion{grid-column:1/-1;min-width:0;padding-top:16px}.aviso-error-reu{display:flex;align-items:center;gap:14px;margin-top:24px;padding:16px 18px;border-radius:10px;background:var(--superficie);border:1px solid var(--error)}.aviso-error-reu :global(.ic){width:22px;height:22px;color:var(--error);flex:none}.info-error{flex:1;min-width:0}.info-error b{display:block;font-size:15px;color:var(--texto);margin:0 0 4px}.info-error p{margin:0;font-size:13px;color:var(--texto-secundario)}.btn-reintentar{display:inline-flex;align-items:center;gap:7px;min-height:38px;padding:7px 12px;border-radius:8px;background:var(--superficie-secundaria);color:var(--texto);font-size:13px;font-weight:600}.btn-reintentar:disabled{opacity:.6;cursor:not-allowed}.btn-reintentar :global(.ic){width:16px;height:16px}@media(max-width:600px){.aviso-error-reu{align-items:flex-start;flex-wrap:wrap}.btn-reintentar{margin-left:34px}}
</style>
