<script lang="ts">
  import { tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import MensajesEnCola from './MensajesEnCola.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion, { type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';

  let { objetivoId, enviando = false, borrador = $bindable(''), onEnviar, comentariosPasados }: {
    objetivoId: string | null;
    enviando?: boolean;
    borrador?: string;
    onEnviar: (borrador: string) => Promise<boolean>;
    comentariosPasados?: MarcaConfirmacion;
  } = $props();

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
  <MensajesEnCola {objetivoId} />
  <form aria-label="Enviar mensaje" onsubmit={(e) => { e.preventDefault(); void enviar(); }}>
    <textarea aria-label="Mensaje para Quimera" placeholder="Mensaje para Quimera"
      bind:this={area} bind:value={borrador} rows="1" disabled={enviando}></textarea>
    {#if comentariosPasados}{#key comentariosPasados}<Confirmacion marca={comentariosPasados} mensaje="Comentarios añadidos al borrador" />{/key}{/if}
    <button type="submit" class="control-vista icono-vista primaria-vista" use:relleno
      title="Enviar consulta al agente y usar cuota." aria-label={enviando ? 'Enviando mensaje' : 'Enviar mensaje'}
      disabled={enviando || !borrador.trim()}>
      <EtiquetaRodante>{#if enviando}<Icono nombre="girando" clase="gira" />{:else}<Icono nombre="enviar" />{/if}</EtiquetaRodante>
    </button>
  </form>
</div>

<style>
  .isla { flex:none; display:flex; align-items:flex-end; gap:6px; margin-block:0 10px; padding:5px 6px; border:1px solid var(--linea2); border-radius:var(--r-md); background:var(--campo); }
  .isla:focus-within { border-color:var(--focus-line); }
  form { flex:1; display:flex; align-items:flex-end; min-width:0; gap:6px; }
  textarea { display:block; flex:1; min-width:0; min-height:32px; max-height:28vh; padding:6px; border:0; border-radius:var(--r-sm); background:transparent; color:var(--txt); font:inherit; line-height:1.5; resize:none; }
  button { border-radius:50%; }
</style>
