<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import CajaDictado from '$lib/ui/voz/CajaDictado.svelte';
  import type { Proveedor } from '../modelo';
  import SelectorProveedor from './SelectorProveedor.svelte';
  import SugerenciasPortada from './SugerenciasPortada.svelte';
  import { NOTA_PRIVACIDAD, type EstadoAvisoSesion, type SugerenciaReal } from './compositorModelo';

  let {
    mensaje = $bindable(''),
    campo = $bindable<HTMLTextAreaElement | undefined>(undefined),
    visible = true,
    portada = false,
    ocupado = false,
    aplicando = false,
    comprobando = false,
    vozOcupada = false,
    proveedores,
    proveedor,
    version = '',
    avisoSesion = null,
    sugerencias,
    hayProyectos = false,
    alEnviar,
    alCancelar,
    alElegirProveedor,
    alComprobar,
    alEditando,
    alEscuchar,
    alOcuparVoz,
    alElegirSugerencia,
    alBuscar,
    alResumir,
    alPreparar,
  }: {
    mensaje?: string;
    campo?: HTMLTextAreaElement;
    visible?: boolean;
    portada?: boolean;
    ocupado?: boolean;
    aplicando?: boolean;
    comprobando?: boolean;
    vozOcupada?: boolean;
    proveedores: readonly Proveedor[];
    proveedor: Proveedor | '';
    version?: string;
    avisoSesion?: EstadoAvisoSesion | null;
    sugerencias: readonly SugerenciaReal[];
    hayProyectos?: boolean;
    alEnviar: (evento?: SubmitEvent) => void;
    alCancelar: () => void;
    alElegirProveedor: (proveedor: Proveedor) => void;
    alComprobar: () => void;
    alEditando: (activo: boolean) => void;
    alEscuchar: (activo: boolean) => void;
    alOcuparVoz: (activo: boolean) => void;
    alElegirSugerencia: (sugerencia: SugerenciaReal) => void;
    alBuscar: () => void;
    alResumir: () => void;
    alPreparar: () => void;
  } = $props();
</script>

<footer class:portada>
  {#if avisoSesion}
    <div class="estado-proveedor">
      <p class="estado-escritorio" role="status">{avisoSesion.texto}</p>
      {#if avisoSesion.mostrarBoton}
        <button class="control-vista fantasma" type="button" disabled={comprobando || ocupado || aplicando} onclick={alComprobar}>Comprobar sesión</button>
      {/if}
    </div>
  {/if}
  <form class="compositor" aria-label="Enviar mensaje" onsubmit={alEnviar}>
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
          onfocus={() => alEditando(true)}
          oninput={() => alEditando(true)}
          onblur={() => alEditando(false)}
          onkeydown={e => {
            if (e.key === 'Enter' && !e.isComposing && !e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey) {
              e.preventDefault();
              alEnviar();
            }
          }}
          rows={portada ? 2 : 1}
          maxlength="1000"
          placeholder="Mensaje para Quimera"
          aria-label="Mensaje para Quimera"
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
        />
      {/snippet}
      {#snippet accion()}
        {#if ocupado || aplicando}
          <button class="control-vista" type="button" onclick={alCancelar}>Detener</button>
        {:else}
          <button
            class="control-vista icono-vista"
            type="submit"
            aria-label="Enviar mensaje"
            title={NOTA_PRIVACIDAD}
            disabled={comprobando || vozOcupada || !proveedor || !mensaje.trim() || mensaje.length > 1000}
          ><EtiquetaRodante><Icono nombre="enviar" /></EtiquetaRodante></button>
        {/if}
      {/snippet}
    </CajaDictado>
  </form>
  {#if mensaje.length > 1000}
    <p class="estado-escritorio" role="status">Acorta el mensaje a 1 000 caracteres antes de enviarlo.</p>
  {/if}
  {#if portada}
    <SugerenciasPortada
      {sugerencias}
      {hayProyectos}
      deshabilitarSugerencias={vozOcupada || !!mensaje.trim()}
      deshabilitarAcciones={vozOcupada}
      {alElegirSugerencia}
      {alBuscar}
      {alResumir}
      {alPreparar}
    />
  {/if}
</footer>

<style>
  footer { padding: 6px 12px 10px; border-top: 1px solid var(--linea); }
  footer.portada { width: min(100%, 41rem); align-self: center; border: 0; padding: 12px 22px; }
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
