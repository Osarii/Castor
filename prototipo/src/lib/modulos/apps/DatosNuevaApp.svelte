<script lang="ts">
  import CampoSugerencia from '$lib/ui/CampoSugerencia.svelte';
  import { OPCIONES_TIPO_APP, type TipoApp } from './nuevaAppModelo';

  let {
    titulo = $bindable(''),
    criterio = $bindable(''),
    tipo = $bindable<TipoApp>('auto'),
    sugerenciaPedido,
    sugerenciaPedidoVisible = $bindable(false),
    rutaVisible,
    deshabilitado = false,
    bloquearNombre = false,
    bloquearCarpeta = false,
    alCambiarCarpeta,
  }: {
    titulo: string;
    criterio: string;
    tipo: TipoApp;
    sugerenciaPedido?: string;
    sugerenciaPedidoVisible?: boolean;
    rutaVisible: string;
    deshabilitado?: boolean;
    bloquearNombre?: boolean;
    bloquearCarpeta?: boolean;
    alCambiarCarpeta: () => void;
  } = $props();

  let grupoTipos = $state<HTMLElement>();

  function elegirTipo(id: TipoApp) {
    if (deshabilitado) return;
    tipo = id;
  }

  function teclasTipo(evento: KeyboardEvent, indice: number) {
    if (deshabilitado) return;
    let siguiente = -1;
    if (evento.key === 'ArrowRight' || evento.key === 'ArrowDown') {
      siguiente = (indice + 1) % OPCIONES_TIPO_APP.length;
    } else if (evento.key === 'ArrowLeft' || evento.key === 'ArrowUp') {
      siguiente = (indice - 1 + OPCIONES_TIPO_APP.length) % OPCIONES_TIPO_APP.length;
    } else if (evento.key === 'Home') {
      siguiente = 0;
    } else if (evento.key === 'End') {
      siguiente = OPCIONES_TIPO_APP.length - 1;
    }
    if (siguiente < 0) return;
    evento.preventDefault();
    const opcion = OPCIONES_TIPO_APP[siguiente];
    tipo = opcion.id;
    grupoTipos?.querySelectorAll<HTMLButtonElement>('[role="radio"]')[siguiente]?.focus();
  }
</script>

<label class="campo-app">Nombre de la app
  <input
    name="titulo"
    bind:value={titulo}
    maxlength="200"
    required
    autocomplete="off"
    placeholder="Nombre"
    disabled={deshabilitado || bloquearNombre}
  />
</label>

<label class="campo-app">¿Qué debe hacer la app?
  <CampoSugerencia
    id="nuevo-proyecto-pedido"
    bind:value={criterio}
    sugerencia={sugerenciaPedido}
    required
    disabled={deshabilitado}
    maxAlto="220px"
    aria-describedby={sugerenciaPedidoVisible ? 'nuevo-proyecto-pedido-pista' : undefined}
    alCambiarVisible={(visible) => (sugerenciaPedidoVisible = visible)}
  />
  {#if sugerenciaPedidoVisible}
    <small id="nuevo-proyecto-pedido-pista" class="pista-app">Tab acepta · Esc descarta</small>
  {/if}
</label>

<div class="grupo-tipo">
  <span id="nueva-app-tipo-etiqueta" class="etiqueta-grupo">Tipo de app</span>
  <div
    class="chips-tipo"
    role="radiogroup"
    aria-labelledby="nueva-app-tipo-etiqueta"
    bind:this={grupoTipos}
  >
    {#each OPCIONES_TIPO_APP as opcion, indice (opcion.id)}
      {@const activo = tipo === opcion.id}
      <button
        type="button"
        role="radio"
        class="chip-tipo"
        class:activo
        aria-checked={activo}
        tabindex={activo ? 0 : -1}
        disabled={deshabilitado}
        onclick={() => elegirTipo(opcion.id)}
        onkeydown={(evento) => teclasTipo(evento, indice)}
      >{opcion.etiqueta}</button>
    {/each}
  </div>
</div>

<p class="destino-app">
  <span>Se guardará en <code>{rutaVisible}</code></span>
  <span aria-hidden="true">·</span>
  <button
    type="button"
    class="cambiar-carpeta"
    onclick={alCambiarCarpeta}
    disabled={deshabilitado || bloquearCarpeta}
  >Cambiar</button>
</p>

<style>
  .campo-app {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 5px;
    font-size: var(--f-base);
    font-weight: 600;
    min-width: 0;
  }
  input {
    width: 100%;
    min-width: 0;
    max-width: 100%;
    box-sizing: border-box;
    padding: 8px 10px;
    background: var(--campo);
    border: 1px solid var(--linea2);
    border-radius: var(--r-control);
    color: var(--txt);
    font: inherit;
  }
  .pista-app {
    margin: 0;
    font-size: var(--f-sec);
    font-weight: 400;
    color: var(--txt3);
    line-height: 1.45;
  }
  .grupo-tipo {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .etiqueta-grupo {
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
  }
  .chips-tipo {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
  }
  .chip-tipo {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 28px;
    padding: 0 10px;
    border: 1px solid var(--linea2);
    border-radius: var(--r-sm);
    background: var(--campo);
    color: var(--txt2);
    font-size: var(--f-base);
    font-weight: 500;
    cursor: default;
    white-space: nowrap;
  }
  .chip-tipo:hover:not(:disabled) {
    background: var(--hover);
    color: var(--txt);
  }
  .chip-tipo.activo {
    background: var(--sidebar-activo);
    border-color: var(--focus-line);
    color: var(--sidebar-activo-texto);
    font-weight: 600;
  }
  .chip-tipo:disabled {
    opacity: .5;
  }
  .destino-app {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px;
    margin: 0;
    font-size: var(--f-sec);
    color: var(--txt3);
    line-height: 1.45;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .destino-app code {
    font-family: var(--mono);
    font-size: var(--f-sec);
    color: var(--txt2);
  }
  .cambiar-carpeta {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--pri-t);
    font: inherit;
    font-weight: 600;
    cursor: default;
  }
  .cambiar-carpeta:hover:not(:disabled) {
    text-decoration: underline;
  }
  .cambiar-carpeta:disabled {
    opacity: .5;
  }
  input:focus-visible,
  .chip-tipo:focus-visible,
  .cambiar-carpeta:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }
</style>
