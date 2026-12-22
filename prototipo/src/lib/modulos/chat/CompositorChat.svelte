<script lang="ts">
  import { tick, type Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import MensajesEnCola from './MensajesEnCola.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion, { type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';

  let { objetivoId, enviando = false, borrador = $bindable(''), onEnviar, comentariosPasados, children }: {
    objetivoId: string | null;
    enviando?: boolean;
    borrador?: string;
    onEnviar: (borrador: string) => Promise<boolean>;
    comentariosPasados?: MarcaConfirmacion;
    /** Botones que van junto al campo. */
    children?: Snippet;
  } = $props();
  const idForm = $props.id();

  let area: HTMLTextAreaElement | undefined = $state();
  $effect(() => {
    void borrador;
    if (!area) return;
    area.style.height = 'auto';
    area.style.height = `${area.scrollHeight}px`;
  });

  async function enviar() {
    const limpio = borrador.trim();
    if (!limpio || enviando) return;
    if (await onEnviar(limpio) && borrador.trim() === limpio) borrador = '';
    await tick();
    if (!area?.disabled) area?.focus();
  }
</script>

<div class="isla">
  <form id={idForm} aria-label="Enviar mensaje" onsubmit={(e) => { e.preventDefault(); void enviar(); }}>
    <textarea aria-label="Mensaje para Quimera" placeholder="Mensaje para Quimera"
      bind:this={area} bind:value={borrador} rows="1" disabled={enviando}></textarea>
    {#if comentariosPasados}{#key comentariosPasados}<Confirmacion marca={comentariosPasados} mensaje="Comentarios añadidos al borrador" />{/key}{/if}
  </form>
  <div class="botones">
    {@render children?.()}
    <MensajesEnCola {objetivoId} />
    <button type="submit" form={idForm} class="control-vista icono-vista primaria-vista enviar" use:relleno
      title="Enviar consulta al agente y usar cuota." aria-label={enviando ? 'Enviando mensaje' : 'Enviar mensaje'}
      disabled={enviando || !borrador.trim()}>
      <EtiquetaRodante>{#if enviando}<Icono nombre="girando" clase="gira" />{:else}<Icono nombre="enviar" />{/if}</EtiquetaRodante>
    </button>
  </div>
</div>

<style>
  .isla { flex:none; display:flex; align-items:flex-end; gap:8px; inline-size:min(760px, 100% - 48px); margin:0 auto 20px; padding:7px 7px 7px 20px; border-radius:27px; background:var(--hoy-fila); }
  .isla:has(textarea:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  form { flex:1; display:flex; align-items:flex-end; min-width:0; gap:8px; }
  textarea { display:block; flex:1; min-width:0; min-height:40px; max-height:28vh; padding:8px 0; border:0; outline:none; background:none; color:var(--txt); font:16px/24px var(--sans); resize:none; }
  textarea::placeholder { color:var(--txt2); opacity:1; }
  .botones { display:flex; flex:none; align-items:center; gap:2px; }
  .botones > button { flex:none; margin-inline-start:4px; }
</style>
