<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, detalle, mal = false, control, children }: {
    titulo: string; detalle?: string; mal?: boolean;
    /** Recibe el id del control y el de su explicación. Con el id puesto, el título funciona como su etiqueta. */
    control?: Snippet<[string, string | undefined]>;
    /** Lo que se abre debajo de la línea: un formulario, un aviso. */
    children?: Snippet;
  } = $props();
  const id = $props.id();
</script>

<div class="linea" class:mal>
  <div class="fila">
    <div class="que">
      <label for={id}>{titulo}</label>
      {#if detalle}<p id={`${id}-ayuda`} class:rojo={mal}>{detalle}</p>{/if}
    </div>
    {#if control}<div class="control">{@render control(id, detalle ? `${id}-ayuda` : undefined)}</div>{/if}
  </div>
  {@render children?.()}
</div>

<style>
  .linea { position:relative; padding:12px 0; border-top:1px solid var(--aj-raya); }
  .linea:first-child { border-top-color:transparent; }
  .linea::before { content:''; position:absolute; left:-16px; top:16px; bottom:16px; width:4px; background:var(--hoy-titulo); opacity:0; }
  .linea:is(:hover,:focus-within)::before { opacity:1; }
  .linea.mal::before { opacity:1; background:var(--figura-atencion); }
  .fila { display:flex; align-items:center; gap:10px 24px; min-height:38px; }
  .que { flex:1; min-width:0; }
  label { display:block; font-size:16px; font-weight:600; color:var(--txt); overflow-wrap:anywhere; }
  p { margin:0; font-size:14px; line-height:1.42; color:var(--txt2); overflow-wrap:anywhere; }
  .rojo { color:var(--hoy-rojo-texto); }
  .control { display:flex; flex-wrap:wrap; justify-content:flex-end; align-items:center; gap:8px 12px; }
  @container (max-width:520px) { .fila { flex-wrap:wrap; } .que { flex-basis:60%; } }
</style>
