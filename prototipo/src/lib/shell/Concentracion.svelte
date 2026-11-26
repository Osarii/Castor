<script lang="ts">
  import { onDestroy } from 'svelte';
  let minutos = $state(20);
  let restante = $state(20 * 60);
  let activa = $state(false);
  let terminada = $state(false);
  let fin = 0;
  let reloj: ReturnType<typeof setInterval> | undefined;
  const tiempo = $derived(`${String(Math.floor(restante / 60)).padStart(2,'0')}:${String(restante % 60).padStart(2,'0')}`);
  function detener() { clearInterval(reloj); reloj = undefined; activa = false; }
  function actualizar() {
    restante = Math.max(0, Math.ceil((fin - Date.now()) / 1000));
    if (!restante) { detener(); terminada = true; }
  }
  function iniciar() {
    if (!restante) restante = minutos * 60;
    fin = Date.now() + restante * 1000; terminada = false; activa = true;
    reloj = setInterval(actualizar,1000);
  }
  function pausar() { actualizar(); detener(); }
  function reiniciar() { detener(); terminada = false; restante = minutos * 60; }
  onDestroy(detener);
</script>

<section class="concentracion">
  <h1>Concentración</h1>
  <p>Reserva un momento para tu trabajo. El temporizador continúa si minimizas este panel.</p>
  <label>Duración<select bind:value={minutos} disabled={activa} onchange={(e) => { minutos = Number(e.currentTarget.value); reiniciar(); }}><option value={5}>5 minutos</option><option value={20}>20 minutos</option><option value={25}>25 minutos</option><option value={45}>45 minutos</option></select></label>
  <p class="tiempo" aria-label="Tiempo restante">{tiempo}</p>
  <p role="status">{terminada ? 'Sesión completada. Puedes tomar un descanso.' : activa ? 'Sesión en curso' : 'Temporizador en pausa'}</p>
  <div class="acciones"><button class="b primario" onclick={() => activa ? pausar() : iniciar()}>{activa ? 'Pausar sesión' : 'Iniciar sesión de concentración'}</button><button class="b" onclick={reiniciar}>Reiniciar</button></div>
</section>

<style>
  .concentracion { display:grid; gap:18px; padding:10px; }
  h1 { margin:0; font-size:1.25rem; }
  p { margin:0; color:var(--txt2); font-size:.8125rem; line-height:1.6; }
  label { display:flex; align-items:center; flex-wrap:wrap; gap:10px; font-size:.8125rem; }
  select { border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); padding:7px; }
  .tiempo { font:600 clamp(2.5rem,8vw,4rem)/1.2 var(--mono); letter-spacing:-.06em; color:var(--txt); text-align:center; padding:20px 0; }
  .acciones { display:flex; flex-wrap:wrap; gap:8px; }
  .acciones .b { height:auto; min-height:36px; white-space:normal; padding-block:8px; }
</style>
