<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, contexto, detalle, dato, figura, acciones, tamano = 'grande' }: {
    titulo: string; contexto?: string; detalle?: string; dato?: string; figura?: Snippet; acciones?: Snippet; tamano?: 'grande' | 'compacto';
  } = $props();
</script>
<section class="foco-pagina" class:compacto={tamano === 'compacto'} class:con-figura={!!figura} aria-label={titulo}>
  {#if figura}<div class="figura">{@render figura()}</div>{/if}
  <div class="texto">
    {#if contexto}<p class="contexto">{contexto}</p>{/if}
    <h1 tabindex="-1">{titulo}</h1>
    {#if detalle}<p class="detalle">{detalle}</p>{/if}
    {#if dato}<p class="dato">{dato}</p>{/if}
    {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
  </div>
</section>
<style>
  .foco-pagina { display:grid; align-items:center; gap:clamp(20px,3cqi,40px); min-height:min(492px,56vh); }
  .con-figura { grid-template-columns:minmax(0,480fr) minmax(0,688fr); }
  .figura { justify-self:center; inline-size:min(100%,440px,50vh); }
  .texto { min-width:0; }
  .contexto { margin:0 0 8px; font-size:18px; font-weight:600; color:var(--txt2); }
  h1 { margin:0; font:700 clamp(30px,5.3cqi,62px)/1.04 var(--titulo); letter-spacing:-.035em; text-wrap:balance; overflow-wrap:anywhere; color:var(--hoy-titulo); }
  .detalle { max-width:34em; margin:12px 0 0; font-size:clamp(15px,1.65cqi,19px); line-height:1.42; color:var(--txt2); overflow-wrap:anywhere; }
  .dato { margin:16px 0 0; font-size:16px; font-weight:600; }
  .acciones { display:flex; flex-wrap:wrap; gap:10px; margin-top:clamp(18px,2.6cqi,30px); }
  .compacto { min-height:0; padding-block:12px; }
  .compacto h1 { font-size:clamp(30px,3.6cqi,42px); }
  .compacto.con-figura { grid-template-columns:72px minmax(0,1fr); }
  @container (max-width:680px) { .con-figura:not(.compacto) { grid-template-columns:minmax(0,1fr); } .con-figura:not(.compacto) .figura { inline-size:min(60%,240px); } }
</style>
