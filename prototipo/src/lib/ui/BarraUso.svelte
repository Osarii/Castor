<script lang="ts">
  import { progreso } from '$lib/ui/movimiento';
  let { etiqueta, valor, maximo = 100, id, valores }: {
    etiqueta: string; valor: number; maximo?: number; id: string; valores: Map<string, number>;
  } = $props();
</script>

<div class="barra-uso" role="meter" aria-label={etiqueta} aria-valuemin={0} aria-valuemax={maximo} aria-valuenow={valor}>
  <span use:progreso={{ valor: valor / maximo, id, valores }}></span>
</div>

<style>
  .barra-uso { height:5px; width:100%; border-radius:var(--r-capsula); background:var(--linea2); overflow:hidden; }
  span { display:block; height:100%; background:var(--txt2); border-radius:inherit; transform-origin:left; transform:scaleX(0); }
</style>
