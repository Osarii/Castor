<script lang="ts">
  import { propuesta, crearDesdePropuesta, abrirEnLienzo } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  // «Llegó la transcripción»: Castor ya preparó el proyecto; el FDE solo pulsa Crear.
  const p = $derived(propuesta.datos);
</script>

{#if p}
  <div class="blq b-nuevo" class:creado={propuesta.fase === 'creada'}>
    <div class="cab">
      <span class="ico"><Icono nombre="onda" /></span>
      <div><h2>Llegó la transcripción de {p.transcripcion}</h2><span class="mono">{p.cuando}</span></div>
      <span class="tag mono">CASTOR YA LO PREPARÓ</span>
    </div>
    <div class="cuerpo">
      <dl class="datos">
        {#each p.datos as d (d.paso)}
          <div class:hecho={propuesta.pasosHechos.includes(d.paso)}>
            <Icono nombre="check" clase="ok" />
            <dt>{d.dt}</dt>
            <dd class:al={d.alerta}>{d.dd}<small>{d.nota}</small></dd>
          </div>
        {/each}
      </dl>
      <div class="acc">
        {#if propuesta.fase === 'creada'}
          <div class="hecho-msg">
            <b><Icono nombre="check" />Proyecto creado</b>
            <span>Ya está en tu lienzo y en la barra de proyectos.</span>
            {#if propuesta.aviso}<span class="nota" role="status">{propuesta.aviso}</span>{/if}
            <button class="btn btn-pri" onclick={() => abrirEnLienzo(p.proyecto.id)}>Abrir en el lienzo<Icono nombre="sig" /></button>
          </div>
        {:else}
          <button class="btn btn-pri" disabled={propuesta.fase === 'creando'} onclick={crearDesdePropuesta}>
            <Icono nombre="mas" />{propuesta.fase === 'creando' ? 'Creando…' : 'Crear proyecto'}
          </button>
          {#if propuesta.error}
            <div class="err-msg" role="alert">
              <Icono nombre="alerta" />
              <span>{propuesta.error}</span>
            </div>
          {/if}
          <span class="nota">Se crea con la entrevista y los requisitos ya conectados en el lienzo. No tienes que llenar nada.</span>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .b-nuevo { grid-column: span 12; box-shadow: var(--sombra-blq), 0 0 0 1.5px var(--pri); transition: box-shadow 0.5s; container-type: inline-size; }
  .b-nuevo.creado { box-shadow: var(--sombra-blq), 0 0 0 1px var(--line); }
  .cab { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }
  .cab h2 { font-size: 17px; letter-spacing: -0.02em; }
  .cab .mono { color: var(--tx-3); }
  .ico { width: 38px; height: 38px; border-radius: 11px; background: var(--pri); color: var(--sobre-pri); display: grid; place-items: center; flex: none; }
  .tag { margin-left: auto; padding: 5px 9px; border-radius: 8px; background: var(--sel); color: var(--pri); }
  .cuerpo { display: grid; grid-template-columns: minmax(0, 1fr) 250px; gap: 20px; align-items: end; }
  .datos { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; margin: 0; }
  .datos > div { position: relative; background: var(--bloque-2); border-radius: 13px; padding: 11px 13px; }
  dt { font: 500 11px var(--mono); letter-spacing: 0.05em; text-transform: uppercase; color: var(--tx-3); }
  dd { margin: 5px 0 0; font-weight: 600; font-size: 14px; }
  dd small { display: block; font-weight: 400; color: var(--tx-2); font-size: 12.5px; margin-top: 4px; line-height: 1.4; }
  dd.al { color: var(--ambar); }
  .datos :global(.ok) {
    position: absolute; right: 10px; top: 10px; width: 16px; height: 16px; color: var(--ok);
    opacity: 0; transform: scale(0.3) rotate(-30deg); transition: opacity 0.2s, transform 0.45s var(--e-res);
  }
  .hecho :global(.ok) { opacity: 1; transform: none; }
  .hecho { animation: paso 0.5s var(--e-out); }
  @keyframes paso { 30% { background: color-mix(in srgb, var(--ok) 18%, transparent); } }
  .acc { display: flex; flex-direction: column; gap: 10px; align-items: flex-start; }
  .err-msg { display: flex; align-items: center; gap: 6px; color: #d9776f; font-size: 13px; }
  .err-msg :global(.ic) { width: 14px; height: 14px; flex: none; }
  .nota { font-size: 12.5px; color: var(--tx-3); line-height: 1.4; }
  .hecho-msg { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; animation: entra 0.5s var(--e-res); }
  .hecho-msg b { display: flex; gap: 6px; align-items: center; color: var(--ok); font-size: 15px; }
  .hecho-msg span { color: var(--tx-2); font-size: 13px; }
  .hecho-msg .btn { margin-top: 4px; }
  /* Ventana estrecha: datos en 2 columnas y la acción debajo (no partir palabras) */
  @container (max-width: 980px) {
    .cuerpo { grid-template-columns: 1fr; }
    .datos { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .acc { flex-direction: row; align-items: center; gap: 14px; }
  }
</style>
