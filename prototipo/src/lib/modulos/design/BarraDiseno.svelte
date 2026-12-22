<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';

  /** Una sola barra para la página: moverse, tamaño, lo demás en «Más», y editar. */
  let { conPagina, conProtecciones = true, bloqueado, ocupado, url = $bindable(), tamano = $bindable(), anotando, explorador, conPaneles, pestanas, corriendo, puedeAbrirFuera, configurando,
    alAtras, alAdelante, alRecargar, alIr, alTamano, alAnotar, alCancelar, alHistorial, alDibujar, alExportar, alActualizar, alExplorador, alSoloPagina, alPestana, alAbrirFuera, alInicio, alProtecciones, alSalida, alDetener, alConfigurar }: {
    conPagina: boolean; conProtecciones?: boolean; bloqueado: boolean; ocupado: boolean; url: string; tamano: string; anotando: boolean; explorador: boolean; conPaneles: boolean;
    pestanas: number; corriendo: boolean; puedeAbrirFuera: boolean; configurando: boolean;
  } & Record<'alAtras' | 'alAdelante' | 'alRecargar' | 'alIr' | 'alTamano' | 'alAnotar' | 'alCancelar' | 'alHistorial' | 'alDibujar' | 'alExportar' | 'alActualizar'
    | 'alExplorador' | 'alSoloPagina' | 'alPestana' | 'alAbrirFuera' | 'alInicio' | 'alProtecciones' | 'alSalida' | 'alDetener' | 'alConfigurar', () => void> = $props();
  const quieto = $derived(!conPagina || bloqueado);
</script>

<div class="barra-diseno" role="group" aria-label="Página del proyecto">
  <button type="button" class="control-vista icono-vista" aria-label="Atrás" title="Atrás" disabled={quieto} onclick={alAtras}><Icono nombre="atras" /></button>
  <button type="button" class="control-vista icono-vista" aria-label="Adelante" title="Adelante" disabled={quieto} onclick={alAdelante}><Icono nombre="sig" /></button>
  <button type="button" class="control-vista icono-vista" aria-label="Recargar" title="Recargar" disabled={quieto} onclick={alRecargar}><Icono nombre="girando" /></button>
  <form onsubmit={e => { e.preventDefault(); alIr(); }}>
    <input aria-label="Dirección del servidor local" bind:value={url} spellcheck="false" />
    <button type="submit" class="ir" disabled={bloqueado}>Ir</button>
  </form>
  <span class="elige">
    <select aria-label="Tamaño" bind:value={tamano} disabled={quieto} onchange={alTamano}>
      <option value="ajustar">Ajustada</option>
      <option value="1000x700">Escritorio</option>
      <option value="1440x900">Amplio</option>
      <option value="768x1024">Tableta</option>
      <option value="390x844">Móvil</option>
    </select>
    <Icono nombre="abajo" tamano={14} />
  </span>
  {#if ocupado}<button type="button" class="control-vista fantasma" onclick={alCancelar}>Cancelar</button>{/if}
  <details class="popover-vista" use:plegable={{ popover: true }}>
    <summary class="control-vista fantasma" data-mas-diseno>Más</summary>
    <div class="contenido-popover-vista mas">
      <button type="button" class="control-vista" data-cierra-popover onclick={alHistorial}>Capturas e historial</button>
      <button type="button" class="control-vista" data-cierra-popover disabled={quieto} onclick={alDibujar}>Dibujar sobre una captura</button>
      <button type="button" class="control-vista" data-cierra-popover disabled={quieto} onclick={alExportar}>Exportar captura</button>
      <button type="button" class="control-vista" data-cierra-popover disabled={quieto} onclick={alActualizar}>Actualizar vista</button>
      <button type="button" class="control-vista" data-cierra-popover aria-pressed={explorador} onclick={alExplorador}>{explorador ? 'Ocultar archivos y elementos' : 'Archivos y elementos'}</button>
      {#if conPaneles}<button type="button" class="control-vista" data-cierra-popover onclick={alSoloPagina}>Ver solo la página</button>{/if}
      <div role="group" aria-label="Navegador">
        <button type="button" class="control-vista" data-cierra-popover disabled={quieto || pestanas >= 5} title={pestanas >= 5 ? 'Podés tener hasta cinco pestañas.' : undefined} onclick={alPestana}>Nueva pestaña</button>
        <button type="button" class="control-vista" data-cierra-popover disabled={bloqueado || !puedeAbrirFuera} onclick={alAbrirFuera}>Abrir en navegador</button>
        <button type="button" class="control-vista" data-cierra-popover disabled={!conPagina} onclick={alInicio}>Inicio del navegador</button>
        {#if conProtecciones}<button type="button" class="control-vista" data-cierra-popover onclick={alProtecciones}>Protecciones</button>{/if}
      </div>
      <div role="group" aria-label="Proyecto">
        {#if corriendo}<button type="button" class="control-vista" data-cierra-popover onclick={alSalida}>Mensajes del proyecto</button>
          <button type="button" class="control-vista" data-cierra-popover disabled={bloqueado} onclick={alDetener}>Detener vista previa</button>{/if}
        <button type="button" class="control-vista" data-cierra-popover aria-pressed={configurando} onclick={alConfigurar}>{configurando ? 'Cerrar configuración' : 'Cambiar configuración'}</button>
      </div>
    </div>
  </details>
  {#if anotando}<button type="button" class="control-vista" aria-pressed="true" onclick={alAnotar}>Terminar</button>
  {:else}<button type="button" class="control-vista primaria-vista" use:relleno disabled={!conPagina} onclick={alAnotar}>Editar</button>{/if}
</div>

<style>
  .barra-diseno { position:relative; z-index:5; display:flex; flex:none; align-items:center; gap:4px; min-width:0; }
  form { display:flex; flex:1; align-items:center; min-width:120px; block-size:36px; margin:0 8px; border-radius:18px; background:var(--hoy-fila); }
  form:has(input:focus-visible) { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  input { flex:1; min-width:0; block-size:100%; padding:0 16px; border:0; outline:none; background:none; color:var(--txt); font-size:15px; }
  .ir { padding:0 14px; color:var(--txt2); font-size:14px; font-weight:600; }
  form:not(:focus-within) .ir { position:absolute; inline-size:1px; block-size:1px; overflow:hidden; padding:0; clip-path:inset(50%); }
  .ir:hover { color:var(--hoy-titulo); }
  .elige { position:relative; display:flex; align-items:center; color:var(--txt2); }
  .elige select { appearance:none; block-size:34px; padding:0 30px 0 12px; border:0; border-radius:9px; background:none; color:inherit; font-size:14px; font-weight:600; }
  .elige:hover select:not(:disabled) { background:var(--hoy-fila); color:var(--hoy-titulo); }
  .elige select:disabled { opacity:.5; }
  .elige select:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  .elige :global(.ic) { position:absolute; inset-inline-end:9px; pointer-events:none; }
  .mas { inline-size:max-content; min-inline-size:15rem; padding:7px; }
  .mas > div { margin-block-start:7px; }
</style>
