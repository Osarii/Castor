<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import CajaDictado from '$lib/ui/voz/CajaDictado.svelte';
  import type { Proveedor } from '../modelo';
  import type { OpcionCuenta } from '../cuentasConversar';
  import SelectorProveedor from './SelectorProveedor.svelte';
  import { NOTA_PRIVACIDAD, type EstadoAvisoSesion } from './compositorModelo';

  let {
    mensaje = $bindable(''),
    campo = $bindable<HTMLTextAreaElement | undefined>(undefined),
    visible = true,
    rows = 1,
    ocupado = false,
    aplicando = false,
    comprobando = false,
    vozOcupada = false,
    placeholder = 'Mensaje para Quimera',
    ariaLabel = 'Mensaje para Quimera',
    etiquetaFormulario = 'Enviar mensaje',
    etiquetaEnviar = 'Enviar mensaje',
    notaPrivacidad = NOTA_PRIVACIDAD,
    proveedores,
    proveedor,
    version = '',
    nombreCuenta = '',
    cargarCuentas,
    alElegirCuenta,
    avisoSesion = null,
    alEnviar,
    alCancelar,
    alElegirProveedor,
    alComprobar,
    alEditando,
    alEscuchar,
    alOcuparVoz,
  }: {
    mensaje?: string;
    campo?: HTMLTextAreaElement;
    visible?: boolean;
    rows?: number;
    ocupado?: boolean;
    aplicando?: boolean;
    comprobando?: boolean;
    vozOcupada?: boolean;
    placeholder?: string;
    ariaLabel?: string;
    etiquetaFormulario?: string;
    etiquetaEnviar?: string;
    notaPrivacidad?: string;
    proveedores: readonly Proveedor[];
    proveedor: Proveedor | '';
    version?: string;
    nombreCuenta?: string;
    cargarCuentas?: () => Promise<OpcionCuenta[]>;
    alElegirCuenta?: (id: string) => void;
    avisoSesion?: EstadoAvisoSesion | null;
    alEnviar: (evento?: SubmitEvent) => void;
    alCancelar: () => void;
    alElegirProveedor: (proveedor: Proveedor) => void;
    alComprobar: () => void;
    alEditando?: (activo: boolean) => void;
    alEscuchar?: (activo: boolean) => void;
    alOcuparVoz?: (activo: boolean) => void;
  } = $props();
</script>

{#if avisoSesion}
  <div class="estado-proveedor">
    <p class="estado-escritorio" role="status">{avisoSesion.texto}</p>
    {#if avisoSesion.mostrarBoton}
      <BotonPagina variante="discreto" tamano="fila" disabled={comprobando || ocupado || aplicando} onclick={alComprobar}>Comprobar sesión</BotonPagina>
    {/if}
  </div>
{/if}
<form class="compositor" aria-label={etiquetaFormulario} onsubmit={alEnviar}>
  <CajaDictado
    texto={mensaje}
    {visible}
    deshabilitado={ocupado || aplicando}
    {alEscuchar}
    alOcupar={alOcuparVoz}
    alTexto={dictado => {
      mensaje = [mensaje.trimEnd(), dictado].filter(Boolean).join(' ');
    }}
    alTerminar={() => campo?.focus()}
  >
    {#snippet entrada(oculto)}
      <textarea
        bind:this={campo}
        bind:value={mensaje}
        class:oculto-dictado={oculto}
        tabindex={oculto ? -1 : undefined}
        aria-hidden={oculto || undefined}
        onfocus={() => alEditando?.(true)}
        oninput={() => alEditando?.(true)}
        onblur={() => alEditando?.(false)}
        onkeydown={e => {
          if (e.key === 'Enter' && !e.isComposing && !e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey) {
            e.preventDefault();
            alEnviar();
          }
        }}
        {rows}
        maxlength="1000"
        {placeholder}
        aria-label={ariaLabel}
        readonly={ocupado || aplicando || oculto}
      ></textarea>
    {/snippet}
    {#snippet herramientas()}
      <SelectorProveedor
        {proveedores}
        {proveedor}
        {version}
        {comprobando}
        deshabilitado={ocupado || aplicando}
        alElegir={alElegirProveedor}
        {alComprobar}
        {nombreCuenta}
        {cargarCuentas}
        {alElegirCuenta}
      />
    {/snippet}
    {#snippet accion()}
      {#if ocupado || aplicando}
        <BotonPagina variante="suave" tamano="fila" onclick={alCancelar}>Detener</BotonPagina>
      {:else}
        <button
          class="boton-enviar"
          type="submit"
          aria-label={etiquetaEnviar}
          title={notaPrivacidad}
          disabled={comprobando || vozOcupada || !proveedor || !mensaje.trim() || mensaje.length > 1000}
        ><EtiquetaRodante><Icono nombre="enviar" tamano={16} /></EtiquetaRodante></button>
      {/if}
    {/snippet}
  </CajaDictado>
</form>
{#if mensaje.length > 1000}
  <p class="estado-escritorio" role="status">Acorta el mensaje a 1 000 caracteres antes de enviarlo.</p>
{/if}

<style>
  .estado-proveedor { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-block-end: 8px; padding-inline: 4px; }
  .estado-proveedor p { flex: 1; margin: 0; padding: 2px 0; color: var(--txt2); font-size: 14px; }
  .compositor {
    border: 0;
    border-radius: 20px;
    background: var(--hoy-fila);
    padding: 4px 6px;
  }
  .compositor:focus-within {
    background: var(--hoy-suave);
    outline: 2px solid color-mix(in srgb, var(--hoy-titulo) 22%, transparent);
    outline-offset: 0;
  }
  textarea {
    width: 100%;
    min-width: 0;
    min-height: 40px;
    padding: 10px 12px 6px;
    border: 0;
    border-radius: 14px;
    background: transparent;
    color: var(--txt);
    font: 400 16px/1.5 var(--sans);
    resize: none;
    max-height: 26vh;
  }
  textarea::placeholder {
    color: var(--txt3);
  }
  textarea:focus,
  textarea:focus-visible { outline: none; }
  textarea.oculto-dictado { visibility: hidden; resize: none; }
  .boton-enviar {
    display: grid;
    place-items: center;
    inline-size: 34px;
    block-size: 34px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--hoy-lleno) !important;
    color: var(--hoy-sobre-lleno) !important;
    cursor: pointer;
    flex: none;
  }
  .boton-enviar:hover:not(:disabled) {
    background: var(--hoy-lleno-hover) !important;
  }
  .boton-enviar:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }
  .boton-enviar:disabled {
    opacity: 0.32;
    cursor: default;
  }
  .compositor :global(.mic) {
    border: 0 !important;
    background: transparent !important;
    color: var(--txt2) !important;
    inline-size: 34px;
    block-size: 34px;
    min-height: 34px;
    border-radius: 50%;
  }
  .compositor :global(.mic:hover:not(:disabled)) {
    background: var(--hoy-suave-hover) !important;
    color: var(--txt) !important;
  }
  .compositor :global(.mic:focus-visible) {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }
  .compositor :global(.mic.grande) {
    background: var(--hoy-suave) !important;
    color: var(--txt) !important;
  }
</style>
