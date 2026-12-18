<script lang="ts">
  import { cargarTareas } from '$lib/estado/tareas.svelte';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { falloTrazaLegible } from './textoHumanoModelo';

  let { objetivo, fase, reintento = false, deshabilitado = false }: {
    objetivo: string;
    fase: string;
    reintento?: boolean;
    deshabilitado?: boolean;
  } = $props();

  let texto = $state('');
  let rutas = $state('');
  let abierto = $state(false);
  let ocupado = $state(false);
  let error = $state('');

  async function guardar(evento: SubmitEvent) {
    evento.preventDefault();
    if (ocupado || deshabilitado || !texto.trim()) return;
    ocupado = true;
    error = '';
    try {
      const alcance = rutas.split(/\r?\n/).map(ruta => ruta.trim()).filter(Boolean);
      await servicioObjetivos.guardarAjusteYContinuar(objetivo, fase, {
        texto: texto.trim(), ...(alcance.length ? { alcance } : {}),
      }, reintento);
      texto = '';
      rutas = '';
      abierto = false;
      await cargarTareas(true);
    } catch (e) {
      error = falloTrazaLegible(e instanceof Error ? e.message : String(e));
      abierto = true;
    } finally {
      ocupado = false;
    }
  }
</script>

<details use:plegable bind:open={abierto}>
  <summary>Ajuste para el próximo intento</summary>
  <form onsubmit={guardar} aria-busy={ocupado}>
    <label>
      Indicaciones
      <textarea bind:value={texto} rows="3" required disabled={ocupado || deshabilitado}></textarea>
    </label>
    <label>
      Nuevo alcance de escritura (opcional, una ruta por línea)
      <textarea bind:value={rutas} rows="2" disabled={ocupado || deshabilitado}></textarea>
    </label>
    <small>Si indicas rutas, reemplazan el alcance anterior. Continuar puede usar cuota.</small>
    <button type="submit" class="control-vista primaria-vista" use:relleno disabled={ocupado || deshabilitado || !texto.trim()}>
      Guardar y continuar
    </button>
    {#if error}<p role="alert">{error}</p>{/if}
  </form>
</details>

<style>
  details { margin-block: 6px; }
  summary { cursor: pointer; }
  form, label { display: grid; gap: 6px; }
  form { margin-block: 8px; }
  textarea { box-sizing: border-box; width: 100%; resize: vertical; font: inherit; color: var(--txt); background: var(--atnf); border: 1px solid var(--linea2); border-radius: var(--r-panel); padding: 6px 8px; }
  small { color: var(--txt2); }
  button { justify-self: start; }
  p { color: var(--rojo); margin: 0; overflow-wrap: anywhere; }
</style>
