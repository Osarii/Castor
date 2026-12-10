<script lang="ts">
  import { tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { OpcionSelectorStack } from './catalogoStack';

  let { etiqueta, texto, valor, opciones, deshabilitado, alElegir }: {
    etiqueta: string;
    texto: string;
    valor?: string;
    opciones: readonly OpcionSelectorStack[];
    deshabilitado: boolean;
    alElegir: (opcion: OpcionSelectorStack) => void;
  } = $props();

  const id = $props.id();
  let boton: HTMLButtonElement;
  let lista: HTMLElement;
  let abierto = $state(false);
  let activo = $state(0);

  function ubicar() {
    const ancla = boton.getBoundingClientRect();
    const ancho = Math.min(Math.max(ancla.width, 260), 380, window.innerWidth - 16);
    const arriba = Math.max(0, ancla.top - 12);
    const abajo = Math.max(0, window.innerHeight - ancla.bottom - 12);
    const haciaArriba = abajo < 240 && arriba > abajo;
    lista.style.width = `${ancho}px`;
    lista.style.left = `${Math.max(8, Math.min(ancla.left, window.innerWidth - ancho - 8))}px`;
    lista.style.maxHeight = `${Math.min(320, haciaArriba ? arriba : abajo)}px`;
    lista.style.top = haciaArriba ? 'auto' : `${ancla.bottom + 4}px`;
    lista.style.bottom = haciaArriba ? `${window.innerHeight - ancla.top + 4}px` : 'auto';
  }

  function desplazar() {
    lista.children[activo]?.scrollIntoView({ block: 'nearest' });
  }

  function alAlternar(evento: ToggleEvent) {
    abierto = evento.newState === 'open';
    if (!abierto) return;
    activo = Math.max(0, opciones.findIndex(opcion => opcion.valor === valor));
    ubicar();
    lista.focus({ preventScroll: true });
    desplazar();
  }

  $effect(() => {
    if (!abierto) return;
    if (deshabilitado) {
      lista.hidePopover();
      return;
    }
    window.addEventListener('resize', ubicar);
    window.addEventListener('scroll', ubicar, true);
    return () => {
      window.removeEventListener('resize', ubicar);
      window.removeEventListener('scroll', ubicar, true);
    };
  });

  function cerrar() {
    lista.hidePopover();
    boton.focus({ preventScroll: true });
  }

  function elegir(opcion: OpcionSelectorStack) {
    cerrar();
    alElegir(opcion);
  }

  function teclas(evento: KeyboardEvent) {
    switch (evento.key) {
      case 'ArrowDown': activo = Math.min(activo + 1, opciones.length - 1); break;
      case 'ArrowUp': activo = Math.max(activo - 1, 0); break;
      case 'Home': activo = 0; break;
      case 'End': activo = opciones.length - 1; break;
      case 'Enter':
      case ' ':
        if (opciones[activo]) elegir(opciones[activo]);
        break;
      case 'Escape': cerrar(); break;
      default: return;
    }
    evento.preventDefault();
    evento.stopPropagation();
    if (lista.matches(':popover-open')) void tick().then(desplazar);
  }
</script>

<button
  type="button"
  class="control-vista selector"
  bind:this={boton}
  disabled={deshabilitado}
  popovertarget={id}
  aria-label={valor === undefined ? etiqueta : `${etiqueta}: ${texto}`}
  aria-haspopup="listbox"
  aria-expanded={abierto}
  aria-controls={id}
  onpointerdown={(evento) => { if (lista.matches(':popover-open')) evento.preventDefault(); }}
  onkeydown={(evento) => {
    if (evento.key !== 'ArrowDown' && evento.key !== 'ArrowUp') return;
    evento.preventDefault();
    if (!lista.matches(':popover-open')) boton.click();
  }}
>
  <span>{texto}</span>
  <span class="flecha" aria-hidden="true"><Icono nombre="sig" tamano={12} /></span>
</button>

<div
  {id}
  class="opciones"
  popover="auto"
  role="listbox"
  aria-label={etiqueta}
  aria-activedescendant={abierto ? `${id}-${activo}` : undefined}
  tabindex="-1"
  bind:this={lista}
  onbeforetoggle={(evento) => { if (evento.newState === 'open') ubicar(); }}
  ontoggle={alAlternar}
  onkeydown={teclas}
  onfocusout={(evento) => {
    if (evento.relatedTarget !== null && !lista.contains(evento.relatedTarget as Node)) lista.hidePopover();
  }}
>
  {#each opciones as opcion, indice (opcion.valor)}
    <button
      type="button"
      id={`${id}-${indice}`}
      class="opcion"
      class:activa={indice === activo}
      role="option"
      aria-selected={opcion.valor === valor}
      tabindex="-1"
      onpointerdown={(evento) => evento.preventDefault()}
      onclick={() => elegir(opcion)}
    >
      <strong>{opcion.nombre}</strong>
      {#if opcion.recomendada}<span class="recomendada">Recomendado</span>{/if}
      {#if opcion.valor === valor}<span class="marca" aria-hidden="true">✓</span>{/if}
      {#if opcion.descripcion}<small>{opcion.descripcion}</small>{/if}
      {#if opcion.motivo}<small>{opcion.motivo}</small>{/if}
    </button>
  {/each}
</div>

<style>
  .selector {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    min-width: 0;
    min-height: 28px;
    text-align: start;
  }
  .selector > span:first-child { min-width: 0; overflow-wrap: anywhere; }
  .flecha { flex: none; display: grid; place-items: center; transform: rotate(90deg); }
  .opciones {
    position: fixed;
    inset: auto;
    box-sizing: border-box;
    margin: 0;
    padding: 4px;
    overflow: auto;
    overscroll-behavior: contain;
    border: 1px solid var(--linea);
    border-radius: var(--r-sm);
    background: var(--tarjeta-elevada);
    color: var(--txt);
    box-shadow: var(--sombra-flotante);
    outline: none;
  }
  .opcion {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 6px;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: inherit;
    cursor: default;
    font: inherit;
    font-size: var(--f-sec);
    text-align: start;
    overflow-wrap: anywhere;
  }
  .opcion.activa { background: var(--sel); }
  .opcion:hover { background: var(--campo); }
  .opcion.activa:hover { background: var(--sel); }
  .opcion small { flex-basis: 100%; color: var(--txt2); }
  .recomendada { color: var(--txt2); font-size: var(--f-etiqueta); }
  .marca { margin-inline-start: auto; }
</style>
