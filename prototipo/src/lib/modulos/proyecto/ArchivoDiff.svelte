<script lang="ts">
  import type { DiffArchivoFase } from '$lib/servicios/objetivos';
  import { TANDA_DIFF, type ComentarioDiff, type LineaDiff } from './diffModelo';
  import type { LectorDiff } from './diffServicio';
  import Confirmacion, { marcarConfirmacion } from '$lib/ui/Confirmacion.svelte';

  let { archivo, ruta, comentarios, leer, abierto = $bindable(''), texto = $bindable(''), comentar, resolver }: {
    archivo: DiffArchivoFase; ruta: string; comentarios?: Map<string, ComentarioDiff[]>;
    leer: LectorDiff; abierto: string; texto: string;
    comentar: (ancla: string) => string | undefined; resolver: (id: string) => void;
  } = $props();
  let limite = $state(TANDA_DIFF);
  let lineas = $state<LineaDiff[]>([]);
  let total = $state(0);
  let cargando = $state(false);
  let error = $state('');
  let confirmado = $state.raw<{ id: string; marca: ReturnType<typeof marcarConfirmacion> }>();
  function guardarComentario(ancla: string) {
    const id = comentar(ancla);
    if (id) confirmado = { id, marca: marcarConfirmacion() };
  }
  $effect(() => {
    const patch = archivo.patch;
    const hasta = limite;
    let vigente = true;
    cargando = true; error = '';
    void leer(patch, hasta).then((pagina) => {
      if (vigente) { lineas = pagina.lineas; total = pagina.total; }
    }).catch((e) => { if (vigente) error = String(e); })
      .finally(() => { if (vigente) cargando = false; });
    return () => { vigente = false; };
  });
</script>

<article aria-label={`Cambios de ${archivo.path}`}>
    <div class="lineas" aria-busy={cargando}>
      {#each lineas as linea, indice (`${linea.ancla}:${indice}`)}
        {@const claveLinea = `${ruta}:${linea.ancla}`}
        <div class="linea {linea.tipo}"><button class="anotar" aria-label={`Comentar línea ${linea.numero} de ${archivo.path}`} title="Comentar línea" onclick={() => abierto = abierto === claveLinea ? '' : claveLinea}>+</button><span class="numero">{linea.tipo === 'cabecera' ? '' : linea.numero}</span><code>{linea.texto}</code></div>
        {#each comentarios?.get(linea.ancla) ?? [] as c (c.id)}
          <div class="comentario" class:resuelto={c.resuelto}>
            <p>{c.texto}</p>
            {#if confirmado?.id === c.id}<Confirmacion marca={confirmado.marca} mensaje="Comentario guardado" />{/if}
            <button class="b fantasma" onclick={() => resolver(c.id)}>{c.resuelto ? 'Reabrir' : 'Resolver'}</button>
          </div>
        {/each}
        {#if abierto === claveLinea}<form class="nuevo" onsubmit={(e) => { e.preventDefault(); guardarComentario(linea.ancla); }}><label>Comentario en la línea {linea.numero}<textarea bind:value={texto} rows="2" maxlength="2000" required></textarea></label><div class="fila-acc"><button type="button" class="b fantasma" onclick={() => { abierto = ''; texto = ''; }}>Cancelar</button><button type="submit" class="b primario">Guardar</button></div></form>{/if}
      {/each}
    </div>
    {#if cargando}<p class="nota" role="status">Leyendo líneas…</p>{/if}
    {#if error}<p class="nota" role="alert">{error}</p>{/if}
    {#if lineas.length < total}<button class="b fantasma mostrar" disabled={cargando} onclick={() => limite += TANDA_DIFF}>Mostrar más ({lineas.length} de {total} líneas)</button>{/if}
    {#if archivo.truncated}<p class="nota">El cambio es muy largo: se guarda y se muestra solo el principio (32 KiB).</p>{/if}
</article>

<style>
  .lineas{overflow-x:auto;scrollbar-width:thin}
  .linea{display:flex;align-items:stretch;min-width:max-content;border-radius:3px;font:13px/1.75 var(--mono);user-select:text;content-visibility:auto;contain-intrinsic-size:auto 23px}
  .linea.cabecera{color:var(--txt2)}
  .anotar{width:26px;flex:none;display:grid;place-items:center;border-radius:6px;color:var(--txt2);opacity:.45;user-select:none}
  .linea:hover .anotar,.anotar:focus-visible{opacity:1;color:var(--hoy-titulo)}
  .anotar:hover{background:var(--hoy-suave-hover)}
  .numero{width:44px;flex:none;padding-right:12px;color:var(--txt2);text-align:right;user-select:none}
  .linea code{padding-right:12px;font:inherit;white-space:pre}
  .comentario,.nuevo{margin:4px 0 8px 70px;padding:10px 14px;border-radius:12px;background:var(--hoy-fila);font:14px/1.45 var(--sans);user-select:text}
  .comentario{display:flex;align-items:center;gap:8px}.comentario p{flex:1;margin:0;overflow-wrap:anywhere}.comentario.resuelto p{color:var(--txt2);text-decoration:line-through}
  .nuevo label{display:grid;gap:6px;color:var(--hoy-titulo);font-weight:600}
  .nuevo textarea{width:100%;padding:8px 12px;border:0;border-radius:12px;background:var(--hoy-suave);color:var(--txt);font:inherit;font-weight:400;resize:vertical}
  .fila-acc{display:flex;justify-content:flex-end;gap:6px;margin-top:8px}.mostrar{margin-top:10px}
  .nota{margin:10px 0 0;color:var(--txt2);font-size:14px}
  @media(any-pointer:coarse){.anotar{width:44px;min-height:44px;opacity:1}}
  @container ventana (max-width:760px){.comentario,.nuevo{margin-left:12px}}
</style>
