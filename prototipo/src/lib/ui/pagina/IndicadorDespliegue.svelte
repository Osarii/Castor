<script lang="ts">
  import Icono from '../Icono.svelte';
  import { a } from '../movimiento';
  let { abierto }: { abierto: boolean } = $props();
  function girar(nodo: HTMLElement, valor: boolean) {
    nodo.style.transform = `rotate(${valor ? 90 : 0}deg)`;
    let movimiento: ReturnType<typeof a> | undefined;
    return {
      update(siguiente: boolean) { movimiento = a(nodo, { rotar: siguiente ? 90 : 0 }, { dur: .18, curva: 'power3.out' }); },
      destroy() { movimiento?.matar(); },
    };
  }
</script>
<span class="indicador" aria-hidden="true" use:girar={abierto}><Icono nombre="sig" tamano={18} /></span>
<style>
  .indicador { display:inline-flex; flex:none; align-items:center; justify-content:center; width:20px; height:20px; }
</style>
