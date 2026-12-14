<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { ArchivoCambiado, EstadoArchivo } from '$lib/servicios/vistaCambios';

  interface Props {
    archivos: ArchivoCambiado[];
    titulo?: string;
    seleccionado?: string | null;
    maxCaracteresRuta?: number;
    onSeleccionar?: (archivo: ArchivoCambiado) => void;
  }

  let {
    archivos,
    titulo = 'Revisar cambios',
    seleccionado = $bindable<string | null>(null),
    maxCaracteresRuta = 38,
    onSeleccionar,
  }: Props = $props();

  const totalAgregadas = $derived(archivos.reduce((acc, a) => acc + a.agregadas, 0));
  const totalBorradas = $derived(archivos.reduce((acc, a) => acc + a.borradas, 0));

  const indiceActivo = $derived.by(() => {
    if (!archivos.length) return -1;
    const idx = seleccionado ? archivos.findIndex((a) => a.ruta === seleccionado) : -1;
    return idx >= 0 ? idx : 0;
  });

  const etiquetasEstado: Record<EstadoArchivo, string> = {
    M: 'Modificado',
    A: 'Agregado',
    R: 'Renombrado',
    D: 'Eliminado',
  };

  function dividirRuta(ruta: string, max: number): { directorio: string; nombre: string } {
    const normalizada = ruta.replace(/\\/g, '/');
    const ultimo = normalizada.lastIndexOf('/');
    if (ultimo === -1) return { directorio: '', nombre: normalizada };
    const nombre = normalizada.slice(ultimo + 1);
    const dir = normalizada.slice(0, ultimo + 1);
    if (normalizada.length <= max) return { directorio: dir, nombre };

    const disponible = Math.max(6, max - nombre.length - 1);
    if (dir.length <= disponible) return { directorio: dir, nombre };

    const inicio = Math.max(0, Math.floor(disponible * 0.35));
    const fin = Math.max(4, disponible - inicio);
    const prefijo = inicio > 0 ? dir.slice(0, inicio) : '';
    const sufijo = dir.slice(dir.length - fin);
    return { directorio: `${prefijo}…${sufijo}`, nombre };
  }

  function seleccionarIndice(idx: number) {
    const item = archivos[idx];
    if (!item) return;
    seleccionado = item.ruta;
    onSeleccionar?.(item);
  }

  function manejarTeclado(e: KeyboardEvent) {
    if (!archivos.length) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      seleccionarIndice((indiceActivo + 1) % archivos.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      seleccionarIndice((indiceActivo - 1 + archivos.length) % archivos.length);
    } else if (e.key === 'Home') {
      e.preventDefault();
      seleccionarIndice(0);
    } else if (e.key === 'End') {
      e.preventDefault();
      seleccionarIndice(archivos.length - 1);
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      seleccionarIndice(indiceActivo);
    }
  }
</script>

<section class="tarjeta archivos-cambiados" aria-label={titulo}>
  <header class="encabezado">
    <div class="titulo-grupo">
      <h3>{titulo}</h3>
      <span class="conteo-archivos">
        {archivos.length} {archivos.length === 1 ? 'archivo' : 'archivos'}
      </span>
    </div>
    <div class="totales mono" aria-label="Totales de líneas">
      <span class="mas">+{totalAgregadas}</span>
      <span class="menos">−{totalBorradas}</span>
    </div>
  </header>

  {#if archivos.length === 0}
    <div class="vacio-compacto">
      <span>Sin archivos modificados</span>
    </div>
  {:else}
    <div
      class="lista"
      role="listbox"
      tabindex="0"
      aria-label={titulo}
      aria-activedescendant={indiceActivo >= 0 ? `archivo-opcion-${indiceActivo}` : undefined}
      onkeydown={manejarTeclado}
    >
      {#each archivos as archivo, i (archivo.ruta)}
        {@const partes = dividirRuta(archivo.ruta, maxCaracteresRuta)}
        {@const activo = i === indiceActivo && seleccionado === archivo.ruta}
        {@const verdes = archivo.churn?.verdes ?? 0}
        {@const rojos = archivo.churn?.rojos ?? 0}
        {@const sinChurn = verdes === 0 && rojos === 0}
        <button
          id="archivo-opcion-{i}"
          type="button"
          class="fila"
          class:activa={activo}
          class:eliminado={archivo.estado === 'D'}
          role="option"
          aria-selected={activo}
          tabindex="-1"
          title={archivo.rutaAnterior ? `${archivo.rutaAnterior} → ${archivo.ruta}` : archivo.ruta}
          onclick={() => seleccionarIndice(i)}
        >
          <span
            class="insignia estado-{archivo.estado.toLowerCase()}"
            aria-label={etiquetasEstado[archivo.estado]}
          >
            {archivo.estado}
          </span>

          <span class="ruta mono">
            {#if partes.directorio}
              <span class="dir">{partes.directorio}</span>
            {/if}
            <span class="nombre">{partes.nombre}</span>
          </span>

          <span class="metricas mono">
            <span class="mas" class:cero={archivo.agregadas === 0}>+{archivo.agregadas}</span>
            <span class="menos" class:cero={archivo.borradas === 0}>−{archivo.borradas}</span>
          </span>

          <span class="churn" aria-hidden="true">
            {#if sinChurn}
              <span class="churn-ok">
                <Icono nombre="check" clase="ic-churn" />
              </span>
            {:else}
              {#each Array(5) as _, c}
                <i
                  class="cuadro"
                  class:verde={c < verdes}
                  class:rojo={c >= verdes && c < verdes + rojos}
                ></i>
              {/each}
            {/if}
          </span>
        </button>
      {/each}
    </div>
  {/if}
</section>

<style>
  :where(.archivos-cambiados) { background:var(--bg); }
  .archivos-cambiados {
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .encabezado {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-bottom: 1px solid var(--linea);
  }

  .titulo-grupo {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }

  .titulo-grupo h3 {
    margin: 0;
    font-size: var(--f-base);
    font-weight: 600;
    color: var(--txt);
    letter-spacing: -0.01em;
  }

  .conteo-archivos {
    font-size: var(--f-sec);
    color: var(--txt3);
    white-space: nowrap;
  }

  .totales {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: var(--f-sec);
  }

  .lista {
    display: flex;
    flex-direction: column;
    padding: 4px;
    gap: 2px;
    outline: none;
    contain: layout style;
  }

  .lista:focus-visible {
    box-shadow: inset 0 0 0 2px var(--pri);
    border-radius: 0 0 11px 11px;
  }

  .fila {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 32px;
    padding: 5px 8px;
    border-radius: var(--r-panel);
    text-align: left;
    content-visibility: auto;
    contain-intrinsic-size: auto 32px;
  }

  .fila:hover {
    background: var(--hover);
  }

  .fila.activa {
    background: var(--sel);
    box-shadow: inset 0 0 0 1px var(--linea2);
  }

  .insignia {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 5px;
    font: 700 0.65625rem/1 var(--mono);
    flex: none;
  }

  .estado-m {
    color: var(--atn);
    background: var(--atnf);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--atn) 28%, transparent);
  }

  .estado-a {
    color: var(--txt2);
    background: var(--hover);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--txt2) 28%, transparent);
  }

  .estado-r {
    color: var(--pri-t);
    background: var(--prif);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--pri) 28%, transparent);
  }

  .estado-d {
    color: var(--txt2);
    background: var(--hover);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--txt2) 28%, transparent);
  }

  .ruta {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--f-sec);
  }

  .dir {
    color: var(--txt3);
  }

  .nombre {
    color: var(--txt);
    font-weight: 600;
  }

  .fila.eliminado .nombre {
    color: var(--txt2);
    text-decoration: line-through;
    text-decoration-color: color-mix(in srgb, var(--txt2) 55%, transparent);
  }

  .metricas {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 0.71875rem;
    justify-content: flex-end;
    min-width: 58px;
  }

  .mas {
    color: var(--txt2);
  }

  .menos {
    color: var(--txt2);
  }

  .cero {
    opacity: 0.4;
  }

  .churn {
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
    gap: 2px;
    width: 44px;
    flex: none;
  }

  .cuadro {
    display: block;
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: var(--linea2);
  }

  .cuadro.verde {
    background: var(--txt2);
  }

  .cuadro.rojo {
    background: var(--txt2);
  }

  .churn-ok {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--txt3);
  }

  .churn-ok :global(.ic-churn) {
    width: 13px;
    height: 13px;
  }

  .vacio-compacto {
    padding: 18px 12px;
    text-align: center;
    color: var(--txt3);
    font-size: var(--f-sec);
  }
</style>
