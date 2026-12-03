<script lang="ts">
  import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';

  let { agente }: { agente: AgenteTraza } = $props();
  const texto = $derived(agente.rol ? `${agente.nombre} · ${agente.rol}` : agente.nombre);
</script>

<span class="etiqueta" title={texto}>
  <span class="forma" data-agente={agente.nombre} aria-hidden="true"></span>
  <span class="texto">{texto}</span>
</span>

<style>
  .etiqueta {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    max-width: 100%;
    color: var(--txt2);
    font: 600 var(--f-etiqueta)/1.3 var(--sans);
    vertical-align: middle;
  }
  .texto { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .forma { flex: none; width: 0.55em; height: 0.55em; background: currentColor; }
  .forma[data-agente='Claude'] { border-radius: var(--r-capsula); }
  .forma[data-agente='Antigravity'] { transform: rotate(45deg); }
</style>
