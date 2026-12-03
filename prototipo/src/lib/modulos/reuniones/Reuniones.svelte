<script lang="ts">
  import { suave, plegable } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import { reuniones, cargarReuniones } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import Propuesta from '../propuesta/Propuesta.svelte';
  import Transcripciones from '../transcripciones/Transcripciones.svelte';
  let sesionAbierta = $state<string | null>(null);

  onMount(async () => {
    if (!reuniones.cargado) {
      await cargarReuniones();
    }
  });
</script>

<section transition:suave|global={{ soloOpacidad:true }} class="vista-app">
  <header class="barra-vista">
    <h1>Reuniones</h1>
    <span class="sub">Llamadas transcritas en dos pistas</span>
    <div class="acciones"><button class="b fantasma solo-icono" aria-label="Actualizar" title="Actualizar" disabled={reuniones.cargando} onclick={() => void cargarReuniones()}><Icono nombre="girando" /></button></div>
  </header>
  <div class="cuerpo-vista">
  <Propuesta />
  {#if reuniones.error}
    <div transition:suave|global class="banda" role="alert">
      <Icono nombre="alerta" />
      <div class="tx"><strong>No se pudo conectar con el servidor de Quimera</strong><span>Revisa que el servidor local esté encendido y vuelve a intentar.</span>
        {#if reuniones.error.mensaje}<details use:plegable><summary>Ver detalle</summary><pre>{reuniones.error.mensaje}</pre></details>{/if}</div>
      <button type="button" class="b" onclick={() => void cargarReuniones()} disabled={reuniones.cargando}>{reuniones.cargando ? 'Reintentando…' : 'Reintentar'}</button>
    </div>
  {:else if !reuniones.cargado}
    <div class="esqueleto" role="status" aria-label="Cargando reuniones"><i></i><i></i><i></i></div>
  {:else if !reuniones.lista.length}
    <div class="vacio"><span class="circ"><Icono nombre="video" /></span><strong>Todavía no hay reuniones</strong><p>Aparecen aquí cuando el bot termina de transcribir una llamada.</p></div>
  {:else}
    <div class="filas filas-registros">
      {#each reuniones.lista as r, i (r.id ?? `${r.cuando}|${r.hora}|${i}`)}
        <div transition:suave={{ lista:reuniones.lista.length }} class="fila-lista" class:ahora={r.ahora}>
          <span class="dato cuando"><span>{r.cuando}</span><span>{r.hora}</span></span>
          <span class="t"><strong title={r.cliente}>{r.cliente}</strong><small title={r.detalle}>{r.detalle}</small></span>
          {#if r.id}<button class="b" aria-expanded={sesionAbierta === r.id} onclick={() => sesionAbierta = sesionAbierta === r.id ? null : (r.id ?? null)}>{sesionAbierta === r.id ? 'Ocultar transcripción' : 'Ver transcripción'}</button>{/if}
        </div>
        {#if r.id && sesionAbierta === r.id}<div class="transcripcion" transition:suave><Transcripciones sesionId={r.id} embebida /></div>{/if}
      {/each}
    </div>
  {/if}
  </div>
</section>

<style>
  :global(.panel-escritorio) > .vista-app { margin: -18px; height: auto; }
  .cuerpo-vista { display: grid; align-content: start; gap: 16px; }
  .cuando { display: grid; gap: 1px; }
  .cuando span:first-child { color: var(--txt3); font-size: var(--f-etiqueta); }
  .fila-lista { grid-template-columns: minmax(72px, auto) minmax(0, 1fr) auto; }
  .fila-lista.ahora { background: var(--sel); }
  .transcripcion { min-width: 0; padding: 8px 12px 16px; }
  .transcripcion + .fila-lista { border-top: 1px solid var(--linea); }
  .banda { flex-wrap: wrap; }

  @container ventana (max-width: 720px) {
    .vista-app { margin: -14px; height: calc(100% + 28px); }
    .barra-vista, .vista-app > .cuerpo-vista { padding-inline: 14px; }
    .fila-lista { grid-template-columns: auto minmax(0, 1fr); }
    .fila-lista .b { grid-column: 2; justify-self: start; max-width: 100%; white-space: normal; }
    .fila-lista .t strong, .fila-lista .t small { white-space: normal; overflow-wrap: anywhere; }
  }
  @media(pointer:coarse) { .acciones .solo-icono { width:44px; min-height:44px; } }
</style>
