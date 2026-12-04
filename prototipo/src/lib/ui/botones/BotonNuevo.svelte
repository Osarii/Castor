<script lang="ts">
  import type { Snippet } from 'svelte';
  import { estiloUiNuevo, iniciarEstiloUiNuevo } from '$lib/ui/estiloNuevo.svelte';
  import { onMount } from 'svelte';
  type Variante = 'primario' | 'secundario' | 'peligro' | 'fantasma';
  let { variante = 'secundario', cargando = false, disabled = false, type = 'button', ariaLabel, onclick, children }: {
    variante?: Variante; cargando?: boolean; disabled?: boolean; type?: 'button' | 'submit' | 'reset';
    ariaLabel?: string; onclick?: (event: MouseEvent) => void; children: Snippet;
  } = $props();
  onMount(iniciarEstiloUiNuevo);
</script>

<button class="boton-nuevo {variante}" class:estilo-ampliado={estiloUiNuevo.activo} {type} disabled={disabled || cargando} aria-label={ariaLabel} aria-busy={cargando} {onclick}>
  {#if cargando}<span class="rueda" aria-hidden="true"></span>{/if}
  {@render children()}
</button>

<style>
  .boton-nuevo{display:inline-flex;align-items:center;justify-content:center;gap:8px;min-height:2.5rem;padding:7px 12px;border:1px solid var(--linea2);border-radius:var(--r-control,8px);background:var(--campo);color:var(--txt);font:600 var(--f-sec, .8125rem) var(--sans);cursor:pointer;transition:background .14s ease,border-color .14s ease,transform .14s ease,box-shadow .14s ease}
  .boton-nuevo:hover:not(:disabled){background:var(--hover);border-color:var(--focus-line)}.boton-nuevo:active:not(:disabled){transform:translateY(1px)}
  .boton-nuevo:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}.boton-nuevo:disabled{opacity:.55;cursor:not-allowed}
  .primario{background:var(--vidrio-pri-fondo);color:var(--vidrio-pri-texto);border-color:var(--vidrio-pri-borde);box-shadow:var(--vidrio-pri-sombra);-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px)}.primario:hover:not(:disabled){background:var(--vidrio-pri-hover);border-color:var(--vidrio-pri-borde-hover)}.primario :global(:is(.ic,svg)){color:var(--vidrio-pri-icono)}.secundario{background:var(--campo);color:var(--txt)}
  .peligro{color:var(--rojo);border-color:color-mix(in srgb,var(--rojo) 45%,var(--linea2));background:transparent}.fantasma{background:transparent;border-color:transparent}
  .estilo-ampliado{box-shadow:0 4px 14px color-mix(in srgb,var(--txt) 12%,transparent)}.estilo-ampliado.primario{box-shadow:var(--vidrio-pri-sombra)}
  .rueda{width:14px;height:14px;border:2px solid currentColor;border-right-color:transparent;border-radius:50%;animation:gira .7s linear infinite}@keyframes gira{to{transform:rotate(360deg)}}
  @media(prefers-reduced-motion:reduce){.boton-nuevo{transition:none}.rueda{animation:none;border-right-color:currentColor}}
</style>
