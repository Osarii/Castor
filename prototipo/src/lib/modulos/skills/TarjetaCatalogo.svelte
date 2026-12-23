<script lang="ts">
  import { menuEntidad } from '$lib/shell/menuEntidad';
  import Icono from '$lib/ui/Icono.svelte';
  import { estadoTamanoInstalacion } from './instalacionLimitesModelo';
  import {
    insigniaSeguridad,
    nombreTipoSingular,
    type RevisionSeguridad,
    type TipoElemento,
  } from './catalogoModelo';

  let {
    nombre,
    tipo = null,
    resumen = '',
    skillspector = null,
    descargas = 0,
    archivosCantidad = 0,
    bytesTotales,
    metricaTexto,
    variacion = null,
    posicion,
    estadoProyecto = null,
    activo = false,
    deshabilitado = false,
    alAbrir,
  }: {
    nombre: string;
    tipo?: TipoElemento | null;
    resumen?: string;
    skillspector?: RevisionSeguridad | null;
    descargas?: number;
    archivosCantidad?: number;
    bytesTotales?: number | null;
    metricaTexto?: string;
    variacion?: 'positiva' | 'negativa' | null;
    posicion?: number;
    estadoProyecto?: 'instalado' | 'activo' | 'apagado' | null;
    activo?: boolean;
    deshabilitado?: boolean;
    alAbrir?: (evento: MouseEvent) => void;
  } = $props();

  const seg = $derived(insigniaSeguridad(skillspector));
  const tamano = $derived(estadoTamanoInstalacion({ archivosCantidad, bytesTotales }));
  const recomendacion = $derived(skillspector?.recommendation ?? null);
  const textoResumen = $derived(resumen.trim() || 'Sin resumen disponible.');
  const textoMetrica = $derived(
    metricaTexto ?? `${descargas.toLocaleString('es-CR')} descargas`,
  );
  const estadoTexto = $derived.by(() => {
    const partes: string[] = [];
    if (estadoProyecto === 'instalado') partes.push('Instalado');
    else if (estadoProyecto === 'activo') partes.push('Activo');
    else if (estadoProyecto === 'apagado') partes.push('Apagado');
    if (tipo) partes.push(nombreTipoSingular(tipo));
    if (recomendacion === 'CAUTION') partes.push('Precaución');
    else if (recomendacion === 'DO_NOT_INSTALL') partes.push('Bloqueado');
    else if (deshabilitado) partes.push('Sin ficha');
    return partes.join(' · ');
  });
  const tono = $derived<'listo' | 'atencion' | 'error' | 'pendiente'>(
    recomendacion === 'DO_NOT_INSTALL'
      ? 'error'
      : recomendacion === 'CAUTION' || estadoProyecto === 'apagado'
        ? 'atencion'
        : estadoProyecto === 'instalado' || estadoProyecto === 'activo'
          ? 'listo'
          : 'pendiente',
  );
</script>

<li>
  <button
    type="button"
    class="fila-catalogo"
    class:activo
    data-fila
    disabled={deshabilitado}
    aria-current={activo ? 'true' : undefined}
    onclick={e => alAbrir?.(e)}
    oncontextmenu={e => { if (alAbrir) void menuEntidad(e, { tipo: 'skill', abrir: () => alAbrir?.(e) }); }}
  >
    <span class="marca" aria-hidden="true">
      {#if posicion !== undefined}
        <span class="pos">#{posicion}</span>
      {:else}
        <Icono nombre={tipo === 'mcps' || tipo === 'plugins' ? 'escudo' : tipo === 'agents' ? 'nodo' : 'libro'} tamano={20} />
      {/if}
    </span>
    <span class="principal">
      <span class="linea-nombre">
        <strong class="nombre">{nombre}</strong>
        {#if estadoTexto}
          <span class="meta-inline" data-tono={tono}>{estadoTexto}</span>
        {/if}
        {#if recomendacion === 'SAFE'}
          <span class="escudo-seguro" title={seg.detalle} aria-label={seg.etiqueta}>
            <Icono nombre="escudo" tamano={14} />
          </span>
        {/if}
      </span>
      <span class="resumen" title={textoResumen}>{textoResumen}</span>
      {#if tamano.deshabilitado && (tipo === 'skills' || tipo === 'agents' || tipo === 'commands')}
        <span class="tamano" title={tamano.motivo}>{tamano.etiqueta}</span>
      {/if}
    </span>
    <span class="derecha">
      <span class="accion-fila" aria-hidden="true">Ver ficha</span>
      <span class="metrica" class:destacada={variacion === 'positiva' || variacion === 'negativa'}>
        {textoMetrica}
      </span>
    </span>
  </button>
</li>

<style>
  li { container: fila-catalogo / inline-size; min-width: 0; }
  .fila-catalogo { display: flex; align-items: center; gap: 14px; width: calc(100% + 24px); min-height: 62px; margin-inline: -12px; padding: 10px 12px; border: 0; border-radius: 12px; background: transparent; color: var(--txt); text-align: start; content-visibility: auto; contain-intrinsic-size: auto 64px; }
  .fila-catalogo:hover:not(:disabled), .fila-catalogo:focus-visible, .fila-catalogo.activo { background: var(--hoy-fila); }
  .fila-catalogo:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
  .fila-catalogo:disabled { opacity: 0.65; cursor: default; }
  .marca { display: grid; place-items: center; flex: none; width: 36px; color: var(--txt2); }
  .pos { font: 600 14px/1 var(--sans); font-variant-numeric: tabular-nums; color: var(--txt2); }
  .principal { display: grid; gap: 2px; flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .linea-nombre { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; min-width: 0; }
  .nombre { font: 600 17px/1.28 var(--sans); color: var(--txt); }
  .meta-inline { font-size: 13px; color: var(--txt2); }
  .meta-inline[data-tono='atencion'], .meta-inline[data-tono='error'] { color: var(--hoy-rojo-texto); font-weight: 500; }
  .meta-inline[data-tono='listo'] { color: var(--hoy-verde); font-weight: 500; }
  .escudo-seguro { display: inline-flex; align-items: center; color: var(--txt3); }
  .resumen { font-size: 14px; line-height: 1.4; color: var(--txt2); overflow-wrap: anywhere; }
  .tamano { font-size: 13px; color: var(--hoy-rojo-texto); }
  .derecha { display: flex; align-items: center; gap: 12px; flex: none; text-align: end; }
  .accion-fila { padding: 5px 12px; border-radius: 14px; background: var(--hoy-suave); color: var(--txt); font-size: 13px; font-weight: 600; opacity: 0; }
  .fila-catalogo:hover:not(:disabled) .accion-fila, .fila-catalogo:focus-visible .accion-fila, .fila-catalogo.activo .accion-fila { opacity: 1; }
  .metrica { min-width: 5.5rem; font-size: 13px; font-variant-numeric: tabular-nums; color: var(--txt2); white-space: nowrap; }
  .metrica.destacada { color: var(--txt); font-weight: 600; }
  @media (hover: none) { .accion-fila { opacity: 1; }
  }
  @container fila-catalogo (max-width: 420px) { .fila-catalogo { flex-wrap: wrap; gap: 6px 12px; }
  .principal { flex-basis: calc(100% - 48px); }
  .derecha { width: 100%; padding-inline-start: 48px; justify-content: space-between; }
  .metrica { min-width: 0; }
  }
</style>
