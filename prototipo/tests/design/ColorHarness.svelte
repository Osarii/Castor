<script lang="ts">
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import PastillaEstado from '../../src/lib/ui/PastillaEstado.svelte';
  import PastillaCategoria from '../../src/lib/ui/PastillaCategoria.svelte';
  import PuntoAgente from '../../src/lib/ui/PuntoAgente.svelte';
  iniciarAccesibilidad();
</script>

<main>
  <h1>Patrón de color</h1>
  <section aria-label="Estados">
    {#each ['En curso', 'Verificada', 'Integrada', 'Detenida', 'Fallida', 'Pendiente', 'Descartada'] as estado}
      <PastillaEstado {estado} />
    {/each}
  </section>
  <section aria-label="Categorías">
    {#each ['Frontend', 'Backend', 'Datos', 'Pruebas', 'Bun', 'Codex'] as texto}<PastillaCategoria {texto} />{/each}
  </section>
  <p><PuntoAgente estado="Trabajando" />En vivo</p>
</main>

<style>
  main { padding:24px; background:var(--panel); color:var(--txt); }
  section { display:flex; gap:8px; flex-wrap:wrap; margin-block:16px; }
  h1 { font-size:20px; }
  p { color:var(--txt2); }
</style>
