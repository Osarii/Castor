<script lang="ts">
  import "../../src/app.css";
  import Ventana from "../../src/lib/shell/Ventana.svelte";
  import Riel from "../../src/lib/shell/Riel.svelte";
  import Arbol from "../../src/lib/shell/Arbol.svelte";
  import { nav } from "../../src/lib/estado/navegacion.svelte";
</script>
<Ventana arbolVisible={nav.arbolVisible || nav.menuMovil} derechoVisible={false}>
  {#snippet titulo()}<span>Quimera</span>{/snippet}
  {#snippet riel()}<Riel />{/snippet}
  {#snippet arbol()}<Arbol />{/snippet}
  {#snippet derecho()}{/snippet}
  {#snippet estado()}{/snippet}
  <main>Contenido del proyecto</main>
</Ventana>
