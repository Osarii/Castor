<script lang="ts">
  import {
    formatearFechaDato,
    formatearNumero,
    insigniaOrigenEmpresa,
    mensajeComponentesEmpresa,
    resumenConteosEmpresa,
    type ResumenEmpresa,
  } from './rankingsModelo';
  import { inicialesEmpresa } from './rankingsUi';

  let {
    empresa,
    actualizadoEn,
    activa = false,
    alSeleccionar,
  }: {
    empresa: ResumenEmpresa;
    actualizadoEn: number;
    activa?: boolean;
    alSeleccionar: (slug: string, evento: MouseEvent) => void;
  } = $props();

  const origenInfo = $derived(insigniaOrigenEmpresa(empresa.official, empresa.componentesOficiales, empresa.componentesComunidad));
  const conteos = $derived(resumenConteosEmpresa(empresa.counts));
  const estadoComp = $derived(
    mensajeComponentesEmpresa(
      empresa.estadoComponentes,
      empresa.componentesDeclarados,
      empresa.componentesResueltos,
    ),
  );
  const metaLinea = $derived.by(() => {
    const partes = [origenInfo.etiqueta];
    if (empresa.totalComponentes !== null) partes.push(`${formatearNumero(empresa.totalComponentes)} componentes`);
    if (conteos.length > 0) partes.push(conteos.slice(0, 3).map(c => `${c.nombre} ${formatearNumero(c.cantidad)}`).join(' · '));
    if (empresa.lastAdded) partes.push(`Último: ${formatearFechaDato(empresa.lastAdded, actualizadoEn)}`);
    return partes.join(' · ');
  });
</script>

<li>
  <button
    type="button"
    class="fila-empresa"
    class:activa
    aria-current={activa ? 'true' : undefined}
    data-fila
    onclick={e => alSeleccionar(empresa.slug, e)}
  >
    <span class="monograma" class:oficial={empresa.official} aria-hidden="true">
      {inicialesEmpresa(empresa.name)}
    </span>
    <span class="principal">
      <span class="linea-nombre">
        <strong class="nombre">{empresa.name}</strong>
        <span class="meta-inline" class:oficial={empresa.official} title={estadoComp.detalle}>{metaLinea}</span>
      </span>
      <span class="desc" title={empresa.description}>{empresa.description || 'Sin descripción indicada en el catálogo.'}</span>
    </span>
    <span class="derecha">
      <span class="accion-fila" aria-hidden="true">Ver ficha</span>
      <span class="metrica">{formatearNumero(empresa.installs)} instal.</span>
    </span>
  </button>
</li>

<style>
  .fila-empresa { display: flex; align-items: center; gap: 14px; width: calc(100% + 24px); min-height: 62px; margin-inline: -12px; padding: 10px 12px; border: 0; border-radius: 12px; background: transparent; color: var(--txt); text-align: start; content-visibility: auto; contain-intrinsic-size: auto 64px; }
  .fila-empresa:hover, .fila-empresa:focus-visible, .fila-empresa.activa { background: var(--hoy-fila); }
  .fila-empresa:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .monograma { display: grid; place-items: center; width: 36px; height: 36px; flex: none; border-radius: 10px; background: var(--hoy-suave); color: var(--txt); font: 700 13px/1 var(--titulo); letter-spacing: 0.02em; }
  .monograma.oficial { background: var(--hoy-suave-hover); color: var(--hoy-titulo); }
  .principal { display: grid; gap: 2px; flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .linea-nombre { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; }
  .nombre { font: 600 17px/1.28 var(--sans); color: var(--txt); }
  .meta-inline { font-size: 13px; color: var(--txt2); }
  .meta-inline.oficial { color: var(--hoy-verde); font-weight: 500; }
  .desc { font-size: 14px; line-height: 1.4; color: var(--txt2); overflow-wrap: anywhere; }
  .derecha { display: flex; align-items: center; gap: 12px; flex: none; text-align: end; }
  .accion-fila { padding: 5px 12px; border-radius: 14px; background: var(--hoy-suave); color: var(--txt); font-size: 13px; font-weight: 600; opacity: 0; }
  .fila-empresa:hover .accion-fila, .fila-empresa:focus-visible .accion-fila, .fila-empresa.activa .accion-fila { opacity: 1; }
  .metrica { min-width: 5.5rem; font-size: 13px; font-variant-numeric: tabular-nums; color: var(--txt2); white-space: nowrap; }
  @media (hover: none) { .accion-fila { opacity: 1; }
  }
  @container biblioteca (max-width: 560px) { .fila-empresa { flex-wrap: wrap; gap: 6px 12px; }
  .derecha { width: 100%; padding-inline-start: 48px; justify-content: space-between; }
  .metrica { min-width: 0; }
  }
</style>
