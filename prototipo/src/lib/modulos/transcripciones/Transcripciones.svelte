<script lang="ts">
  import { onMount } from 'svelte';
  import { servicios } from '$lib/servicios';
  import type { Turno } from '$lib/tipos';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import Ondas from '$lib/ui/Ondas.svelte';
  import Conversacion from './Conversacion.svelte';

  let turnos = $state<Turno[]>([]);
  onMount(async () => { turnos = await servicios.obtenerTranscripcion('ferreteria-16nov'); });
</script>

<div class="tablero">
  <h1>Transcripciones</h1>
  <p class="sub">Cuando llega una entrevista, Castor prepara el proyecto por ti.</p>
  <div class="nueva"><Propuesta /></div>

  <h2 class="tit">Sesión inicial · Ferretería El Roble <span class="mono">16 NOV · 42 MIN · 2 CONTRADICCIONES</span></h2>
  <div class="tr">
    <Conversacion {turnos} />
    <div class="lado">
      <div class="blq">
        <div class="blq-cab"><h2>Pistas</h2></div>
        <div class="p"><span class="mono">FDE</span><Ondas pista="fde" semilla={7} n={40} /></div>
        <div class="p"><span class="mono">EMPRESARIO</span><Ondas pista="emp" semilla={13} n={40} /></div>
      </div>
      <div class="blq">
        <div class="blq-cab"><h2>Contradicción</h2><span class="mono abierta">ABIERTA</span></div>
        <p class="pregunta">¿El Excel se actualiza el viernes (03:12) o el miércoles (14:40)?</p>
        <div class="acc"><button class="btn">Vale viernes</button><button class="btn">Vale miércoles</button><button class="btn btn-pri">Preguntar hoy</button></div>
      </div>
    </div>
  </div>
</div>

<style>
  .nueva { margin-top: 28px; }
  .tit { margin: 32px 0 12px; font-size: 18px; display: flex; align-items: baseline; gap: 12px; }
  .tit .mono { color: var(--tx-3); font-weight: 400; }
  .tr { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; }
  .lado { display: flex; flex-direction: column; gap: 12px; }
  .p { display: grid; grid-template-columns: 90px 1fr; gap: 10px; align-items: center; margin-bottom: 8px; }
  .p .mono { color: var(--tx-3); letter-spacing: 0.04em; }
  .abierta { color: var(--ambar) !important; }
  .pregunta { margin: 0 0 12px; color: var(--tx-2); }
  .acc { display: flex; gap: 6px; flex-wrap: wrap; }
</style>
