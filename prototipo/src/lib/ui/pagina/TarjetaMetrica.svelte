<script lang="ts">
  let { etiqueta, valor, detalle }: { etiqueta: string; valor: string | number | null | undefined; detalle?: string } = $props();
  const numero = new Intl.NumberFormat('es-CR');
</script>

<dl>
  <dt>{etiqueta}</dt>
  <dd>{typeof valor === 'number' ? numero.format(valor) : valor ?? '—'}</dd>
  {#if detalle}<dd class="detalle" title={detalle}>{detalle}</dd>{/if}
</dl>

<style>
  dl { display:grid; grid-template-rows:auto auto 1fr; gap:4px; min-width:0; margin:0; padding:16px; border:1px solid var(--linea); border-radius:12px; background:var(--panel); }
  dt { color:var(--txt3); font-size:var(--f-sec); }
  dd { margin:0; overflow-wrap:anywhere; font:600 1.45rem/1.15 var(--titulo); font-variant-numeric:tabular-nums; }
  .detalle { color:var(--txt2); font:inherit; font-size:var(--f-etiqueta); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
</style>
