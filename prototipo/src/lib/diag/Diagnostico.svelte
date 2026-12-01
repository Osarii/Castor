<script lang="ts">
  import { onMount } from 'svelte';
  import { recorrerAcordeones, type FilaDiagnostico } from '$lib/modulos/diagnostico/servicio';
  import { fondo, estadoFondo } from '$lib/shell/fondos.svelte';
  import { describirEscenario, dimensionesImagen } from '$lib/modulos/diagnostico/escenario';

  let filas = $state<FilaDiagnostico[]>([]);
  let estado = $state('Listo para medir');
  let midiendo = $state(false);
  let controlador: AbortController | undefined;
  let escenario = $state('');
  onMount(() => () => controlador?.abort());
  function escenarioActual() {
    return JSON.stringify([fondo, innerWidth, innerHeight, devicePixelRatio, document.documentElement.dataset.theme,
      document.documentElement.dataset.tema, document.querySelector<HTMLElement>('.fondo-escritorio .imagen-fondo')?.style.getPropertyValue('--imagen')]);
  }

  async function iniciar() {
    controlador = new AbortController();
    filas = [];
    escenario = '';
    midiendo = true;
    estado = 'Midiendo los dos acordeones…';
    try {
      await import('$lib/shell/UsoIa.svelte');
      const original = escenarioActual();
      const registro = estadoFondo.registro;
      const estilo = document.querySelector<HTMLElement>('.fondo-escritorio .imagen-fondo')?.style.getPropertyValue('--imagen');
      const url: string = estilo ? JSON.parse(estilo.slice(4, -1)) : '';
      const dimensiones = await dimensionesImagen(url);
      escenario = describirEscenario(fondo, fondo.tipo === 'imagen' ? registro?.imagen.type ?? 'desconocido' : '', dimensiones,
        { ancho: innerWidth, alto: innerHeight }, devicePixelRatio, document.documentElement.dataset.theme ?? document.documentElement.dataset.tema ?? 'oscuro');
      if (registro?.original && fondo.tipo === 'imagen') escenario += ` · original ${registro.original.ancho} × ${registro.original.alto} px`;
      await recorrerAcordeones(controlador.signal, fila => {
        if (escenarioActual() !== original) throw new Error('Cambió el fondo o la ventana; repite la medición.');
        filas.push(fila);
      });
      estado = 'Listo · estado original restaurado';
    } catch (error) {
      estado = error instanceof Error ? error.message : 'No se pudo medir';
    } finally { midiendo = false; }
  }
</script>

<div class="diag">
  <b role="status">Diagnóstico · {estado}</b>
  <p>3 rondas · IA precargada · muestreo: duración del acordeón + 100 ms. Mantén la app visible.</p>
  <p>{escenario || 'El escenario se registra al iniciar la medición. Mantén iguales fondo y tamaño durante las tres rondas.'}</p>
  <button class="b" disabled={midiendo} onclick={iniciar}>Medir acordeones</button>
  <table>
    <thead><tr><th>Acción</th><th>FPS promedio</th><th>Peor (ms)</th><th>&gt;25 ms</th><th>Cuadros</th></tr></thead>
    <tbody>
      {#each filas as f, i (i)}
        <tr class:mal={f.peor > 25}><td>{f.accion}</td><td>{f.fps.toFixed(1)}</td><td>{f.peor.toFixed(1)}</td><td>{f.lentos}</td><td>{f.cuadros}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .diag { position:fixed; right:12px; top:80px; z-index:999; padding:10px 12px; border:1px solid var(--linea2); border-radius:12px; max-height:60vh; max-width:calc(100vw - 24px); overflow:auto; background:var(--panel); color:var(--txt); font:.75rem/1.35 var(--mono); }
  p { max-width:60ch; margin:6px 0; }
  table { border-collapse:collapse; margin-top:6px; }
  td, th { padding:1px 8px; text-align:right; }
  td:first-child, th:first-child { text-align:left; }
  .mal td { color:var(--rojo); }
</style>
