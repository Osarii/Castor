<script lang="ts">
  import TarjetaCatalogo from './TarjetaCatalogo.svelte';
  import { resumenDe, type MapaResumenes } from './gruposModelo';
  import {
    metricaPrincipalRanking,
    type ElementoRanking,
    type TipoRanking,
  } from './rankingsModelo';

  let {
    item,
    lista,
    activo = false,
    estadoProyecto = null,
    resumenes = {},
    alAbrirDetalle,
  }: {
    item: ElementoRanking;
    lista: TipoRanking;
    activo?: boolean;
    estadoProyecto?: 'instalado' | 'activo' | 'apagado' | null;
    resumenes?: MapaResumenes;
    alAbrirDetalle: (id: string, evento: MouseEvent) => void;
  } = $props();

  const metrica = $derived(metricaPrincipalRanking(item, lista));
  const variacion = $derived<'positiva' | 'negativa' | null>(
    lista === 'subida'
      ? (item.deltaInstaladores ?? 0) > 0
        ? 'positiva'
        : (item.deltaInstaladores ?? 0) < 0
          ? 'negativa'
          : null
      : null,
  );
  const resumen = $derived(resumenDe({ id: item.catalogoId }, resumenes));
</script>

<TarjetaCatalogo
  nombre={item.name}
  tipo={item.tipo}
  {resumen}
  skillspector={item.skillspector}
  descargas={item.downloadsTotal}
  metricaTexto={`${metrica.valor} ${metrica.etiqueta}`}
  {variacion}
  posicion={item.posicion}
  {estadoProyecto}
  {activo}
  deshabilitado={!item.catalogoId}
  alAbrir={e => {
    if (item.catalogoId) alAbrirDetalle(item.catalogoId, e);
  }}
/>
