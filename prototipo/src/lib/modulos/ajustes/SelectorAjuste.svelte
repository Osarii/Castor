<script lang="ts" generics="T extends string">
  let { etiqueta, valor, opciones, elegir, disabled = false }: {
    etiqueta: string; valor: T; opciones: readonly (readonly [T, string])[]; elegir: (valor: T) => void; disabled?: boolean;
  } = $props();
  let grupo: HTMLElement;
  function mover(e: KeyboardEvent) {
    const paso = ['ArrowRight', 'ArrowDown'].includes(e.key) ? 1 : ['ArrowLeft', 'ArrowUp'].includes(e.key) ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    const i = (opciones.findIndex(([v]) => v === valor) + paso + opciones.length) % opciones.length;
    elegir(opciones[i][0]);
    grupo.querySelectorAll('button')[i].focus();
  }
</script>
<div class="aj-sel" role="radiogroup" tabindex="-1" aria-label={etiqueta} bind:this={grupo} onkeydown={mover}>
  {#each opciones as [id, nombre] (id)}
    <button type="button" role="radio" aria-checked={valor === id} tabindex={valor === id ? 0 : -1} {disabled} onclick={() => { if (valor !== id) elegir(id); }}><span>{nombre}</span></button>
  {/each}
</div>
