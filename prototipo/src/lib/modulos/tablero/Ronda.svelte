<script lang="ts">
  import type { Snippet } from 'svelte';
  import { tituloRonda, type TareaTablero } from './tableroModelo';

  let { tarea, multiple, abierta, cambiar, children }: {
    tarea: TareaTablero;
    multiple: boolean;
    abierta: boolean;
    cambiar: () => void;
    children: Snippet;
  } = $props();
</script>

{#if multiple}
  {@const cantidad = tarea.objetivo.tareas.length}
  <button type="button" aria-expanded={abierta} onclick={cambiar}>
    {tituloRonda(tarea)} · {cantidad} {cantidad === 1 ? 'fase' : 'fases'}
  </button>
{/if}
{#if abierta || !multiple}{@render children()}{/if}

<style>
  button { display:block; width:100%; padding:14px 0; text-align:left; font-size:17px; font-weight:600; color:var(--txt2); }
  button::before { content:'›'; display:inline-block; margin-right:10px; }
  button[aria-expanded=true]::before { transform:rotate(90deg); }
  button:hover, button[aria-expanded=true] { color:var(--hoy-titulo); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
</style>
