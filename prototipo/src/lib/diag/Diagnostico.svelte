<script lang="ts">
  // Diagnóstico de fluidez DENTRO de la app real (WebKit en Mac, WebView2 en Windows).
  // Solo se incluye al compilar con VITE_DIAG=1. Recorre la navegación sola y muestra,
  // por acción, el peor cuadro (ms) y cuántos cuadros pasaron de 25 ms.
  import { onMount } from 'svelte';

  type Fila = { accion: string; peor: number; lentos: number; cuadros: number };
  let filas = $state<Fila[]>([]);
  let estado = $state('esperando…');

  const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const q = (s: string) => document.querySelector<HTMLElement>(s);

  async function medir(accion: string, hacer: () => void, ms = 800) {
    const tiempos: number[] = [];
    let sigue = true, previo = performance.now();
    const paso = (t: number) => { if (!sigue) return; tiempos.push(t - previo); previo = t; requestAnimationFrame(paso); };
    requestAnimationFrame(paso);
    hacer();
    await esperar(ms);
    sigue = false;
    const t = tiempos.slice(1);
    filas.push({ accion, peor: Math.round(Math.max(0, ...t)), lentos: t.filter((x) => x > 25).length, cuadros: t.length });
  }

  onMount(async () => {
    await esperar(2500);
    for (const ronda of [1, 2]) {
      estado = `ronda ${ronda}`;
      await medir(`R${ronda} abrir DEVSEC`, () => q('.devsec-btn')?.click());
      for (const id of ['reuniones', 'transcripciones', 'quimera', 'panel']) {
        await medir(`R${ronda} → ${id}`, () => q(`.sb-fde .nav-item[data-id="${id}"]`)?.click());
      }
      await medir(`R${ronda} tema`, () => q('.isla-top [aria-label^="Cambiar"]')?.click(), 900);
      await medir(`R${ronda} tema`, () => q('.isla-top [aria-label^="Cambiar"]')?.click(), 900);
      await medir(`R${ronda} cerrar DEVSEC`, () => q('.volver')?.click());
      await medir(`R${ronda} abrir proyecto`, () => q('.sb-proyectos .nav-item[data-id="ferreteria"]')?.click(), 1000);
      await medir(`R${ronda} cerrar proyecto`, () => q('.sb-proyectos .nav-item[data-id="ferreteria"]')?.click() , 300);
    }
    estado = 'listo';
  });
</script>

<div class="diag">
  <b>Diagnóstico · {estado}</b>
  <table>
    <thead><tr><th>Acción</th><th>Peor</th><th>&gt;25 ms</th><th>Cuadros</th></tr></thead>
    <tbody>
      {#each filas as f, i (i)}
        <tr class:mal={f.peor > 34}><td>{f.accion}</td><td>{f.peor}</td><td>{f.lentos}</td><td>{f.cuadros}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .diag {
    position: fixed; right: 12px; bottom: 140px; z-index: 999; padding: 10px 12px; border-radius: 12px; max-height: 70vh; overflow: auto;
    background: var(--panel); color: var(--txt); font: 0.75rem/1.35 var(--mono); pointer-events: none;
  }
  table { border-collapse: collapse; margin-top: 6px; }
  td, th { padding: 1px 8px; text-align: right; }
  td:first-child, th:first-child { text-align: left; }
  .mal td { color: var(--rojo); }
</style>
