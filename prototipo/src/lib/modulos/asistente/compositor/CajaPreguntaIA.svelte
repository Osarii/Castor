<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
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
      <button class="control-vista fantasma" type="button" disabled={comprobando || ocupado || aplicando} onclick={alComprobar}>Comprobar sesión</button>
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
        <button class="control-vista" type="button" onclick={alCancelar}>Detener</button>
      {:else}
        <button
          class="control-vista icono-vista"
          type="submit"
          aria-label={etiquetaEnviar}
          title={notaPrivacidad}
          disabled={comprobando || vozOcupada || !proveedor || !mensaje.trim() || mensaje.length > 1000}
        ><EtiquetaRodante><Icono nombre="enviar" /></EtiquetaRodante></button>
      {/if}
    {/snippet}
  </CajaDictado>
</form>
{#if mensaje.length > 1000}
  <p class="estado-escritorio" role="status">Acorta el mensaje a 1 000 caracteres antes de enviarlo.</p>
{/if}

<style>
  .estado-proveedor { display: flex; gap: 6px; align-items: center; margin-block-end: 6px; }
  .estado-proveedor p { flex: 1; margin: 0; padding: 2px 0; }
  .compositor { border: 1px solid var(--linea2); border-radius: var(--r-md); background: var(--campo); }
  .compositor:focus-within { border-color: var(--focus-line); }
  textarea {
    width: 100%;
    min-width: 0;
    min-height: 32px;
    padding: 6px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--txt);
    font: inherit;
    line-height: 1.5;
    resize: vertical;
    max-height: 24vh;
  }
  textarea:focus,
  textarea:focus-visible { outline: none; }
  textarea.oculto-dictado { visibility: hidden; resize: none; }
  .compositor :global(.icono-vista) { border-radius: 50%; }
</style>
