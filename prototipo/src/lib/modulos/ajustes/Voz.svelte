<script lang="ts">
  import { guardarModeloVoz, modeloVozGuardado, vozEstado } from '$lib/ui/voz/servicioVoz';
  import type { ModeloVoz } from '$lib/ui/voz/dictadoModelo';
  import PantallaAjuste from './PantallaAjuste.svelte';
  import LineaAjuste from './LineaAjuste.svelte';
  import SelectorAjuste from './SelectorAjuste.svelte';
  import Camino from './dibujo/Camino.svelte';
  import Onda from './Onda.svelte';

  let modelo = $state(modeloVozGuardado());
  let estado = $state<Awaited<ReturnType<typeof vozEstado>>>();
  let errorLectura = $state(''), errorGuardado = $state('');
  let revision = $state(0);
  $effect(() => {
    const consulta = modelo;
    revision;
    let vigente = true;
    estado = undefined;
    errorLectura = '';
    void vozEstado(consulta).then(valor => { if (vigente) estado = valor; })
      .catch(() => { if (vigente) errorLectura = 'No se pudo leer el estado del modelo en esta compu.'; });
    return () => { vigente = false; };
  });

  function cambiar(elegido: ModeloVoz) {
    try {
      guardarModeloVoz(elegido);
      modelo = elegido;
      errorGuardado = '';
    } catch { errorGuardado = 'No se pudo guardar el ajuste de voz en esta compu.'; }
  }
  const falta = $derived(estado?.instalado === false);
  const situacion = $derived(errorLectura ? 'Sin comprobar' : !estado ? 'Comprobando…' : falta ? 'Sin descargar' : 'Instalado');
</script>

{#snippet dibujo(ancho: number)}
  <div class="paso" class:chico={ancho < 560}>
    <div class="onda"><Onda fina={modelo === 'preciso'} apagada={falta || !!errorLectura} />
      <div class="segundos" aria-hidden="true">{#each [0, 20, 40, 60] as s (s)}<span>{s} s</span>{/each}</div></div>
    {#if ancho >= 560}
      {@const libre = Math.round(ancho * .4) - 14}
      <div class="salida">
        <svg width={libre} height="200" aria-hidden="true"><Camino puntos={[[6, 104], [38, 104], [62, 72], [libre - 10, 72]]} tono={falta || errorLectura ? 'quieto' : 'luz'} retraso={.9} /></svg>
        <p><strong>{falta ? 'Falta el modelo' : 'Tu texto'}</strong><span>{falta ? 'Se descarga al usar el micrófono' : 'Se queda en esta compu'}</span></p>
      </div>
    {/if}
  </div>
{/snippet}

<PantallaAjuste titulo={falta ? 'Falta descargar el modelo' : 'Quimera te escucha'} {dibujo}
  detalle={falta ? 'Te lo va a ofrecer la primera vez que usés el micrófono.' : 'Lo que decís se transcribe en esta compu.'}
  encabezado="Micrófono" estado={`${modelo === 'preciso' ? 'Preciso' : 'Rápido'} · ${situacion.toLowerCase()}`}
  datos={[['Idioma', 'Español'], ['Espacio', modelo === 'preciso' ? '190 MB' : '60 MB'], ['Máximo', '60 segundos']]}>
  {#snippet acciones()}
    <SelectorAjuste etiqueta="Modelo de transcripción" valor={modelo} opciones={[['preciso', 'Preciso'], ['rapido', 'Rápido']]} elegir={cambiar} />
  {/snippet}
  <LineaAjuste titulo={modelo === 'preciso' ? 'Preciso' : 'Rápido'} detalle={modelo === 'preciso' ? 'Capta más detalle y tarda un poco más.' : 'Contesta antes y se le escapan más detalles.'}>
    {#snippet control()}<span class="aj-valor" role="status">{situacion}</span>{/snippet}
    {#if errorLectura}<p class="aj-aviso mal" role="alert">{errorLectura} <button type="button" class="aj-b" onclick={() => revision++}>Reintentar</button></p>{/if}
    {#if errorGuardado}<p class="aj-aviso mal" role="alert">{errorGuardado}</p>{/if}
  </LineaAjuste>
  <LineaAjuste titulo="Dónde se usa" detalle="En Conversar y en Coordinar. Podés corregir el texto antes de enviarlo." />
</PantallaAjuste>

<style>
  .paso { display:grid; grid-template-columns:minmax(0,3fr) minmax(0,2fr); gap:14px; }
  .paso.chico { grid-template-columns:minmax(0,1fr); }
  .segundos { display:flex; justify-content:space-between; margin-top:6px; padding-top:8px; font-size:13px; color:var(--txt2); background:repeating-linear-gradient(90deg,var(--aj-hilo) 0 1px,transparent 1px 18px) 0 0/100% 6px no-repeat; }
  .salida { position:relative; }
  svg { display:block; overflow:visible; }
  .salida p { position:absolute; left:76px; top:32px; right:0; display:flex; flex-direction:column; gap:28px; margin:0; }
  .salida strong { font-size:18px; font-weight:600; line-height:26px; }
  .salida span { font-size:15px; color:var(--txt2); }
</style>
