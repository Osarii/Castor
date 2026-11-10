<script>
  import { onDestroy } from 'svelte';
  import { Button } from './ui/button';
  let { run, paso = $bindable(null) } = $props();
  let timer;
  let playing = $state(false);
  function stop() { clearInterval(timer); playing = false; }
  function play() {
    if (playing) return stop();
    paso = 0; playing = true;
    timer = setInterval(() => { if (paso >= run.fases.length - 1) stop(); else paso += 1; }, 1000);
  }
  onDestroy(stop);
</script>
<div class="run-timeline">
  <Button variant="outline" onclick={play} disabled={!run.fases.length}>{playing ? 'Pausar' : 'Reproducir'}</Button>
  <label for="run-position">{paso === null ? 'En vivo' : `Paso ${paso + 1}`} · {run.fases.length} eventos</label>
  <input id="run-position" type="range" min="0" max={Math.max(0,run.fases.length - 1)} value={paso ?? Math.max(0,run.fases.length - 1)} disabled={!run.fases.length} oninput={e => { stop(); paso = +e.currentTarget.value; }}/>
  <Button variant="ghost" onclick={() => { stop(); paso = null; }}>Volver al presente</Button>
</div>
